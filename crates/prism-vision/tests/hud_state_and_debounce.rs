//! End-to-end integration suite verifying full `DefaultVisionPipeline` wiring (Haste `1..=10`,
//! day/night character death, modal-gated OCR call count `0` vs `1`, UTF-8 disconnect text
//! classification, `< 5.0 ms` non-modal 1080p latency) and `DebouncedVisionPipeline` N-frame
//! hysteresis, single-frame non-latching, `reset()`, and error propagation (`VISN-02`, `D-06`,
//! `D-07`, `D-10`, `D-11`, `D-12`, `PROHIB-02`, `T-02-14`, `T-02-15`).

use std::collections::VecDeque;
use std::time::Instant;

use prism_ports::FrameBuffer;
use prism_vision::detectors::haste::{HASTE_ICON_TEMPLATE_16X16, STACK_BADGE_TEMPLATES_10X10};
use prism_vision::{
    DEFAULT_BAG_FULL_THRESHOLD_PCT, DebounceConfig, DebouncedVisionPipeline, DefaultVisionPipeline,
    DisconnectReason, GameFacts, HivePromptKind, HudAnchors, PixelRect, RecognizedLine, RoiId,
    SignalConfidences, StubTextRecognizer, ViewportMapper, VisionError, VisionPipeline,
    VisionProfile, classify_disconnect_text,
};

const DAY_SKY: [u8; 4] = [235, 195, 130, 255];
const NIGHT_SKY: [u8; 4] = [68, 34, 24, 255];

fn make_solid_frame(
    width: u32,
    height: u32,
    dpi_scale: f32,
    captured_at_ms: u64,
    bgra: [u8; 4],
) -> FrameBuffer {
    let byte_len = (width as usize) * (height as usize) * 4;
    let mut bgra_pixels = vec![0u8; byte_len];
    let mut tile = [0u8; 4096];
    for chunk in tile.as_chunks_mut::<4>().0 {
        *chunk = bgra;
    }
    let mut offset = 0usize;
    while offset < byte_len {
        let take = (byte_len - offset).min(tile.len());
        bgra_pixels[offset..offset + take].copy_from_slice(&tile[..take]);
        offset += take;
    }
    FrameBuffer {
        width,
        height,
        dpi_scale,
        captured_at_ms,
        bgra_pixels,
    }
}

fn fill_rect(frame: &mut FrameBuffer, rect: PixelRect, bgra: [u8; 4]) {
    let clamped = rect.clamp_to(frame.width, frame.height);
    for y in clamped.y..clamped.bottom() {
        for x in clamped.x..clamped.right() {
            let idx = ((y as usize) * (frame.width as usize) + (x as usize)) * 4;
            frame.bgra_pixels[idx..idx + 4].copy_from_slice(&bgra);
        }
    }
}

fn draw_topbar(frame: &mut FrameBuffer, rect: PixelRect) {
    fill_rect(frame, rect, [32, 30, 28, 255]);
    let icon_size = (rect.height / 2).max(6);
    let icon_y = rect.y + (rect.height.saturating_sub(icon_size)) / 2;
    for i in 0..4u32 {
        let icon_x = rect.x + 16 + i * (icon_size + 14);
        fill_rect(
            frame,
            PixelRect {
                x: icon_x,
                y: icon_y,
                width: icon_size,
                height: icon_size,
            },
            [235, 235, 235, 255],
        );
    }
}

fn draw_pollen_bar(frame: &mut FrameBuffer, bar_rect: PixelRect, fill_pct: f32) {
    fill_rect(frame, bar_rect, [22, 22, 26, 255]);
    let inset_x = (bar_rect.width / 24).min(bar_rect.width / 4);
    let inset_y = (bar_rect.height / 6).min(bar_rect.height / 4);
    let inner = PixelRect {
        x: bar_rect.x + inset_x,
        y: bar_rect.y + inset_y,
        width: bar_rect.width.saturating_sub(inset_x * 2),
        height: bar_rect.height.saturating_sub(inset_y * 2),
    };
    fill_rect(frame, inner, [36, 36, 40, 255]);
    let fill_w = ((inner.width as f32) * (fill_pct / 100.0)).round() as u32;
    if fill_w > 0 {
        fill_rect(
            frame,
            PixelRect {
                x: inner.x,
                y: inner.y,
                width: fill_w.min(inner.width),
                height: inner.height,
            },
            [30, 170, 245, 255],
        );
    }
}

fn draw_haste_tile(frame: &mut FrameBuffer, rect: PixelRect, stacks: u8) {
    let clamped = rect.clamp_to(frame.width, frame.height);
    if clamped.is_empty() {
        return;
    }
    let tile_bg = [28u8, 28, 34, 255];
    let bolt_fg = [22u8, 232, 252, 255];
    for dy in 0..clamped.height {
        let ty = ((dy as usize) * 16 / (clamped.height as usize)).min(15);
        for dx in 0..clamped.width {
            let tx = ((dx as usize) * 16 / (clamped.width as usize)).min(15);
            let px = if HASTE_ICON_TEMPLATE_16X16[ty * 16 + tx] > 128 {
                bolt_fg
            } else {
                tile_bg
            };
            let idx = (((clamped.y + dy) as usize) * (frame.width as usize)
                + ((clamped.x + dx) as usize))
                * 4;
            frame.bgra_pixels[idx..idx + 4].copy_from_slice(&px);
        }
    }

    if (1..=10).contains(&stacks) {
        let bx = clamped.x + ((clamped.width as f32) * 0.44).round() as u32;
        let by = clamped.y + ((clamped.height as f32) * 0.46).round() as u32;
        let br = clamped.x + ((clamped.width as f32) * 0.98).round() as u32;
        let bb = clamped.y + ((clamped.height as f32) * 0.98).round() as u32;
        let badge = PixelRect {
            x: bx,
            y: by,
            width: br.saturating_sub(bx).max(1),
            height: bb.saturating_sub(by).max(1),
        }
        .clamp_to(frame.width, frame.height);
        let template = &STACK_BADGE_TEMPLATES_10X10[usize::from(stacks - 1)];
        for dy in 0..badge.height {
            let ty = ((dy as usize) * 10 / (badge.height as usize)).min(9);
            for dx in 0..badge.width {
                let tx = ((dx as usize) * 10 / (badge.width as usize)).min(9);
                let px = if template[ty * 10 + tx] > 128 {
                    [246u8, 246, 246, 255]
                } else {
                    [22u8, 22, 26, 255]
                };
                let idx = (((badge.y + dy) as usize) * (frame.width as usize)
                    + ((badge.x + dx) as usize))
                    * 4;
                frame.bgra_pixels[idx..idx + 4].copy_from_slice(&px);
            }
        }
    }
}

fn draw_death_cues(frame: &mut FrameBuffer, profile: &VisionProfile) {
    let mapper = ViewportMapper::new(profile);
    let bx = (frame.width / 18).max(4);
    let by = (frame.height / 18).max(4);
    let red = [34u8, 30, 212, 255];

    fill_rect(
        frame,
        PixelRect {
            x: 0,
            y: 0,
            width: frame.width,
            height: by,
        },
        red,
    );
    fill_rect(
        frame,
        PixelRect {
            x: 0,
            y: frame.height.saturating_sub(by),
            width: frame.width,
            height: by,
        },
        red,
    );
    fill_rect(
        frame,
        PixelRect {
            x: 0,
            y: 0,
            width: bx,
            height: frame.height,
        },
        red,
    );
    fill_rect(
        frame,
        PixelRect {
            x: frame.width.saturating_sub(bx),
            y: 0,
            width: bx,
            height: frame.height,
        },
        red,
    );

    let health_roi = mapper.resolve_proportional_roi(
        frame.width,
        frame.height,
        frame.dpi_scale,
        RoiId::HealthBar,
    );
    fill_rect(frame, health_roi, [160, 160, 165, 255]);
    let inner = PixelRect {
        x: health_roi.x + 1,
        y: health_roi.y + 1,
        width: health_roi.width.saturating_sub(2),
        height: health_roi.height.saturating_sub(2),
    };
    fill_rect(frame, inner, [26, 26, 30, 255]);
    fill_rect(
        frame,
        PixelRect {
            x: inner.x,
            y: inner.y,
            width: (inner.width / 5).max(4),
            height: inner.height,
        },
        [34, 34, 220, 255],
    );
}

struct FarmingFrameSpec {
    width: u32,
    height: u32,
    dpi_scale: f32,
    ts: u64,
    night: bool,
    haste_stacks: Option<u8>,
    dead: bool,
}

fn build_farming_frame(profile: &VisionProfile, spec: &FarmingFrameSpec) -> FrameBuffer {
    let mapper = ViewportMapper::new(profile);
    let mut frame = make_solid_frame(
        spec.width,
        spec.height,
        spec.dpi_scale,
        spec.ts,
        if spec.night { NIGHT_SKY } else { DAY_SKY },
    );

    if spec.dead {
        draw_death_cues(&mut frame, profile);
    }

    let tb = mapper.resolve_proportional_roi(spec.width, spec.height, spec.dpi_scale, RoiId::Topbar);
    draw_topbar(&mut frame, tb);
    let partial = HudAnchors {
        topbar: Some(tb),
        ..HudAnchors::default()
    };
    let pb = mapper.resolve_roi(&frame, &partial, RoiId::PollenBar);
    draw_pollen_bar(&mut frame, pb, 58.0);

    if let Some(stacks) = spec.haste_stacks {
        let strip =
            mapper.resolve_proportional_roi(spec.width, spec.height, spec.dpi_scale, RoiId::BuffStrip);
        let slot_size = strip.height.clamp(16, strip.width);
        draw_haste_tile(
            &mut frame,
            PixelRect {
                x: strip.x + slot_size + 6,
                y: strip.y,
                width: slot_size,
                height: slot_size,
            },
            stacks,
        );
    }

    frame
}

fn build_disconnect_modal_frame(
    profile: &VisionProfile,
    width: u32,
    height: u32,
    dpi_scale: f32,
    ts: u64,
) -> FrameBuffer {
    let mapper = ViewportMapper::new(profile);
    let mut frame = make_solid_frame(width, height, dpi_scale, ts, [48, 46, 44, 255]);
    let modal = mapper.resolve_proportional_roi(width, height, dpi_scale, RoiId::DisconnectModal);

    fill_rect(&mut frame, modal, [61, 59, 57, 255]);

    let body_h = (modal.height * 70) / 100;
    let line_h = (modal.height / 24).max(3);
    for idx in 0..3u32 {
        fill_rect(
            &mut frame,
            PixelRect {
                x: modal.x + modal.width / 8,
                y: modal.y + (body_h * (idx + 1)) / 4,
                width: (modal.width * 3) / 4,
                height: line_h,
            },
            [232, 232, 234, 255],
        );
    }

    let btn_y = modal.y + body_h + (modal.height - body_h) / 5;
    let btn_h = ((modal.height - body_h) * 3) / 5;
    let btn_w = (modal.width * 34) / 100;
    fill_rect(
        &mut frame,
        PixelRect {
            x: modal.x + (modal.width * 12) / 100,
            y: btn_y,
            width: btn_w,
            height: btn_h,
        },
        [236, 236, 238, 255],
    );
    fill_rect(
        &mut frame,
        PixelRect {
            x: modal.x + (modal.width * 54) / 100,
            y: btn_y,
            width: btn_w,
            height: btn_h,
        },
        [214, 214, 218, 255],
    );

    frame
}

fn assert_confidences_clamped(c: SignalConfidences) {
    for (name, v) in [
        ("hud_anchors", c.hud_anchors),
        ("bag_fill", c.bag_fill),
        ("hive_prompt", c.hive_prompt),
        ("hive_balloon", c.hive_balloon),
        ("haste_stacks", c.haste_stacks),
        ("is_dead", c.is_dead),
        ("disconnect", c.disconnect),
    ] {
        assert!(
            v.is_finite() && (0.0..=1.0).contains(&v),
            "confidence `{name}` = {v} out of [0.0, 1.0]"
        );
    }
}

struct ScriptedPipeline {
    outputs: VecDeque<Result<GameFacts, VisionError>>,
}

impl ScriptedPipeline {
    fn new(outputs: Vec<Result<GameFacts, VisionError>>) -> Self {
        Self {
            outputs: outputs.into(),
        }
    }
}

impl VisionPipeline for ScriptedPipeline {
    fn analyze(&mut self, frame: &FrameBuffer) -> Result<GameFacts, VisionError> {
        if frame.width == 0 || frame.height == 0 {
            return Err(VisionError::InvalidFrameDimensions {
                width: frame.width,
                height: frame.height,
            });
        }
        self.outputs
            .pop_front()
            .unwrap_or_else(|| Ok(GameFacts::default()))
    }
}

fn dummy_frame(ts: u64) -> FrameBuffer {
    make_solid_frame(16, 16, 1.0, ts, [0, 0, 0, 255])
}

#[test]
fn full_stateless_pipeline_enforces_modal_ocr_gating_extracts_all_signals_and_meets_5ms_budget() {
    let stub = StubTextRecognizer::with_lines(vec![RecognizedLine {
        text: "Please check your internet connection (Error Code: 277)".to_owned(),
        rect: PixelRect {
            x: 8,
            y: 12,
            width: 240,
            height: 22,
        },
        confidence: 0.96,
    }]);
    let mut pipeline = DefaultVisionPipeline::with_recognizer(stub).expect("pipeline");
    let profile = pipeline.profile().clone();

    // 1. Normal farming frame -> 0 OCR calls
    let normal = build_farming_frame(
        &profile,
        &FarmingFrameSpec {
            width: 1920,
            height: 1080,
            dpi_scale: 1.0,
            ts: 1_000,
            night: false,
            haste_stacks: None,
            dead: false,
        },
    );
    let facts_normal = pipeline.analyze(&normal).expect("normal frame");
    assert_eq!(facts_normal.haste_stacks, 0);
    assert!(!facts_normal.is_dead);
    assert!(!facts_normal.is_disconnected);
    assert_eq!(facts_normal.disconnect_reason, None);
    assert_confidences_clamped(facts_normal.confidences);
    assert_eq!(pipeline.recognizer().call_count(), 0);

    // 2. Haste 1..=10 frames -> exact stacks, strictly 0 OCR calls
    for expected in [1u8, 3, 7, 10] {
        let haste_frame = build_farming_frame(
            &profile,
            &FarmingFrameSpec {
                width: 1920,
                height: 1080,
                dpi_scale: 1.0,
                ts: 2_000 + u64::from(expected),
                night: expected % 2 == 1,
                haste_stacks: Some(expected),
                dead: false,
            },
        );
        let facts = pipeline.analyze(&haste_frame).expect("haste frame");
        assert_eq!(facts.haste_stacks, expected);
        assert!(facts.confidences.haste_stacks >= 0.75);
        assert!(!facts.is_dead);
        assert!(!facts.is_disconnected);
        assert_confidences_clamped(facts.confidences);
        assert_eq!(
            pipeline.recognizer().call_count(),
            0,
            "Haste frame must NEVER invoke TextRecognizer (PROHIB-02)"
        );
    }

    // 3. Character death frame -> is_dead = true, strictly 0 OCR calls
    let death_frame = build_farming_frame(
        &profile,
        &FarmingFrameSpec {
            width: 1920,
            height: 1080,
            dpi_scale: 1.0,
            ts: 3_000,
            night: true,
            haste_stacks: None,
            dead: true,
        },
    );
    let facts_dead = pipeline.analyze(&death_frame).expect("death frame");
    assert!(facts_dead.is_dead);
    assert!(facts_dead.confidences.is_dead >= 0.75);
    assert!(!facts_dead.is_disconnected);
    assert_confidences_clamped(facts_dead.confidences);
    assert_eq!(
        pipeline.recognizer().call_count(),
        0,
        "Death frame must NEVER invoke TextRecognizer (PROHIB-02)"
    );

    // 4. Blank loading screen + minimal 1x1 frame -> Ok, 0 OCR calls
    let blank = make_solid_frame(1920, 1080, 1.0, 3_500, [16, 16, 16, 255]);
    let facts_blank = pipeline.analyze(&blank).expect("blank frame");
    assert!(!facts_blank.is_dead);
    assert!(!facts_blank.is_disconnected);
    assert_eq!(facts_blank.haste_stacks, 0);
    assert_eq!(pipeline.recognizer().call_count(), 0);

    let tiny = make_solid_frame(1, 1, 1.0, 3_600, [30, 30, 30, 255]);
    let facts_tiny = pipeline.analyze(&tiny).expect("1x1 frame");
    assert!(!facts_tiny.is_dead);
    assert!(!facts_tiny.is_disconnected);
    assert_eq!(facts_tiny.haste_stacks, 0);
    assert_eq!(pipeline.recognizer().call_count(), 0);

    // 5. Non-modal 1080p hot-path latency across 20 iterations MUST stay strictly < 5.0 ms (D-07)
    let haste_bench = build_farming_frame(
        &profile,
        &FarmingFrameSpec {
            width: 1920,
            height: 1080,
            dpi_scale: 1.0,
            ts: 4_000,
            night: false,
            haste_stacks: Some(5),
            dead: false,
        },
    );
    let _ = pipeline.analyze(&haste_bench).expect("warmup");
    let iterations = 20u32;
    let start = Instant::now();
    for _ in 0..iterations {
        let f = pipeline.analyze(&haste_bench).expect("bench");
        assert_eq!(f.haste_stacks, 5);
        assert!(!f.is_disconnected);
    }
    let mean_ms = (start.elapsed().as_secs_f64() * 1000.0) / f64::from(iterations);
    assert!(
        mean_ms < 5.0,
        "1080p non-modal full pipeline exceeded 5.0 ms budget: mean {mean_ms:.2} ms/frame"
    );
    assert_eq!(
        pipeline.recognizer().call_count(),
        0,
        "zero OCR calls after 20 non-modal benchmark iterations (PROHIB-02)"
    );

    // 6. Disconnect modal frame -> OCR invoked EXACTLY ONCE (0 -> 1), typed reason extracted
    let modal = build_disconnect_modal_frame(&profile, 1920, 1080, 1.0, 5_000);
    let facts_disc = pipeline.analyze(&modal).expect("disconnect modal frame");
    assert!(facts_disc.is_disconnected);
    assert_eq!(facts_disc.disconnect_reason, Some(DisconnectReason::Error277));
    assert!(facts_disc.confidences.disconnect >= 0.85);
    assert_confidences_clamped(facts_disc.confidences);
    assert_eq!(
        pipeline.recognizer().call_count(),
        1,
        "Disconnect modal frame must invoke TextRecognizer EXACTLY ONCE (PROHIB-02, T-02-14)"
    );

    // 7. Statelessness check (D-11): analyzing normal frame after modal yields bit-identical normal facts
    // and keeps recognizer call count at 1.
    let facts_normal_again = pipeline.analyze(&normal).expect("normal frame again");
    assert_eq!(facts_normal, facts_normal_again);
    assert_eq!(pipeline.recognizer().call_count(), 1);

    // 8. Sanity check re-exported UTF-8 classifier directly
    assert_eq!(
        classify_disconnect_text(&[RecognizedLine {
            text: "Déconnecté — idle for 20 minutes (278)".to_owned(),
            rect: PixelRect::default(),
            confidence: 0.9,
        }]),
        DisconnectReason::IdleKick
    );
}

#[test]
fn debounced_pipeline_enforces_single_frame_non_latching_and_n_frame_hysteresis() {
    let spike_facts = GameFacts {
        bag_fill_pct: 98.0,
        is_dead: true,
        is_disconnected: true,
        disconnect_reason: Some(DisconnectReason::Error277),
        hive_prompt: HivePromptKind::ClaimHive,
        ..GameFacts::default()
    };
    let calm_facts = GameFacts {
        bag_fill_pct: 42.0,
        is_dead: false,
        is_disconnected: false,
        disconnect_reason: None,
        hive_prompt: HivePromptKind::None,
        ..GameFacts::default()
    };

    // Sequence:
    // 1. calm (baseline non-full bag = 42.0)
    // 2. single spike -> MUST NOT latch any guarded signal (VISN-02 empty edge)
    // 3. calm -> breaks streak (glitch rejection: true -> false -> true)
    // 4. spike #1 -> still NOT latched
    // 5. spike #2 -> LATCHES all 4 signals on frame N = 2!
    // 6. single calm -> stays latched (no flicker off on 1 frame)
    // 7. calm #2 -> cleanly UNLATCHES all 4 signals
    let scripted = ScriptedPipeline::new(vec![
        Ok(calm_facts.clone()),
        Ok(spike_facts.clone()),
        Ok(calm_facts.clone()),
        Ok(spike_facts.clone()),
        Ok(spike_facts.clone()),
        Ok(calm_facts.clone()),
        Ok(calm_facts.clone()),
    ]);

    let mut debounced = DebouncedVisionPipeline::with_default_config(scripted);
    assert_eq!(
        debounced.config().bag_full_threshold_pct,
        DEFAULT_BAG_FULL_THRESHOLD_PCT
    );

    // Frame 1: calm
    let f1 = debounced.analyze(&dummy_frame(1)).unwrap();
    assert_eq!(f1.bag_fill_pct, 42.0);
    assert!(!f1.is_dead);
    assert!(!f1.is_disconnected);
    assert_eq!(f1.disconnect_reason, None);
    assert_eq!(f1.hive_prompt, HivePromptKind::None);

    // Frame 2: single spike -> MUST NOT latch
    let f2 = debounced.analyze(&dummy_frame(2)).unwrap();
    assert!(
        f2.bag_fill_pct < DEFAULT_BAG_FULL_THRESHOLD_PCT,
        "single-frame bag spike must NOT cross threshold, got {}",
        f2.bag_fill_pct
    );
    assert!(!f2.is_dead, "single-frame death spike must NOT latch");
    assert!(
        !f2.is_disconnected,
        "single-frame disconnect spike must NOT latch"
    );
    assert_eq!(f2.disconnect_reason, None);
    assert_eq!(f2.hive_prompt, HivePromptKind::None);

    // Frame 3: calm -> resets streak
    let f3 = debounced.analyze(&dummy_frame(3)).unwrap();
    assert!(!f3.is_dead && !f3.is_disconnected && f3.hive_prompt == HivePromptKind::None);

    // Frame 4: spike #1 after calm -> still NOT latched (true -> false -> true rejected)
    let f4 = debounced.analyze(&dummy_frame(4)).unwrap();
    assert!(f4.bag_fill_pct < DEFAULT_BAG_FULL_THRESHOLD_PCT);
    assert!(!f4.is_dead);
    assert!(!f4.is_disconnected);
    assert_eq!(f4.disconnect_reason, None);
    assert_eq!(f4.hive_prompt, HivePromptKind::None);

    // Frame 5: spike #2 -> LATCHES cleanly!
    let f5 = debounced.analyze(&dummy_frame(5)).unwrap();
    assert_eq!(f5.bag_fill_pct, 98.0);
    assert!(f5.is_dead);
    assert!(f5.is_disconnected);
    assert_eq!(f5.disconnect_reason, Some(DisconnectReason::Error277));
    assert_eq!(f5.hive_prompt, HivePromptKind::ClaimHive);

    // Frame 6: single calm frame -> stays latched (no flicker)
    let f6 = debounced.analyze(&dummy_frame(6)).unwrap();
    assert!(f6.bag_fill_pct >= DEFAULT_BAG_FULL_THRESHOLD_PCT);
    assert!(f6.is_dead);
    assert!(f6.is_disconnected);
    assert_eq!(f6.disconnect_reason, Some(DisconnectReason::Error277));
    assert_eq!(f6.hive_prompt, HivePromptKind::ClaimHive);

    // Frame 7: second consecutive calm frame -> cleanly unlatches!
    let f7 = debounced.analyze(&dummy_frame(7)).unwrap();
    assert_eq!(f7.bag_fill_pct, 42.0);
    assert!(!f7.is_dead);
    assert!(!f7.is_disconnected);
    assert_eq!(f7.disconnect_reason, None);
    assert_eq!(f7.hive_prompt, HivePromptKind::None);
}

#[test]
fn debounced_pipeline_reset_clears_partial_streaks_and_latched_state() {
    let spike = GameFacts {
        bag_fill_pct: 99.0,
        is_dead: true,
        is_disconnected: true,
        disconnect_reason: Some(DisconnectReason::IdleKick),
        hive_prompt: HivePromptKind::MakeHoney,
        ..GameFacts::default()
    };

    // Configure N = 3 to test both partial buildup (N - 1 = 2 frames) and post-latch reset()
    let cfg = DebounceConfig {
        bag_full_threshold_pct: 95.0,
        bag_full_frames: 3,
        death_frames: 3,
        disconnect_frames: 3,
        hive_prompt_frames: 3,
    };

    let scripted = ScriptedPipeline::new(vec![
        // Partial buildup (2 frames)
        Ok(spike.clone()),
        Ok(spike.clone()),
        // After reset #1: fresh 3 frames needed
        Ok(spike.clone()),
        Ok(spike.clone()),
        Ok(spike.clone()),
        // After reset #2 (while fully latched): single frame MUST NOT immediately latch
        Ok(spike.clone()),
        Ok(spike.clone()),
        Ok(spike.clone()),
    ]);

    let mut debounced = DebouncedVisionPipeline::new(scripted, cfg);

    // 2 partial frames (N - 1) -> not latched
    let _ = debounced.analyze(&dummy_frame(1)).unwrap();
    let p2 = debounced.analyze(&dummy_frame(2)).unwrap();
    assert!(!p2.is_dead && !p2.is_disconnected && p2.bag_fill_pct < 95.0);

    // Reset clears partial streak (T-02-15)
    debounced.reset();

    // Frame 1 & 2 after reset MUST NOT latch yet
    let r1 = debounced.analyze(&dummy_frame(3)).unwrap();
    assert!(!r1.is_dead && !r1.is_disconnected && r1.bag_fill_pct < 95.0);
    assert_eq!(r1.disconnect_reason, None);
    assert_eq!(r1.hive_prompt, HivePromptKind::None);

    let r2 = debounced.analyze(&dummy_frame(4)).unwrap();
    assert!(!r2.is_dead && !r2.is_disconnected && r2.bag_fill_pct < 95.0);

    // Frame 3 after reset latches everything
    let r3 = debounced.analyze(&dummy_frame(5)).unwrap();
    assert!(r3.is_dead && r3.is_disconnected && r3.bag_fill_pct >= 95.0);
    assert_eq!(r3.disconnect_reason, Some(DisconnectReason::IdleKick));
    assert_eq!(r3.hive_prompt, HivePromptKind::MakeHoney);

    // Reset while fully latched clears latched state completely
    debounced.reset();

    let after1 = debounced.analyze(&dummy_frame(6)).unwrap();
    assert!(!after1.is_dead);
    assert!(!after1.is_disconnected);
    assert_eq!(after1.disconnect_reason, None);
    assert!(after1.bag_fill_pct < 95.0);
    assert_eq!(after1.hive_prompt, HivePromptKind::None);

    let after2 = debounced.analyze(&dummy_frame(7)).unwrap();
    assert!(!after2.is_dead && !after2.is_disconnected && after2.bag_fill_pct < 95.0);

    let after3 = debounced.analyze(&dummy_frame(8)).unwrap();
    assert!(after3.is_dead && after3.is_disconnected && after3.bag_fill_pct >= 95.0);
    assert_eq!(after3.disconnect_reason, Some(DisconnectReason::IdleKick));
    assert_eq!(after3.hive_prompt, HivePromptKind::MakeHoney);
}

#[test]
fn debounce_config_sanitizes_zero_counts_supports_disabled_and_preserves_streaks_on_error() {
    // 1. Zero counts sanitize to 1, NaN threshold sanitizes to DEFAULT_BAG_FULL_THRESHOLD_PCT
    let raw = DebounceConfig {
        bag_full_threshold_pct: f32::NAN,
        bag_full_frames: 0,
        death_frames: 0,
        disconnect_frames: 0,
        hive_prompt_frames: 0,
    };
    let sanitized = raw.sanitized();
    assert_eq!(
        sanitized.bag_full_threshold_pct,
        DEFAULT_BAG_FULL_THRESHOLD_PCT
    );
    assert_eq!(sanitized.bag_full_frames, 1);
    assert_eq!(sanitized.death_frames, 1);
    assert_eq!(sanitized.disconnect_frames, 1);
    assert_eq!(sanitized.hive_prompt_frames, 1);

    // 2. DebounceConfig::disabled() passes every signal through immediately on frame 1
    let spike = GameFacts {
        bag_fill_pct: 97.5,
        is_dead: true,
        is_disconnected: true,
        disconnect_reason: Some(DisconnectReason::Error267),
        hive_prompt: HivePromptKind::ClaimHive,
        ..GameFacts::default()
    };
    let mut disabled = DebouncedVisionPipeline::new(
        ScriptedPipeline::new(vec![Ok(spike.clone())]),
        DebounceConfig::disabled(),
    );
    let immediate = disabled.analyze(&dummy_frame(1)).unwrap();
    assert_eq!(immediate.bag_fill_pct, 97.5);
    assert!(immediate.is_dead);
    assert!(immediate.is_disconnected);
    assert_eq!(immediate.disconnect_reason, Some(DisconnectReason::Error267));
    assert_eq!(immediate.hive_prompt, HivePromptKind::ClaimHive);

    // 3. Inner VisionError propagates without mutating or corrupting active hysteresis streaks
    let mut guarded = DebouncedVisionPipeline::with_default_config(ScriptedPipeline::new(vec![
        Ok(spike.clone()), // frame 1: streak = 1 (not latched)
        // frame 2 will pass a 0x0 frame -> Err(InvalidFrameDimensions) without touching streak!
        Ok(spike), // frame 3: streak = 2 -> latches cleanly!
    ]));

    let step1 = guarded.analyze(&dummy_frame(10)).unwrap();
    assert!(!step1.is_dead && !step1.is_disconnected && step1.bag_fill_pct < 95.0);

    let zero_frame = FrameBuffer {
        width: 0,
        height: 0,
        dpi_scale: 1.0,
        captured_at_ms: 11,
        bgra_pixels: Vec::new(),
    };
    assert_eq!(
        guarded.analyze(&zero_frame),
        Err(VisionError::InvalidFrameDimensions {
            width: 0,
            height: 0,
        })
    );

    let step3 = guarded.analyze(&dummy_frame(12)).unwrap();
    assert!(step3.is_dead);
    assert!(step3.is_disconnected);
    assert_eq!(step3.disconnect_reason, Some(DisconnectReason::Error267));
    assert!(step3.bag_fill_pct >= 95.0);
    assert_eq!(step3.hive_prompt, HivePromptKind::ClaimHive);
}
