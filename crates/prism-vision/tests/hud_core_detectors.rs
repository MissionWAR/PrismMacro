//! Multi-DPI, day/night, overlay, blank/loading-screen, zero-OCR, stateless determinism, and
//! sub-5 ms hot-path integration tests for `DefaultVisionPipeline` (`VISN-02`, `D-07`, `D-09`,
//! `D-10`, `D-11`, `D-12`, `PROHIB-02`, `T-02-12`, `T-02-13`).

use std::time::Instant;

use prism_ports::FrameBuffer;
use prism_vision::{
    DefaultVisionPipeline, HivePromptKind, HudAnchors, PixelRect, RoiId, SignalConfidences,
    StubTextRecognizer, ViewportMapper, VisionError, VisionPipeline, VisionProfile,
};

const DAY_SKY: [u8; 4] = [235, 195, 130, 255];
const NIGHT_SKY: [u8; 4] = [68, 34, 24, 255];
const CLAIM_BANNER: [u8; 4] = [85, 215, 60, 255];
const HONEY_BANNER: [u8; 4] = [28, 175, 245, 255];
const BALLOON_PINK: [u8; 4] = [185, 40, 245, 255];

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

fn draw_pollen_bar(frame: &mut FrameBuffer, bar_rect: PixelRect, fill_pct: f32, night: bool) {
    fill_rect(frame, bar_rect, [22, 22, 26, 255]);
    let inset_x = (bar_rect.width / 24).min(bar_rect.width / 4);
    let inset_y = (bar_rect.height / 6).min(bar_rect.height / 4);
    let inner = PixelRect {
        x: bar_rect.x + inset_x,
        y: bar_rect.y + inset_y,
        width: bar_rect.width.saturating_sub(inset_x * 2),
        height: bar_rect.height.saturating_sub(inset_y * 2),
    };
    let track = if night {
        [24, 24, 28, 255]
    } else {
        [38, 38, 42, 255]
    };
    fill_rect(frame, inner, track);

    let fill_w = ((inner.width as f32) * (fill_pct / 100.0)).round() as u32;
    if fill_w > 0 {
        let (r, g, b): (u8, u8, u8) = if fill_pct < 50.0 {
            (246, 215, 36)
        } else if fill_pct < 85.0 {
            (248, 155, 26)
        } else {
            (238, 42, 30)
        };
        let scale = if night { 0.74f32 } else { 1.0f32 };
        let fill_bgra = [
            (f32::from(b) * scale) as u8,
            (f32::from(g) * scale) as u8,
            (f32::from(r) * scale) as u8,
            255,
        ];
        fill_rect(
            frame,
            PixelRect {
                x: inner.x,
                y: inner.y,
                width: fill_w.min(inner.width),
                height: inner.height,
            },
            fill_bgra,
        );
    }

    // Centered white numeric overlay band simulating "125,000 / 250,000"
    let text_w = ((inner.width as f32) * 0.10).round() as u32;
    let text_h = (inner.height / 2).max(4);
    fill_rect(
        frame,
        PixelRect {
            x: inner.x + (inner.width.saturating_sub(text_w)) / 2,
            y: inner.y + (inner.height.saturating_sub(text_h)) / 2,
            width: text_w,
            height: text_h,
        },
        [246, 246, 246, 255],
    );
}

fn draw_keycap_e(frame: &mut FrameBuffer, rect: PixelRect) {
    fill_rect(frame, rect, [28, 28, 32, 255]);
    let bw = (rect.width / 16).max(1);
    let bh = (rect.height / 16).max(1);
    fill_rect(
        frame,
        PixelRect {
            x: rect.x + bw,
            y: rect.y + bh,
            width: rect.width.saturating_sub(bw * 2),
            height: rect.height.saturating_sub(bh * 2),
        },
        [242, 242, 242, 255],
    );

    let sx = |u: u32| rect.x + (u * rect.width) / 16;
    let sy = |v: u32| rect.y + (v * rect.height) / 16;
    let sw = |u: u32| ((u * rect.width) / 16).max(1);
    let sh = |v: u32| ((v * rect.height) / 16).max(1);
    let stroke = [24, 24, 28, 255];

    fill_rect(
        frame,
        PixelRect {
            x: sx(4),
            y: sy(3),
            width: sw(2),
            height: sh(10),
        },
        stroke,
    );
    fill_rect(
        frame,
        PixelRect {
            x: sx(4),
            y: sy(3),
            width: sw(8),
            height: sh(2),
        },
        stroke,
    );
    fill_rect(
        frame,
        PixelRect {
            x: sx(4),
            y: sy(7),
            width: sw(7),
            height: sh(2),
        },
        stroke,
    );
    fill_rect(
        frame,
        PixelRect {
            x: sx(4),
            y: sy(11),
            width: sw(8),
            height: sh(2),
        },
        stroke,
    );
}

fn draw_hive_prompt(frame: &mut FrameBuffer, roi: PixelRect, prompt: HivePromptKind) {
    let accent = match prompt {
        HivePromptKind::ClaimHive => CLAIM_BANNER,
        HivePromptKind::MakeHoney => HONEY_BANNER,
        HivePromptKind::None => return,
    };
    fill_rect(frame, roi, accent);
    let side = ((roi.height as f32) * 0.74).round().max(12.0) as u32;
    let kx = roi.x + (roi.width / 16).max(4);
    let ky = roi.y + (roi.height.saturating_sub(side)) / 2;
    draw_keycap_e(
        frame,
        PixelRect {
            x: kx,
            y: ky,
            width: side,
            height: side,
        },
    );
}

fn draw_balloon(frame: &mut FrameBuffer, roi: PixelRect) {
    let bw = (roi.width / 4).max(24);
    let bh = (roi.height / 3).max(24);
    fill_rect(
        frame,
        PixelRect {
            x: roi.x + (roi.width - bw) / 2,
            y: roi.y + (roi.height - bh) / 2,
            width: bw,
            height: bh,
        },
        BALLOON_PINK,
    );
}

fn draw_overlay(frame: &mut FrameBuffer, rect: PixelRect) {
    fill_rect(frame, rect, [34, 34, 38, 255]);
    let mut y = rect.y + 12;
    while y + 8 < rect.bottom() {
        fill_rect(
            frame,
            PixelRect {
                x: rect.x + 10,
                y,
                width: rect.width.saturating_sub(28),
                height: 6,
            },
            [225, 225, 230, 255],
        );
        y += 20;
    }
}

struct SyntheticHudSpec {
    width: u32,
    height: u32,
    dpi_scale: f32,
    timestamp_ms: u64,
    night: bool,
    fill_pct: f32,
    prompt: HivePromptKind,
    balloon: bool,
    chat_open: bool,
    leaderboard_open: bool,
}

fn build_hud_frame(profile: &VisionProfile, spec: &SyntheticHudSpec) -> FrameBuffer {
    let mapper = ViewportMapper::new(profile);
    let sky = if spec.night { NIGHT_SKY } else { DAY_SKY };
    let mut frame = make_solid_frame(
        spec.width,
        spec.height,
        spec.dpi_scale,
        spec.timestamp_ms,
        sky,
    );

    let tb = mapper.resolve_proportional_roi(spec.width, spec.height, spec.dpi_scale, RoiId::Topbar);
    draw_topbar(&mut frame, tb);
    let partial_tb = HudAnchors {
        topbar: Some(tb),
        ..HudAnchors::default()
    };

    let pb = mapper.resolve_roi(&frame, &partial_tb, RoiId::PollenBar);
    draw_pollen_bar(&mut frame, pb, spec.fill_pct, spec.night);
    let full_anchors = HudAnchors {
        topbar: Some(tb),
        pollen_bar: Some(pb),
        quest_panel: None,
    };

    let prompt_roi = mapper.resolve_roi(&frame, &full_anchors, RoiId::HivePrompt);
    draw_hive_prompt(&mut frame, prompt_roi, spec.prompt);

    if spec.balloon {
        let balloon_roi = mapper.resolve_roi(&frame, &full_anchors, RoiId::HiveBalloon);
        draw_balloon(&mut frame, balloon_roi);
    }
    if spec.chat_open {
        let chat_roi = mapper.resolve_roi(&frame, &full_anchors, RoiId::ChatOverlay);
        draw_overlay(&mut frame, chat_roi);
    }
    if spec.leaderboard_open {
        let lb_roi = mapper.resolve_roi(&frame, &full_anchors, RoiId::LeaderboardOverlay);
        draw_overlay(&mut frame, lb_roi);
    }

    frame
}

fn assert_confidences_in_unit_range(c: SignalConfidences, ceiling: f32) {
    for (name, val) in [
        ("hud_anchors", c.hud_anchors),
        ("bag_fill", c.bag_fill),
        ("hive_prompt", c.hive_prompt),
        ("hive_balloon", c.hive_balloon),
        ("haste_stacks", c.haste_stacks),
        ("is_dead", c.is_dead),
        ("disconnect", c.disconnect),
    ] {
        assert!(
            val.is_finite() && val >= 0.0 && val <= ceiling + 1e-6,
            "confidence `{name}` = {val} out of bounds [0.0, {ceiling}]"
        );
    }
}

#[test]
fn stateless_pipeline_extracts_core_hud_facts_across_d04_resolutions_and_day_night() {
    let mut pipeline = DefaultVisionPipeline::embedded_default().expect("embedded profile");
    let profile = pipeline.profile().clone();

    let d04_matrix = [
        (1920u32, 1080u32, 1.0f32),
        (1920, 1080, 1.25),
        (2560, 1440, 1.25),
        (2560, 1440, 1.5),
        (3840, 2160, 1.5),
        (1280, 720, 1.0),
        (1366, 768, 1.0),
    ];

    for (idx, &(w, h, dpi)) in d04_matrix.iter().enumerate() {
        for night in [false, true] {
            let prompt = match (idx + usize::from(night)) % 3 {
                0 => HivePromptKind::ClaimHive,
                1 => HivePromptKind::MakeHoney,
                _ => HivePromptKind::None,
            };
            let balloon = (idx % 2 == 0) ^ night;
            let fill_pct = if night { 78.0 } else { 34.0 };
            let ts = 10_000 + (idx as u64) * 100 + u64::from(night);

            let frame = build_hud_frame(
                &profile,
                &SyntheticHudSpec {
                    width: w,
                    height: h,
                    dpi_scale: dpi,
                    timestamp_ms: ts,
                    night,
                    fill_pct,
                    prompt,
                    balloon,
                    chat_open: false,
                    leaderboard_open: false,
                },
            );

            let facts = pipeline
                .analyze(&frame)
                .expect("valid synthetic HUD frame must succeed");

            assert!(
                facts.hud_anchors_detected,
                "anchors should be detected at {w}x{h}@{dpi} (night={night})"
            );
            assert!(facts.hud_anchors.topbar.is_some());
            assert!(facts.hud_anchors.pollen_bar.is_some());
            assert_eq!(facts.frame_timestamp_ms, ts);
            assert!(
                (facts.bag_fill_pct - fill_pct).abs() <= 2.5,
                "bag_fill_pct mismatch at {w}x{h}@{dpi} (night={night}): expected {fill_pct}, got {}",
                facts.bag_fill_pct
            );
            assert_eq!(
                facts.hive_prompt, prompt,
                "hive_prompt mismatch at {w}x{h}@{dpi} (night={night})"
            );
            assert_eq!(
                facts.hive_balloon_present, balloon,
                "hive_balloon_present mismatch at {w}x{h}@{dpi} (night={night})"
            );
            assert!(!facts.chat_open);
            assert!(!facts.leaderboard_open);
            assert_eq!(facts.haste_stacks, 0);
            assert!(!facts.is_dead);
            assert!(!facts.is_disconnected);
            assert_eq!(facts.disconnect_reason, None);
            assert_confidences_in_unit_range(facts.confidences, 1.0);
        }
    }

    // Verify 100% stateless determinism (D-11): alternating frames A -> B -> A yields bit-identical output.
    let frame_a = build_hud_frame(
        &profile,
        &SyntheticHudSpec {
            width: 1920,
            height: 1080,
            dpi_scale: 1.0,
            timestamp_ms: 50_001,
            night: false,
            fill_pct: 92.0,
            prompt: HivePromptKind::MakeHoney,
            balloon: true,
            chat_open: true,
            leaderboard_open: false,
        },
    );
    let frame_b = build_hud_frame(
        &profile,
        &SyntheticHudSpec {
            width: 1920,
            height: 1080,
            dpi_scale: 1.0,
            timestamp_ms: 50_002,
            night: true,
            fill_pct: 15.0,
            prompt: HivePromptKind::None,
            balloon: false,
            chat_open: false,
            leaderboard_open: true,
        },
    );

    let first_a = pipeline.analyze(&frame_a).expect("frame_a first pass");
    let first_b = pipeline.analyze(&frame_b).expect("frame_b pass");
    let second_a = pipeline.analyze(&frame_a).expect("frame_a second pass");

    assert!(first_a.chat_open && !first_a.leaderboard_open);
    assert!(!first_b.chat_open && first_b.leaderboard_open);
    assert_eq!(
        first_a, second_a,
        "DefaultVisionPipeline must be 100% stateless across alternating frames (D-11)"
    );
}

#[test]
fn handles_blank_loading_screens_1x1_and_occluded_anchors_without_error_and_rejects_malformed() {
    let mut pipeline = DefaultVisionPipeline::embedded_default().expect("embedded profile");
    let profile = pipeline.profile().clone();
    let mapper = ViewportMapper::new(&profile);
    let scale_ceiling = profile.anchor_loss_confidence_scale;

    // 1. Uniform loading screens (VISN-02 empty edge, D-12, T-02-13)
    for bgra in [
        [0u8, 0, 0, 255],
        [30, 30, 30, 255],
        [128, 128, 128, 255],
        [255, 255, 255, 255],
    ] {
        let blank = make_solid_frame(1920, 1080, 1.0, 77_000, bgra);
        let facts = pipeline
            .analyze(&blank)
            .expect("valid blank loading screen must never fail with VisionError");
        assert!(!facts.hud_anchors_detected);
        assert_eq!(facts.hud_anchors, HudAnchors::default());
        assert_eq!(facts.bag_fill_pct, 0.0);
        assert_eq!(facts.hive_prompt, HivePromptKind::None);
        assert!(!facts.hive_balloon_present);
        assert!(!facts.chat_open);
        assert!(!facts.leaderboard_open);
        assert_eq!(facts.frame_timestamp_ms, 77_000);
        assert_confidences_in_unit_range(facts.confidences, scale_ceiling);
    }

    // 2. Minimal valid 1x1 BGRA frame (T-02-12)
    let tiny = make_solid_frame(1, 1, 1.0, 88_000, [40, 160, 240, 255]);
    let tiny_facts = pipeline
        .analyze(&tiny)
        .expect("valid 1x1 frame must return Ok(GameFacts)");
    assert!(!tiny_facts.hud_anchors_detected);
    assert_eq!(tiny_facts.hud_anchors, HudAnchors::default());
    assert_eq!(tiny_facts.bag_fill_pct, 0.0);
    assert_eq!(tiny_facts.hive_prompt, HivePromptKind::None);
    assert!(!tiny_facts.hive_balloon_present);
    assert!(!tiny_facts.chat_open);
    assert!(!tiny_facts.leaderboard_open);
    assert_confidences_in_unit_range(tiny_facts.confidences, scale_ceiling);

    // 3. Occluded frame: chat + leaderboard open with missing primary anchors (D-12)
    let mut occluded = make_solid_frame(1920, 1080, 1.0, 99_000, DAY_SKY);
    let chat_roi = mapper.resolve_proportional_roi(1920, 1080, 1.0, RoiId::ChatOverlay);
    let lb_roi = mapper.resolve_proportional_roi(1920, 1080, 1.0, RoiId::LeaderboardOverlay);
    let balloon_roi = mapper.resolve_proportional_roi(1920, 1080, 1.0, RoiId::HiveBalloon);
    draw_overlay(&mut occluded, chat_roi);
    draw_overlay(&mut occluded, lb_roi);
    // Draw a visible balloon without topbar/pollen anchors to verify fallback confidence ceiling
    draw_balloon(&mut occluded, balloon_roi);

    let occ_facts = pipeline
        .analyze(&occluded)
        .expect("occluded frame must return Ok(GameFacts)");
    assert!(!occ_facts.hud_anchors_detected);
    assert!(occ_facts.chat_open);
    assert!(occ_facts.leaderboard_open);
    assert!(occ_facts.hive_balloon_present);
    assert!(occ_facts.confidences.hive_balloon > 0.0);
    assert_confidences_in_unit_range(occ_facts.confidences, scale_ceiling);

    // 4. Structurally invalid frames MUST still fail via validate_frame_buffer (T-02-12)
    let zero_frame = FrameBuffer {
        width: 0,
        height: 0,
        dpi_scale: 1.0,
        captured_at_ms: 0,
        bgra_pixels: Vec::new(),
    };
    assert_eq!(
        pipeline.analyze(&zero_frame),
        Err(VisionError::InvalidFrameDimensions {
            width: 0,
            height: 0,
        })
    );

    let truncated = FrameBuffer {
        width: 16,
        height: 16,
        dpi_scale: 1.0,
        captured_at_ms: 0,
        bgra_pixels: vec![0u8; 10],
    };
    assert_eq!(
        pipeline.analyze(&truncated),
        Err(VisionError::InvalidPixelBufferLen {
            expected: 16 * 16 * 4,
            actual: 10,
        })
    );

    let bad_dpi = FrameBuffer {
        width: 4,
        height: 4,
        dpi_scale: f32::NAN,
        captured_at_ms: 0,
        bgra_pixels: vec![0u8; 64],
    };
    assert_eq!(
        pipeline.analyze(&bad_dpi),
        Err(VisionError::InvalidDpiScale {
            reason: "non_finite",
        })
    );
}

#[test]
fn core_hud_pipeline_makes_zero_ocr_calls_and_meets_sub_5ms_hot_path_budget() {
    let mut pipeline =
        DefaultVisionPipeline::with_recognizer(StubTextRecognizer::new()).expect("pipeline");
    let profile = pipeline.profile().clone();

    // Exercise a wide variety of normal, day/night, overlay, prompt, balloon, and blank frames
    // and assert StubTextRecognizer::call_count() == 0 on EVERY frame (PROHIB-02, D-07).
    let frames = vec![
        build_hud_frame(
            &profile,
            &SyntheticHudSpec {
                width: 1920,
                height: 1080,
                dpi_scale: 1.0,
                timestamp_ms: 1,
                night: false,
                fill_pct: 64.0,
                prompt: HivePromptKind::ClaimHive,
                balloon: true,
                chat_open: false,
                leaderboard_open: false,
            },
        ),
        build_hud_frame(
            &profile,
            &SyntheticHudSpec {
                width: 1920,
                height: 1080,
                dpi_scale: 1.0,
                timestamp_ms: 2,
                night: true,
                fill_pct: 96.0,
                prompt: HivePromptKind::MakeHoney,
                balloon: false,
                chat_open: true,
                leaderboard_open: true,
            },
        ),
        make_solid_frame(1920, 1080, 1.0, 3, [0, 0, 0, 255]),
        make_solid_frame(1, 1, 1.0, 4, [255, 255, 255, 255]),
    ];

    for frame in &frames {
        let _ = pipeline.analyze(frame).expect("frame analysis must succeed");
        assert_eq!(
            pipeline.recognizer().call_count(),
            0,
            "core HUD tick must NEVER invoke TextRecognizer (PROHIB-02, D-07)"
        );
    }

    // Benchmark mean per-frame analyze() latency over 20 iterations on 1920x1080@1.0 (< 5.0 ms).
    let bench_1080p = &frames[0];
    // Warm up one call
    let _ = pipeline.analyze(bench_1080p).expect("warmup");
    let iterations = 20u32;
    let start_1080 = Instant::now();
    for _ in 0..iterations {
        let facts = pipeline.analyze(bench_1080p).expect("1080p bench");
        assert!(facts.hud_anchors_detected);
    }
    let elapsed_1080_ms = start_1080.elapsed().as_secs_f64() * 1000.0;
    let mean_1080_ms = elapsed_1080_ms / f64::from(iterations);
    assert!(
        mean_1080_ms < 5.0,
        "1080p core HUD hot path exceeded 5.0 ms budget: mean {mean_1080_ms:.2} ms/frame"
    );

    // Also verify bounded fast latency on 3840x2160@1.5 (4K).
    let bench_4k = build_hud_frame(
        &profile,
        &SyntheticHudSpec {
            width: 3840,
            height: 2160,
            dpi_scale: 1.5,
            timestamp_ms: 9,
            night: false,
            fill_pct: 52.0,
            prompt: HivePromptKind::MakeHoney,
            balloon: true,
            chat_open: false,
            leaderboard_open: false,
        },
    );
    let start_4k = Instant::now();
    for _ in 0..5u32 {
        let facts = pipeline.analyze(&bench_4k).expect("4K bench");
        assert!(facts.hud_anchors_detected);
    }
    let mean_4k_ms = (start_4k.elapsed().as_secs_f64() * 1000.0) / 5.0;
    assert!(
        mean_4k_ms < 20.0,
        "4K core HUD hot path exceeded 20.0 ms sanity bound: mean {mean_4k_ms:.2} ms/frame"
    );
    assert_eq!(
        pipeline.recognizer().call_count(),
        0,
        "zero OCR calls after full benchmark run (PROHIB-02)"
    );
}
