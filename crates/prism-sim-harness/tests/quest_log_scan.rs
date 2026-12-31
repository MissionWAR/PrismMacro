//! End-to-end Hexagonal Quest Log virtual-scroll, bottom-plateau, bounding, and mid-scroll
//! interruption integration test suite (`VISN-03`, `D-13`, `PROHIB-04`, `T-02-18`, `T-02-19`).

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::time::Duration;

use prism_core::{
    HARD_MAX_SCROLL_STEPS, QuestLogScanner, QuestScanConfig, QuestScanOutcome, SafeInputController,
};
use prism_ports::{LogicalKey, MouseButton, RunSignal, SignalState, WindowId};
use prism_sim_harness::{
    FaultKind, RecordedAction, VirtualClock, VirtualScrollCapture, VirtualScrollInputDriver,
    VirtualScrollViewport,
};
use prism_vision::{
    HudAnchors, PixelRect, QuestBearId, QuestLogStitcher, QuestStitchConfig, RecognizedLine,
    StubTextRecognizer, V1Bear, VisionProfile,
};

const FRAME_W: u32 = 1280;
const FRAME_H: u32 = 720;
const FRAME_DPI: f32 = 1.25;
const PANEL_RECT: PixelRect = PixelRect {
    x: 24,
    y: 120,
    width: 320,
    height: 360,
};
const CANVAS_H: u32 = 1140;
const PX_PER_NOTCH: u32 = 45;

struct QuestRowSpec {
    text: &'static str,
    bar_fill_ratio: Option<f32>,
    is_header: bool,
}

fn ten_quest_rows() -> Vec<QuestRowSpec> {
    vec![
        QuestRowSpec {
            text: "Black Bear",
            bar_fill_ratio: None,
            is_header: true,
        },
        QuestRowSpec {
            text: "Collect 49,999 / 50,000 Pollen from Sunflower Field",
            bar_fill_ratio: Some(0.995),
            is_header: false,
        },
        QuestRowSpec {
            text: "Mother Bear",
            bar_fill_ratio: None,
            is_header: true,
        },
        QuestRowSpec {
            text: "Collect 50,000 / 50,000 Pollen from Dandelion Field",
            bar_fill_ratio: Some(1.0),
            is_header: false,
        },
        QuestRowSpec {
            text: "Brown Bear",
            bar_fill_ratio: None,
            is_header: true,
        },
        QuestRowSpec {
            text: "Collect 10,000 / 25,000 Pollen from Clover Field",
            bar_fill_ratio: Some(0.40),
            is_header: false,
        },
        QuestRowSpec {
            text: "Panda Bear",
            bar_fill_ratio: None,
            is_header: true,
        },
        QuestRowSpec {
            text: "Defeat 3 / 5 Ladybugs",
            bar_fill_ratio: Some(0.60),
            is_header: false,
        },
        QuestRowSpec {
            text: "Science Bear",
            bar_fill_ratio: None,
            is_header: true,
        },
        QuestRowSpec {
            text: "Collect 12 / 12 Ability Tokens",
            bar_fill_ratio: Some(1.0),
            is_header: false,
        },
        QuestRowSpec {
            text: "Polar Bear",
            bar_fill_ratio: None,
            is_header: true,
        },
        QuestRowSpec {
            text: "Collect 5,000 / 15,000 Pollen from Pumpkin Patch",
            bar_fill_ratio: Some(0.33),
            is_header: false,
        },
        QuestRowSpec {
            text: "Gifted Bucko Bee",
            bar_fill_ratio: None,
            is_header: true,
        },
        QuestRowSpec {
            text: "Collect 20,000 / 30,000 Blue Pollen",
            bar_fill_ratio: Some(0.66),
            is_header: false,
        },
        QuestRowSpec {
            text: "Gifted Riley Bee",
            bar_fill_ratio: None,
            is_header: true,
        },
        QuestRowSpec {
            text: "Collect 18,000 / 30,000 Red Pollen",
            bar_fill_ratio: Some(0.60),
            is_header: false,
        },
        QuestRowSpec {
            text: "Spirit Bear",
            bar_fill_ratio: None,
            is_header: true,
        },
        QuestRowSpec {
            text: "Collect 100,000 / 250,000 Pollen from Coconut Field",
            bar_fill_ratio: Some(0.40),
            is_header: false,
        },
        QuestRowSpec {
            text: "Onett",
            bar_fill_ratio: None,
            is_header: true,
        },
        QuestRowSpec {
            text: "Harvest 10 Frosty Blooms",
            bar_fill_ratio: Some(0.20),
            is_header: false,
        },
    ]
}

fn build_base_frame_bgra(width: u32, height: u32) -> Vec<u8> {
    let mut bgra = vec![0u8; (width as usize) * (height as usize) * 4];
    for px in bgra.as_chunks_mut::<4>().0 {
        *px = [32, 28, 24, 255];
    }
    bgra
}

fn paint_bgra_pixel(buf: &mut [u8], width: u32, x: u32, y: u32, r: u8, g: u8, b: u8) {
    let idx = ((y as usize) * (width as usize) + (x as usize)) * 4;
    if let Some(px) = buf.get_mut(idx..idx + 4) {
        px[0] = b;
        px[1] = g;
        px[2] = r;
        px[3] = 255;
    }
}

/// Paints a deterministic pure-BGRA scrollable 10-quest Quest Panel canvas (`panel_w x canvas_h`)
/// with distinct per-quest brown card textures, header accents, and HSV-green progress bars
/// aligned to the scrollbar-excluded stitched strip width.
fn build_ten_quest_canvas_bgra(
    panel_width: u32,
    canvas_height: u32,
    profile: &VisionProfile,
) -> (Vec<u8>, Vec<RecognizedLine>) {
    let mut canvas = vec![0u8; (panel_width as usize) * (canvas_height as usize) * 4];
    for px in canvas.as_chunks_mut::<4>().0 {
        *px = [24, 34, 46, 255];
    }

    let trim_px = ((panel_width as f32) * profile.thresholds.quest_log.scrollbar_margin_frac)
        .round() as u32;
    let content_w = panel_width.saturating_sub(trim_px).max(16);
    let bar_x0 = (content_w / 25).max(8);
    let bar_x1 = content_w.saturating_sub(bar_x0);
    let bar_span = bar_x1.saturating_sub(bar_x0).max(1);

    let rows = ten_quest_rows();
    let row_height = 54u32;
    let mut lines = Vec::with_capacity(rows.len());

    for (idx, row) in rows.iter().enumerate() {
        let y0 = 16 + (idx as u32) * row_height;
        let seed = (idx as u32) * 37 + 11;

        let (bg_r, bg_g, bg_b) = if row.is_header {
            (76u8, 54u8, 36u8)
        } else {
            (56u8, 42u8, 30u8)
        };
        let (txt_r, txt_g, txt_b) = if row.is_header {
            (246u8, 214u8, 118u8)
        } else {
            (238u8, 236u8, 228u8)
        };

        // Paint card body band with slight unique tint variation per row for crisp 1D+2D NCC seams.
        let tint = ((seed % 15) as u8).saturating_sub(7);
        for y in y0..(y0 + row_height.saturating_sub(6)).min(canvas_height) {
            for x in 4..content_w.saturating_sub(4) {
                paint_bgra_pixel(
                    &mut canvas,
                    panel_width,
                    x,
                    y,
                    bg_r.saturating_add(tint),
                    bg_g.saturating_add(tint / 2),
                    bg_b,
                );
            }
        }

        // Paint optional HSV-green progress bar in the Y-band directly beneath the text line.
        if let Some(fill) = row.bar_fill_ratio {
            let filled_px = ((bar_span as f32) * fill.clamp(0.0, 1.0)).round() as u32;
            for y in (y0 + 22)..(y0 + 34).min(canvas_height) {
                for x in bar_x0..bar_x1 {
                    if x < bar_x0 + filled_px {
                        paint_bgra_pixel(&mut canvas, panel_width, x, y, 40, 200, 68);
                    } else {
                        paint_bgra_pixel(&mut canvas, panel_width, x, y, 28, 22, 18);
                    }
                }
            }
        }

        // Paint distinct glyph-like horizontal dashes so each card has a unique 2D signature.
        let dash_period = 4 + (seed % 9);
        let text_end = (bar_x0 + 64 + ((seed * 23) % bar_span.saturating_sub(64).max(1)))
            .min(bar_x1);
        for y in (y0 + 6)..(y0 + 16).min(canvas_height) {
            for x in (bar_x0 + 2)..text_end {
                if ((x + seed * 3 + y * 5) / dash_period).is_multiple_of(2) {
                    paint_bgra_pixel(&mut canvas, panel_width, x, y, txt_r, txt_g, txt_b);
                }
            }
        }

        lines.push(RecognizedLine {
            text: row.text.to_owned(),
            rect: PixelRect {
                x: bar_x0,
                y: y0 + 4,
                width: bar_span,
                height: 16,
            },
            confidence: 0.95,
        });
    }

    (canvas, lines)
}

fn default_anchors() -> HudAnchors {
    HudAnchors {
        quest_panel: Some(PANEL_RECT),
        ..HudAnchors::default()
    }
}

fn assert_ten_quests_complete_lossless(report: &prism_core::QuestScanReport) {
    let log = &report.quest_log;
    assert_eq!(log.quests.len(), 10, "expected all 10 quests preserved");
    assert_eq!(log.v1_quests().count(), 8, "expected all 8 V1Bear quests");
    assert_eq!(
        log.other_bear_quests().count(),
        2,
        "expected Spirit Bear and Onett as Other quests"
    );

    let expected_v1 = [
        V1Bear::BlackBear,
        V1Bear::MotherBear,
        V1Bear::BrownBear,
        V1Bear::PandaBear,
        V1Bear::ScienceBear,
        V1Bear::PolarBear,
        V1Bear::GiftedBuckoBee,
        V1Bear::GiftedRileyBee,
    ];
    for bear in expected_v1 {
        assert!(
            log.quests
                .iter()
                .any(|q| q.bear == QuestBearId::KnownV1(bear)),
            "missing V1Bear::{bear:?} in stitched Quest Log"
        );
    }
    assert!(
        log.quests
            .iter()
            .any(|q| q.bear == QuestBearId::Other("Spirit Bear".to_owned()))
    );
    assert!(
        log.quests
            .iter()
            .any(|q| q.bear == QuestBearId::Other("Onett".to_owned()))
    );

    // 49,999 / 50,000 with 99.5% green bar MUST stay incomplete (PROHIB-03, T-02-17)
    let black_bear = log
        .quests
        .iter()
        .find(|q| q.bear == QuestBearId::KnownV1(V1Bear::BlackBear))
        .expect("Black Bear quest");
    assert_eq!(black_bear.objectives.len(), 1);
    assert_eq!(black_bear.objectives[0].current, Some(49_999));
    assert_eq!(black_bear.objectives[0].target, Some(50_000));
    assert!(
        black_bear.objectives[0]
            .visual_progress_ratio
            .is_some_and(|r| r >= 0.95),
        "expected ~99.5% green progress bar sampled from stitched strip, got {:?}",
        black_bear.objectives[0].visual_progress_ratio
    );
    assert!(!black_bear.objectives[0].is_complete);
    assert!(!black_bear.ready_for_turn_in);

    // 50,000 / 50,000 with 100% green bar MUST be complete & ready_for_turn_in
    let mother_bear = log
        .quests
        .iter()
        .find(|q| q.bear == QuestBearId::KnownV1(V1Bear::MotherBear))
        .expect("Mother Bear quest");
    assert_eq!(mother_bear.objectives.len(), 1);
    assert_eq!(mother_bear.objectives[0].current, Some(50_000));
    assert_eq!(mother_bear.objectives[0].target, Some(50_000));
    assert!(mother_bear.objectives[0].visually_complete);
    assert!(mother_bear.objectives[0].is_complete);
    assert!(mother_bear.ready_for_turn_in);

    // Unrecognized future BSS objective MUST be retained losslessly with unrecognized == true
    let onett = log
        .quests
        .iter()
        .find(|q| q.bear == QuestBearId::Other("Onett".to_owned()))
        .expect("Onett quest");
    assert_eq!(onett.objectives.len(), 1);
    assert!(onett.objectives[0].unrecognized);
    assert!(onett.has_unrecognized_objectives);
    assert!(!onett.ready_for_turn_in);
}

#[test]
fn quest_log_scan_8plus_quests_scrolls_stitches_and_stops_on_plateau() {
    let profile = VisionProfile::embedded_default().expect("embedded default profile");
    let (canvas_bgra, expected_lines) = build_ten_quest_canvas_bgra(PANEL_RECT.width, CANVAS_H, &profile);
    let base_bgra = build_base_frame_bgra(FRAME_W, FRAME_H);

    let clock = Arc::new(VirtualClock::new(0));
    let viewport = VirtualScrollViewport {
        frame_width: FRAME_W,
        frame_height: FRAME_H,
        dpi_scale: FRAME_DPI,
        panel_rect: PANEL_RECT,
        canvas_height: CANVAS_H,
        px_per_notch: PX_PER_NOTCH,
        require_cursor_in_panel: true,
        infinite_scroll_mode: false,
    };

    let (capture, scroll_handle) =
        VirtualScrollCapture::new(Arc::clone(&clock), viewport, base_bgra, canvas_bgra)
            .expect("valid virtual scroll capture");
    let driver = VirtualScrollInputDriver::new(Arc::clone(&clock), scroll_handle.clone());
    let recorder = driver.recorder_handle();
    let mut controller = SafeInputController::new(driver, Arc::clone(&clock));

    let recognizer = StubTextRecognizer::with_lines(expected_lines);
    let stitcher = QuestLogStitcher::with_defaults(recognizer).expect("default stitcher");
    let config = QuestScanConfig {
        max_scroll_steps: 14,
        scroll_notches_per_step: -4,
        reset_to_top_steps: 0,
        settle_delay: Duration::from_millis(120),
        plateau_consecutive_frames: 2,
        ..QuestScanConfig::default()
    };
    let scanner = QuestLogScanner::new(config);
    let signal = RunSignal::new();

    let outcome = scanner
        .scan(
            &mut controller,
            &capture,
            WindowId(77),
            &default_anchors(),
            &stitcher,
            &signal,
        )
        .expect("scan succeeds");

    let QuestScanOutcome::Completed(report) = outcome else {
        panic!("expected Completed scan outcome, got {outcome:?}");
    };

    assert_eq!(scroll_handle.scroll_events_ignored_outside_panel(), 0);
    assert!(scroll_handle.is_at_bottom());
    assert!(report.plateau_reached);
    assert!(!report.hit_max_scroll_steps);
    assert!(report.scroll_steps_executed < config.max_scroll_steps);
    assert!(report.quest_log.seam_stitch_count >= 3);
    assert_eq!(report.quest_log.fallback_split_count, 0);
    assert_eq!(stitcher.recognizer().call_count(), 1);
    assert_eq!(recorder.held_count(), 0);
    assert_ten_quests_complete_lossless(&report);
}

#[test]
fn quest_log_scan_resets_mid_scrolled_panel_to_top_before_scanning() {
    let profile = VisionProfile::embedded_default().expect("embedded default profile");
    let (canvas_bgra, expected_lines) = build_ten_quest_canvas_bgra(PANEL_RECT.width, CANVAS_H, &profile);
    let base_bgra = build_base_frame_bgra(FRAME_W, FRAME_H);

    let clock = Arc::new(VirtualClock::new(0));
    let viewport = VirtualScrollViewport {
        frame_width: FRAME_W,
        frame_height: FRAME_H,
        dpi_scale: FRAME_DPI,
        panel_rect: PANEL_RECT,
        canvas_height: CANVAS_H,
        px_per_notch: PX_PER_NOTCH,
        require_cursor_in_panel: true,
        infinite_scroll_mode: false,
    };

    let (capture, scroll_handle) =
        VirtualScrollCapture::new(Arc::clone(&clock), viewport, base_bgra, canvas_bgra)
            .expect("valid virtual scroll capture");
    scroll_handle.set_scroll_offset_px(480);
    assert_eq!(scroll_handle.scroll_offset_px(), 480);

    let driver = VirtualScrollInputDriver::new(Arc::clone(&clock), scroll_handle.clone());
    let recorder = driver.recorder_handle();
    let mut controller = SafeInputController::new(driver, Arc::clone(&clock));

    let recognizer = StubTextRecognizer::with_lines(expected_lines);
    let stitcher = QuestLogStitcher::with_defaults(recognizer).expect("default stitcher");
    let scanner = QuestLogScanner::new(QuestScanConfig {
        max_scroll_steps: 14,
        scroll_notches_per_step: -4,
        reset_to_top_steps: 6,
        reset_top_notches_per_step: 8,
        settle_delay: Duration::from_millis(100),
        plateau_consecutive_frames: 2,
        ..QuestScanConfig::default()
    });
    let signal = RunSignal::new();

    let outcome = scanner
        .scan(
            &mut controller,
            &capture,
            WindowId(77),
            &default_anchors(),
            &stitcher,
            &signal,
        )
        .expect("scan succeeds");

    let QuestScanOutcome::Completed(report) = outcome else {
        panic!("expected Completed outcome, got {outcome:?}");
    };

    assert!(report.reset_steps_executed >= 1);
    assert!(report.reset_steps_executed <= 6);
    assert!(report.plateau_reached);
    assert!(!report.hit_max_scroll_steps);
    assert_eq!(scroll_handle.scroll_events_ignored_outside_panel(), 0);
    assert_eq!(recorder.held_count(), 0);

    // Verify upward positive scroll notches occurred before downward negative scroll notches
    let scroll_deltas: Vec<i32> = recorder
        .events()
        .into_iter()
        .filter_map(|ev| match ev.action {
            RecordedAction::MouseScroll { delta_notches } => Some(delta_notches),
            _ => None,
        })
        .collect();
    assert!(
        scroll_deltas.first().is_some_and(|&d| d > 0),
        "expected initial upward reset-to-top scroll notches, got {scroll_deltas:?}"
    );
    assert!(scroll_deltas.iter().any(|&d| d < 0));

    assert_ten_quests_complete_lossless(&report);
}

#[test]
fn quest_log_scan_already_at_bottom_single_frame_exits_cleanly_on_plateau() {
    let base_bgra = build_base_frame_bgra(FRAME_W, FRAME_H);
    let mut empty_panel_bgra =
        vec![0u8; (PANEL_RECT.width as usize) * (PANEL_RECT.height as usize) * 4];
    for px in empty_panel_bgra.as_chunks_mut::<4>().0 {
        *px = [24, 34, 46, 255];
    }

    let clock = Arc::new(VirtualClock::new(0));
    let viewport = VirtualScrollViewport {
        frame_width: FRAME_W,
        frame_height: FRAME_H,
        dpi_scale: FRAME_DPI,
        panel_rect: PANEL_RECT,
        canvas_height: PANEL_RECT.height,
        px_per_notch: PX_PER_NOTCH,
        require_cursor_in_panel: true,
        infinite_scroll_mode: false,
    };

    let (capture, scroll_handle) =
        VirtualScrollCapture::new(Arc::clone(&clock), viewport, base_bgra, empty_panel_bgra)
            .expect("valid single-frame virtual scroll capture");
    assert_eq!(scroll_handle.max_scroll_px(), 0);

    let driver = VirtualScrollInputDriver::new(Arc::clone(&clock), scroll_handle.clone());
    let recorder = driver.recorder_handle();
    let mut controller = SafeInputController::new(driver, Arc::clone(&clock));

    let stitcher =
        QuestLogStitcher::with_defaults(StubTextRecognizer::new()).expect("default stitcher");
    let scanner = QuestLogScanner::new(QuestScanConfig {
        max_scroll_steps: 12,
        reset_to_top_steps: 0,
        settle_delay: Duration::from_millis(80),
        plateau_consecutive_frames: 2,
        ..QuestScanConfig::default()
    });
    let signal = RunSignal::new();

    let outcome = scanner
        .scan(
            &mut controller,
            &capture,
            WindowId(77),
            &default_anchors(),
            &stitcher,
            &signal,
        )
        .expect("scan succeeds on empty already-at-bottom panel");

    let QuestScanOutcome::Completed(report) = outcome else {
        panic!("expected Completed outcome, got {outcome:?}");
    };

    assert!(report.plateau_reached);
    assert!(!report.hit_max_scroll_steps);
    assert_eq!(report.scroll_steps_executed, 1);
    assert_eq!(report.frames_captured, 2);
    assert_eq!(scroll_handle.frames_captured(), 2);
    assert_eq!(scroll_handle.scroll_events_applied(), 1);
    assert_eq!(scroll_handle.scroll_events_ignored_outside_panel(), 0);
    assert!(report.quest_log.quests.is_empty());
    assert_eq!(recorder.held_count(), 0);
}

#[test]
fn quest_log_scan_enforces_max_scroll_steps_cap_on_non_plateauing_panel() {
    let base_bgra = build_base_frame_bgra(FRAME_W, FRAME_H);
    let dummy_canvas = vec![30u8; (PANEL_RECT.width as usize) * (PANEL_RECT.height as usize) * 4];

    // Part A: Explicit max_scroll_steps = 6 stops after exactly 6 downward scrolls
    let clock = Arc::new(VirtualClock::new(0));
    let viewport = VirtualScrollViewport {
        frame_width: FRAME_W,
        frame_height: FRAME_H,
        dpi_scale: FRAME_DPI,
        panel_rect: PANEL_RECT,
        canvas_height: PANEL_RECT.height,
        px_per_notch: PX_PER_NOTCH,
        require_cursor_in_panel: true,
        infinite_scroll_mode: true,
    };

    let (capture, scroll_handle) = VirtualScrollCapture::new(
        Arc::clone(&clock),
        viewport,
        base_bgra.clone(),
        dummy_canvas.clone(),
    )
    .expect("valid infinite virtual scroll capture");
    let driver = VirtualScrollInputDriver::new(Arc::clone(&clock), scroll_handle.clone());
    let recorder = driver.recorder_handle();
    let mut controller = SafeInputController::new(driver, Arc::clone(&clock));

    let stitcher =
        QuestLogStitcher::with_defaults(StubTextRecognizer::new()).expect("default stitcher");
    let scanner = QuestLogScanner::new(QuestScanConfig {
        max_scroll_steps: 6,
        scroll_notches_per_step: -4,
        reset_to_top_steps: 0,
        settle_delay: Duration::from_millis(50),
        ..QuestScanConfig::default()
    });
    let signal = RunSignal::new();

    let outcome = scanner
        .scan(
            &mut controller,
            &capture,
            WindowId(77),
            &default_anchors(),
            &stitcher,
            &signal,
        )
        .expect("bounded scan succeeds");

    let QuestScanOutcome::Completed(report) = outcome else {
        panic!("expected Completed outcome at cap, got {outcome:?}");
    };

    let downward_scrolls = recorder
        .events()
        .into_iter()
        .filter(|ev| matches!(ev.action, RecordedAction::MouseScroll { delta_notches } if delta_notches < 0))
        .count();

    assert!(report.hit_max_scroll_steps);
    assert!(!report.plateau_reached);
    assert_eq!(report.scroll_steps_executed, 6);
    assert_eq!(downward_scrolls, 6);
    assert_eq!(recorder.held_count(), 0);

    // Part B: Oversized config max_scroll_steps = 500 is sanitized to <= HARD_MAX_SCROLL_STEPS (64)
    let oversized_scanner = QuestLogScanner::new(QuestScanConfig {
        max_scroll_steps: 500,
        reset_to_top_steps: 0,
        settle_delay: Duration::from_millis(10),
        ..QuestScanConfig::default()
    });
    assert!(oversized_scanner.config().max_scroll_steps <= HARD_MAX_SCROLL_STEPS);
    assert_eq!(
        oversized_scanner.config().max_scroll_steps,
        HARD_MAX_SCROLL_STEPS
    );

    let clock2 = Arc::new(VirtualClock::new(0));
    let (capture2, scroll_handle2) =
        VirtualScrollCapture::new(Arc::clone(&clock2), viewport, base_bgra, dummy_canvas)
            .expect("valid capture2");
    let driver2 = VirtualScrollInputDriver::new(Arc::clone(&clock2), scroll_handle2);
    let recorder2 = driver2.recorder_handle();
    let mut controller2 = SafeInputController::new(driver2, Arc::clone(&clock2));
    let stitcher2 = QuestLogStitcher::with_defaults(StubTextRecognizer::new())
        .expect("default stitcher")
        .with_config(QuestStitchConfig {
            max_frames: 64,
            ..QuestStitchConfig::default()
        });

    let outcome2 = oversized_scanner
        .scan(
            &mut controller2,
            &capture2,
            WindowId(77),
            &default_anchors(),
            &stitcher2,
            &signal,
        )
        .expect("oversized config scan bounded cleanly");

    let QuestScanOutcome::Completed(report2) = outcome2 else {
        panic!("expected Completed outcome, got {outcome2:?}");
    };
    assert!(report2.hit_max_scroll_steps);
    assert!(!report2.plateau_reached);
    assert!(report2.scroll_steps_executed <= HARD_MAX_SCROLL_STEPS);
    assert_eq!(recorder2.held_count(), 0);
}

#[test]
fn quest_log_scan_mid_scroll_interruptions_leave_zero_stuck_keys_and_no_stray_scrolls() {
    let profile = VisionProfile::embedded_default().expect("embedded default profile");
    let (canvas_bgra, expected_lines) = build_ten_quest_canvas_bgra(PANEL_RECT.width, CANVAS_H, &profile);
    let base_bgra = build_base_frame_bgra(FRAME_W, FRAME_H);
    let viewport = VirtualScrollViewport {
        frame_width: FRAME_W,
        frame_height: FRAME_H,
        dpi_scale: FRAME_DPI,
        panel_rect: PANEL_RECT,
        canvas_height: CANVAS_H,
        px_per_notch: PX_PER_NOTCH,
        require_cursor_in_panel: true,
        infinite_scroll_mode: false,
    };

    // Part A: Mid-scroll Stop, Pause, and FocusLost faults at t = 260 ms
    let fault_cases = [
        (FaultKind::Stop, SignalState::Stopped),
        (FaultKind::Pause, SignalState::Paused),
        (FaultKind::FocusLost, SignalState::FocusLost),
    ];

    for (fault_kind, expected_signal) in fault_cases {
        let clock = Arc::new(VirtualClock::new(0));
        let (capture, scroll_handle) = VirtualScrollCapture::new(
            Arc::clone(&clock),
            viewport,
            base_bgra.clone(),
            canvas_bgra.clone(),
        )
        .expect("valid capture");
        let driver = VirtualScrollInputDriver::new(Arc::clone(&clock), scroll_handle);
        let recorder = driver.recorder_handle();
        let mut controller = SafeInputController::new(driver, Arc::clone(&clock));

        controller
            .key_down_tracked(LogicalKey::W)
            .expect("hold W");
        controller
            .key_down_tracked(LogicalKey::Space)
            .expect("hold Space");
        controller
            .mouse_down_tracked(MouseButton::Left)
            .expect("hold Left");

        clock.schedule_fault(260, fault_kind);

        let stitcher = QuestLogStitcher::with_defaults(StubTextRecognizer::with_lines(
            expected_lines.clone(),
        ))
        .expect("default stitcher");
        let scanner = QuestLogScanner::new(QuestScanConfig {
            max_scroll_steps: 14,
            reset_to_top_steps: 0,
            settle_delay: Duration::from_millis(120),
            ..QuestScanConfig::default()
        });
        let signal = RunSignal::new();

        let outcome = scanner
            .scan(
                &mut controller,
                &capture,
                WindowId(77),
                &default_anchors(),
                &stitcher,
                &signal,
            )
            .expect("interrupted scan returns Ok(Interrupted)");

        assert_eq!(outcome, QuestScanOutcome::Interrupted(expected_signal));
        assert_eq!(controller.held_count(), 0);
        assert_eq!(recorder.held_count(), 0);
        assert_eq!(stitcher.recognizer().call_count(), 0);

        let events = recorder.events();
        let space_up_pos = events
            .iter()
            .position(|ev| {
                matches!(
                    &ev.action,
                    RecordedAction::KeyUp { key } if key == "Space"
                )
            })
            .expect("Space must be released");
        let w_up_pos = events
            .iter()
            .position(|ev| {
                matches!(
                    &ev.action,
                    RecordedAction::KeyUp { key } if key == "W"
                )
            })
            .expect("W must be released");
        assert!(
            space_up_pos < w_up_pos,
            "expected strict LIFO release (Space before W) for {fault_kind:?}, events={events:?}"
        );
        assert!(events.iter().any(|ev| {
            matches!(&ev.action, RecordedAction::MouseUp { button } if button == "Left")
        }));
        assert!(
            events
                .iter()
                .all(|ev| !(matches!(ev.action, RecordedAction::MouseScroll { .. }) && ev.virtual_ms >= 260)),
            "zero MouseScroll events may be emitted at or after fault timestamp 260ms"
        );
    }

    // Part B: Pre-interrupted scans emit zero captures, zero scrolls, zero OCR calls
    for pre_state in [
        SignalState::Stopped,
        SignalState::Paused,
        SignalState::FocusLost,
    ] {
        let clock = Arc::new(VirtualClock::new(0));
        let (capture, scroll_handle) = VirtualScrollCapture::new(
            Arc::clone(&clock),
            viewport,
            base_bgra.clone(),
            canvas_bgra.clone(),
        )
        .expect("valid capture");
        let driver = VirtualScrollInputDriver::new(Arc::clone(&clock), scroll_handle.clone());
        let recorder = driver.recorder_handle();
        let mut controller = SafeInputController::new(driver, Arc::clone(&clock));
        controller.key_down_tracked(LogicalKey::W).expect("hold W");

        let signal = RunSignal::new();
        match pre_state {
            SignalState::Stopped => signal.request_stop(),
            SignalState::Paused => signal.request_pause(),
            SignalState::FocusLost => signal.notify_focus_lost(),
            SignalState::Running => unreachable!(),
        }

        let stitcher = QuestLogStitcher::with_defaults(StubTextRecognizer::with_lines(
            expected_lines.clone(),
        ))
        .expect("default stitcher");
        let scanner = QuestLogScanner::default();

        let outcome = scanner
            .scan(
                &mut controller,
                &capture,
                WindowId(77),
                &default_anchors(),
                &stitcher,
                &signal,
            )
            .expect("pre-interrupted scan");

        assert_eq!(outcome, QuestScanOutcome::Interrupted(pre_state));
        assert_eq!(scroll_handle.frames_captured(), 0);
        assert_eq!(scroll_handle.scroll_events_applied(), 0);
        assert_eq!(stitcher.recognizer().call_count(), 0);
        assert_eq!(recorder.held_count(), 0);
    }

    // Part C: Mid-scroll SimulatedPanic unwind releases every held key/button via Drop LIFO
    let clock = Arc::new(VirtualClock::new(0));
    let (capture, scroll_handle) =
        VirtualScrollCapture::new(Arc::clone(&clock), viewport, base_bgra, canvas_bgra)
            .expect("valid capture");
    let driver = VirtualScrollInputDriver::new(Arc::clone(&clock), scroll_handle);
    let recorder = driver.recorder_handle();
    clock.schedule_fault(260, FaultKind::SimulatedPanic);

    let stitcher = QuestLogStitcher::with_defaults(StubTextRecognizer::with_lines(expected_lines))
        .expect("default stitcher");
    let scanner = QuestLogScanner::new(QuestScanConfig {
        max_scroll_steps: 14,
        reset_to_top_steps: 0,
        settle_delay: Duration::from_millis(120),
        ..QuestScanConfig::default()
    });
    let signal = RunSignal::new();

    let panic_res = catch_unwind(AssertUnwindSafe(|| {
        let mut controller = SafeInputController::new(driver, Arc::clone(&clock));
        controller.key_down_tracked(LogicalKey::W).expect("hold W");
        controller
            .key_down_tracked(LogicalKey::Space)
            .expect("hold Space");
        controller
            .mouse_down_tracked(MouseButton::Left)
            .expect("hold Left");
        let _ = scanner.scan(
            &mut controller,
            &capture,
            WindowId(77),
            &default_anchors(),
            &stitcher,
            &signal,
        );
    }));

    assert!(panic_res.is_err(), "expected mid-scroll SimulatedPanic unwind");
    assert_eq!(recorder.held_count(), 0);
    assert_eq!(stitcher.recognizer().call_count(), 0);

    let events = recorder.events();
    let space_up = events
        .iter()
        .position(|ev| matches!(&ev.action, RecordedAction::KeyUp { key } if key == "Space"))
        .expect("Space released on Drop");
    let w_up = events
        .iter()
        .position(|ev| matches!(&ev.action, RecordedAction::KeyUp { key } if key == "W"))
        .expect("W released on Drop");
    assert!(space_up < w_up, "strict LIFO key release on panic Drop");
    assert!(events.iter().any(|ev| {
        matches!(&ev.action, RecordedAction::MouseUp { button } if button == "Left")
    }));
    assert!(
        events
            .iter()
            .all(|ev| !(matches!(ev.action, RecordedAction::MouseScroll { .. }) && ev.virtual_ms >= 260))
    );
}
