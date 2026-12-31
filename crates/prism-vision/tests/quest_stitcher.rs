//! Integration tests for pure, input-free `QuestLogStitcher` and lossless `ParsedQuestLog`
//! (`VISN-03`, `D-13`, `D-14`, `D-15`, `D-16`, `PROHIB-03`, `PROHIB-04`, `T-02-16`, `T-02-17`).

use std::sync::atomic::{AtomicUsize, Ordering};

use image::{Rgb, RgbImage};
use prism_ports::FrameBuffer;
use prism_vision::{
    HudAnchors, PixelRect, QuestBearId, QuestLogStitcher, QuestStitchConfig, RecognizedLine,
    StubTextRecognizer, TextRecognizer, V1Bear, VisionError, VisionProfile,
    measure_visual_progress_bar,
};

struct RowSpec {
    text: &'static str,
    bar_fill_ratio: Option<f32>,
    is_header: bool,
}

/// Deterministic recognizer returning pre-scripted `RecognizedLine`s per segment invocation.
struct ScriptedSegmentRecognizer {
    segments: Vec<Vec<RecognizedLine>>,
    call_idx: AtomicUsize,
}

impl ScriptedSegmentRecognizer {
    fn new(segments: Vec<Vec<RecognizedLine>>) -> Self {
        Self {
            segments,
            call_idx: AtomicUsize::new(0),
        }
    }
}

impl TextRecognizer for ScriptedSegmentRecognizer {
    fn recognize_lines(&self, _image: &RgbImage) -> Result<Vec<RecognizedLine>, VisionError> {
        let idx = self.call_idx.fetch_add(1, Ordering::SeqCst);
        Ok(self.segments.get(idx).cloned().unwrap_or_default())
    }
}

fn render_quest_canvas(width: u32, rows: &[RowSpec], row_height: u32) -> (RgbImage, Vec<RecognizedLine>) {
    let height = (rows.len() as u32) * row_height + 16;
    let mut img = RgbImage::from_pixel(width, height, Rgb([46, 34, 24]));
    let mut lines = Vec::with_capacity(rows.len());

    let bar_x0 = (width / 25).max(8);
    let bar_x1 = width.saturating_sub(bar_x0);
    let bar_span = bar_x1.saturating_sub(bar_x0).max(1);

    for (idx, row) in rows.iter().enumerate() {
        let y0 = 8 + (idx as u32) * row_height;
        // Render unique per-row header/text visual texture so 1D/2D vertical NCC finds exact seams.
        let seed = (idx as u32) * 31 + 7;
        let text_color = if row.is_header {
            Rgb([245, 215, 120])
        } else {
            Rgb([238, 236, 230])
        };
        let bg_band = if row.is_header {
            Rgb([72, 52, 34])
        } else {
            Rgb([54, 41, 30])
        };

        for y in y0..(y0 + row_height.saturating_sub(4)).min(height) {
            for x in 4..width.saturating_sub(4) {
                img.put_pixel(x, y, bg_band);
            }
        }

        // Paint optional green progress bar directly behind/beneath the objective text line.
        if let Some(fill) = row.bar_fill_ratio {
            let clamped = fill.clamp(0.0, 1.0);
            let filled_px = ((bar_span as f32) * clamped).round() as u32;
            let bar_y0 = y0 + 14;
            let bar_y1 = (y0 + 24).min(height);
            for y in bar_y0..bar_y1 {
                for x in bar_x0..bar_x1 {
                    if x < bar_x0 + filled_px {
                        img.put_pixel(x, y, Rgb([42, 198, 68]));
                    } else {
                        img.put_pixel(x, y, Rgb([28, 22, 18]));
                    }
                }
            }
        }

        // Draw unique glyph-like horizontal dashes in the text band so every row has distinct texture.
        let dash_period = 4 + (seed % 9);
        let text_end = (bar_x0 + 60 + ((seed * 19) % bar_span.saturating_sub(60).max(1))).min(bar_x1);
        for y in (y0 + 4)..(y0 + 12).min(height) {
            for x in (bar_x0 + 2)..text_end {
                if ((x + seed * 3 + y * 5) / dash_period).is_multiple_of(2) {
                    img.put_pixel(x, y, text_color);
                }
            }
        }

        lines.push(RecognizedLine {
            text: row.text.to_owned(),
            rect: PixelRect {
                x: bar_x0,
                y: y0 + 2,
                width: bar_span,
                height: 14,
            },
            confidence: 0.94,
        });
    }

    (img, lines)
}

fn slice_rgb(canvas: &RgbImage, y_offset: u32, height: u32) -> RgbImage {
    let w = canvas.width();
    let h = height.min(canvas.height().saturating_sub(y_offset));
    let mut out = RgbImage::new(w, h);
    for y in 0..h {
        for x in 0..w {
            out.put_pixel(x, y, *canvas.get_pixel(x, y_offset + y));
        }
    }
    out
}

fn embed_crop_in_frame(
    crop: &RgbImage,
    panel: PixelRect,
    scrollbar_thumb_y_rel: u32,
) -> FrameBuffer {
    let frame_w = 1920u32;
    let frame_h = 1080u32;
    let mut bgra = vec![24u8; (frame_w as usize) * (frame_h as usize) * 4];
    for chunk in bgra.as_chunks_mut::<4>().0 {
        chunk[0] = 28;
        chunk[1] = 24;
        chunk[2] = 22;
        chunk[3] = 255;
    }

    // Paint panel background
    for y in panel.y..panel.bottom().min(frame_h) {
        for x in panel.x..panel.right().min(frame_w) {
            let idx = ((y as usize) * (frame_w as usize) + (x as usize)) * 4;
            bgra[idx] = 24;
            bgra[idx + 1] = 34;
            bgra[idx + 2] = 46;
            bgra[idx + 3] = 255;
        }
    }

    // Copy content crop into left (scrollbar-excluded) portion of panel
    let copy_w = crop.width().min(panel.width);
    let copy_h = crop.height().min(panel.height);
    for dy in 0..copy_h {
        for dx in 0..copy_w {
            let rgb = crop.get_pixel(dx, dy).0;
            let fx = panel.x + dx;
            let fy = panel.y + dy;
            if fx < frame_w && fy < frame_h {
                let idx = ((fy as usize) * (frame_w as usize) + (fx as usize)) * 4;
                bgra[idx] = rgb[2];
                bgra[idx + 1] = rgb[1];
                bgra[idx + 2] = rgb[0];
                bgra[idx + 3] = 255;
            }
        }
    }

    // Paint moving bright scrollbar thumb strictly inside rightmost 8% of panel
    let sb_x0 = panel.right().saturating_sub(18);
    let sb_y0 = panel.y + scrollbar_thumb_y_rel.min(panel.height.saturating_sub(50));
    for y in sb_y0..(sb_y0 + 50).min(panel.bottom()) {
        for x in sb_x0..panel.right() {
            let idx = ((y as usize) * (frame_w as usize) + (x as usize)) * 4;
            bgra[idx] = 235;
            bgra[idx + 1] = 235;
            bgra[idx + 2] = 235;
            bgra[idx + 3] = 255;
        }
    }

    FrameBuffer {
        width: frame_w,
        height: frame_h,
        dpi_scale: 1.0,
        captured_at_ms: 12_345,
        bgra_pixels: bgra,
    }
}

#[test]
fn visual_progress_bar_pairing_and_partial_count_non_completion_guard() {
    let profile = VisionProfile::embedded_default().expect("embedded default profile");
    let ql = &profile.thresholds.quest_log;

    let rows = vec![
        RowSpec {
            text: "Black Bear",
            bar_fill_ratio: None,
            is_header: true,
        },
        RowSpec {
            text: "Collect 25,000 / 50,000 Pollen from Dandelion Field",
            bar_fill_ratio: Some(0.50),
            is_header: false,
        },
        RowSpec {
            text: "Collect 49,999 / 50,000 Pollen from Sunflower Field",
            bar_fill_ratio: Some(0.995),
            is_header: false,
        },
        RowSpec {
            text: "Complete!",
            bar_fill_ratio: None,
            is_header: false,
        },
        RowSpec {
            text: "Mother Bear",
            bar_fill_ratio: None,
            is_header: true,
        },
        RowSpec {
            text: "Collect 50,000 / 50,000 Pollen from Sunflower Field",
            bar_fill_ratio: Some(1.00),
            is_header: false,
        },
        RowSpec {
            text: "Feed Treats to Bees",
            bar_fill_ratio: Some(1.00),
            is_header: false,
        },
        RowSpec {
            text: "Complete!",
            bar_fill_ratio: None,
            is_header: false,
        },
        RowSpec {
            text: "Brown Bear",
            bar_fill_ratio: None,
            is_header: true,
        },
        RowSpec {
            text: "Collect 49,999 / 50,000 Pollen from Clover Field Complete!",
            bar_fill_ratio: Some(0.98),
            is_header: false,
        },
    ];

    let (canvas, lines) = render_quest_canvas(280, &rows, 30);

    // Direct visual green-bar accuracy assertions (within +/- 0.05) and no-bar rejection
    assert_eq!(measure_visual_progress_bar(&canvas, lines[0].rect, ql), (None, false));

    let (r50, c50) = measure_visual_progress_bar(&canvas, lines[1].rect, ql);
    assert!((r50.expect("50% bar ratio") - 0.50).abs() <= 0.05);
    assert!(!c50);

    let (r98, c98) = measure_visual_progress_bar(&canvas, lines[9].rect, ql);
    assert!((r98.expect("98% bar ratio") - 0.98).abs() <= 0.05);
    assert!(c98);

    let (r100, c100) = measure_visual_progress_bar(&canvas, lines[5].rect, ql);
    assert!((r100.expect("100% bar ratio") - 1.00).abs() <= 0.05);
    assert!(c100);

    // End-to-end QuestLogStitcher pairing assertions
    let stitcher = QuestLogStitcher::with_defaults(StubTextRecognizer::with_lines(lines))
        .expect("default stitcher");
    let log = stitcher
        .stitch_and_parse_crops(&[canvas])
        .expect("stitch and parse single strip");

    assert_eq!(log.quests.len(), 3);

    // Black Bear: 49,999 / 50,000 with 99.5% green bar + trailing "Complete!" MUST NOT complete (PROHIB-03, T-02-17)
    let black = &log.quests[0];
    assert_eq!(black.bear, QuestBearId::KnownV1(V1Bear::BlackBear));
    assert!(!black.ready_for_turn_in);
    let partial_obj = &black.objectives[1];
    assert_eq!(partial_obj.current, Some(49_999));
    assert_eq!(partial_obj.target, Some(50_000));
    assert!(partial_obj.visually_complete);
    assert!(
        !partial_obj.is_complete,
        "49,999 / 50,000 MUST NEVER be marked is_complete == true"
    );

    // Mother Bear: 50,000 / 50,000 + non-numeric objective with full green bar & "Complete!" -> ready_for_turn_in
    let mother = &log.quests[1];
    assert_eq!(mother.bear, QuestBearId::KnownV1(V1Bear::MotherBear));
    assert_eq!(mother.objectives.len(), 2);
    assert!(mother.objectives[0].is_complete);
    assert!(mother.objectives[0].visually_complete);
    assert_eq!(mother.objectives[1].current, None);
    assert_eq!(mother.objectives[1].target, None);
    assert!(mother.objectives[1].has_completion_marker);
    assert!(mother.objectives[1].visually_complete);
    assert!(mother.objectives[1].is_complete);
    assert!(mother.ready_for_turn_in);

    // Brown Bear: inline "Complete!" + 98% green bar on 49,999 / 50,000 MUST STILL NOT complete
    let brown = &log.quests[2];
    assert_eq!(brown.bear, QuestBearId::KnownV1(V1Bear::BrownBear));
    assert_eq!(brown.objectives[0].current, Some(49_999));
    assert_eq!(brown.objectives[0].target, Some(50_000));
    assert!(!brown.objectives[0].is_complete);
    assert!(!brown.ready_for_turn_in);
}

#[test]
fn stitches_4_overlapping_frames_preserving_10_plus_quests_known_v1_other_and_unrecognized() {
    let rows = vec![
        RowSpec { text: "Black Bear", bar_fill_ratio: None, is_header: true },
        RowSpec { text: "Collect 50,000 / 50,000 Pollen from Sunflower Field", bar_fill_ratio: Some(1.0), is_header: false },
        RowSpec { text: "Mother Bear", bar_fill_ratio: None, is_header: true },
        RowSpec { text: "Feed 5 / 10 Treats to Bees", bar_fill_ratio: Some(0.5), is_header: false },
        RowSpec { text: "Brown Bear", bar_fill_ratio: None, is_header: true },
        RowSpec { text: "Collect 12,000 / 20,000 Red Pollen from Mushroom Field", bar_fill_ratio: Some(0.6), is_header: false },
        RowSpec { text: "Panda Bear", bar_fill_ratio: None, is_header: true },
        RowSpec { text: "Defeat 3 / 5 Rhino Beetles", bar_fill_ratio: Some(0.6), is_header: false },
        RowSpec { text: "Science Bear", bar_fill_ratio: None, is_header: true },
        RowSpec { text: "Use 1 Royal Jelly", bar_fill_ratio: Some(0.0), is_header: false },
        RowSpec { text: "Polar Bear", bar_fill_ratio: None, is_header: true },
        RowSpec { text: "Defeat 1 / 2 Mantises", bar_fill_ratio: Some(0.5), is_header: false },
        RowSpec { text: "Gifted Bucko Bee", bar_fill_ratio: None, is_header: true },
        RowSpec { text: "Collect 25,000 / 25,000 Blue Pollen from Pine Tree Forest", bar_fill_ratio: Some(1.0), is_header: false },
        RowSpec { text: "Gifted Riley Bee", bar_fill_ratio: None, is_header: true },
        RowSpec { text: "Collect 10 / 25 Red Boost Tokens", bar_fill_ratio: Some(0.4), is_header: false },
        RowSpec { text: "Spirit Bear", bar_fill_ratio: None, is_header: true },
        RowSpec { text: "Collect 100,000 / 500,000 White Pollen from Dandelion Field", bar_fill_ratio: Some(0.2), is_header: false },
        RowSpec { text: "Onett", bar_fill_ratio: None, is_header: true },
        RowSpec { text: "Collect 5 / 10 Ability Tokens", bar_fill_ratio: Some(0.5), is_header: false },
        RowSpec { text: "Winter Bear:", bar_fill_ratio: None, is_header: true },
        RowSpec { text: "Harvest 10 / 10 Frosty Blooms", bar_fill_ratio: Some(1.0), is_header: false },
    ];

    // Total canvas height = 22 * 34 + 16 = 764px, width = 273px (matching 300px panel - 9% scrollbar).
    let (canvas, all_lines) = render_quest_canvas(273, &rows, 34);
    assert_eq!(canvas.height(), 764);

    let panel = PixelRect {
        x: 20,
        y: 100,
        width: 300,
        height: 280,
    };
    let anchors = HudAnchors {
        quest_panel: Some(panel),
        ..HudAnchors::default()
    };

    // 4 overlapping scroll viewports (y = 0, 160, 320, 480; 120px overlap) + 1 bottom plateau frame
    // with moving scrollbar thumb on the far right edge (D-13, D-14).
    let frames = vec![
        embed_crop_in_frame(&slice_rgb(&canvas, 0, 280), panel, 8),
        embed_crop_in_frame(&slice_rgb(&canvas, 160, 280), panel, 70),
        embed_crop_in_frame(&slice_rgb(&canvas, 320, 280), panel, 140),
        embed_crop_in_frame(&slice_rgb(&canvas, 480, 280), panel, 210),
        embed_crop_in_frame(&slice_rgb(&canvas, 480, 280), panel, 224),
    ];

    let stitcher = QuestLogStitcher::with_defaults(ScriptedSegmentRecognizer::new(vec![all_lines]))
        .expect("default stitcher");
    let log = stitcher
        .stitch_and_parse_frames(&frames, &anchors)
        .expect("stitch and parse 5 frames");

    assert_eq!(log.seam_stitch_count, 3);
    assert_eq!(log.fallback_split_count, 0);
    assert!(log.plateau_detected);
    assert!(!log.frames_truncated);
    assert_eq!(log.quests.len(), 11);
    assert_eq!(log.v1_quests().count(), 8);
    assert_eq!(log.other_bear_quests().count(), 3);
    assert_eq!(log.total_objectives(), 11);
    assert!(log.has_any_unrecognized());

    // Verify all 8 V1Bears are classified as KnownV1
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
    for (idx, bear) in expected_v1.into_iter().enumerate() {
        assert_eq!(log.quests[idx].bear, QuestBearId::KnownV1(bear));
    }

    // Science Bear quarantine objective preserved with has_quarantine_keyword == true
    let science = &log.quests[4];
    assert!(science.objectives[0].has_quarantine_keyword);

    // Non-v1 bears preserved losslessly as Other(String) (D-15, PROHIB-03)
    assert_eq!(log.quests[8].bear, QuestBearId::Other("Spirit Bear".to_owned()));
    assert_eq!(log.quests[9].bear, QuestBearId::Other("Onett".to_owned()));
    assert_eq!(log.quests[10].bear, QuestBearId::Other("Winter Bear".to_owned()));

    // Unrecognized future-update objective preserved with unrecognized == true & ready_for_turn_in == false (PROHIB-03, T-02-17)
    let winter = &log.quests[10];
    assert!(winter.objectives[0].unrecognized);
    assert!(winter.has_unrecognized_objectives);
    assert!(
        !winter.ready_for_turn_in,
        "quest with unrecognized objective must NEVER be marked ready_for_turn_in"
    );

    // OOM frame truncation guard (T-02-16)
    let capped_stitcher = QuestLogStitcher::with_defaults(StubTextRecognizer::new())
        .expect("default stitcher")
        .with_config(QuestStitchConfig {
            max_frames: 2,
            ..QuestStitchConfig::default()
        });
    let trunc_log = capped_stitcher
        .stitch_and_parse_frames(&frames, &anchors)
        .expect("capped stitch");
    assert!(trunc_log.frames_truncated);
    assert_eq!(trunc_log.frames_processed, 2);
}

#[test]
fn hybrid_fallback_split_deduplicates_noisy_bear_headers_and_objectives() {
    // Two non-overlapping/unrelated crops force a fallback segment split (D-14).
    let rows_a = vec![
        RowSpec { text: "Black Bear", bar_fill_ratio: None, is_header: true },
        RowSpec { text: "Collect 49,999 / 50,000 Pollen from Sunflower Field", bar_fill_ratio: Some(0.99), is_header: false },
    ];
    let rows_b = vec![
        RowSpec { text: "B1ack Bear", bar_fill_ratio: None, is_header: true },
        RowSpec { text: "Collect 49,999 / 50,000 Po11en from Sunf1ower Fie1d", bar_fill_ratio: Some(0.99), is_header: false },
        RowSpec { text: "Collect 10,000 / 25,000 Pollen from Clover Field", bar_fill_ratio: Some(0.40), is_header: false },
    ];

    let (crop_a, lines_a) = render_quest_canvas(260, &rows_a, 34);
    let (mut crop_b, lines_b) = render_quest_canvas(260, &rows_b, 34);
    // Alter crop_b palette drastically so pixel NCC fails and triggers fallback segment split
    for px in crop_b.pixels_mut() {
        px.0 = [255 - px.0[0], px.0[1] / 2, 255 - px.0[2]];
    }

    let recognizer = ScriptedSegmentRecognizer::new(vec![lines_a, lines_b]);
    let stitcher = QuestLogStitcher::with_defaults(recognizer).expect("default stitcher");
    let log = stitcher
        .stitch_and_parse_crops(&[crop_a, crop_b])
        .expect("fallback split stitch and parse");

    assert!(log.fallback_split_count >= 1);
    assert_eq!(log.quests.len(), 1, "noisy B1ack Bear header should merge with Black Bear");
    assert_eq!(log.quests[0].bear, QuestBearId::KnownV1(V1Bear::BlackBear));
    assert!(log.deduplicated_objective_count >= 1);
    assert_eq!(log.quests[0].objectives.len(), 2);
    assert!(!log.quests[0].objectives[0].is_complete);
    assert_eq!(
        log.quests[0].objectives[1].matched_field.as_deref(),
        Some("Clover Field")
    );
}

#[test]
fn handles_empty_degenerate_orphan_and_multibyte_utf8_inputs_purely() {
    let stitcher = QuestLogStitcher::with_defaults(StubTextRecognizer::new())
        .expect("default stitcher");
    let anchors = HudAnchors::default();

    // 0 frames -> clean empty ParsedQuestLog (VISN-03 empty edge)
    let empty_log = stitcher
        .stitch_and_parse_frames(&[], &anchors)
        .expect("0 frames must succeed cleanly");
    assert!(empty_log.quests.is_empty());
    assert!(empty_log.orphan_lines.is_empty());
    assert_eq!(empty_log.frames_processed, 0);

    // Uniform blank Quest Panel frame -> clean empty ParsedQuestLog
    let blank_frame = FrameBuffer {
        width: 1280,
        height: 720,
        dpi_scale: 1.0,
        captured_at_ms: 10,
        bgra_pixels: vec![40u8; 1280 * 720 * 4],
    };
    let blank_log = stitcher
        .stitch_and_parse_frames(std::slice::from_ref(&blank_frame), &anchors)
        .expect("uniform blank frame must succeed");
    assert!(blank_log.quests.is_empty());
    assert_eq!(blank_log.frames_processed, 1);

    // Invalid 0x0 frame returns VisionError cleanly
    let invalid = FrameBuffer {
        width: 0,
        height: 0,
        dpi_scale: 1.0,
        captured_at_ms: 0,
        bgra_pixels: Vec::new(),
    };
    assert!(stitcher.stitch_and_parse_frames(&[invalid], &anchors).is_err());

    // Multi-byte UTF-8 headers, objectives, orphan lines, and missing numeric counts (VISN-03 encoding edge)
    let utf8_lines = vec![
        RecognizedLine {
            text: "Collect Pollen from Rose Field".to_owned(),
            rect: PixelRect { x: 8, y: 6, width: 220, height: 14 },
            confidence: 0.90,
        },
        RecognizedLine {
            text: "  Étoile — Bear ✨  ".to_owned(),
            rect: PixelRect { x: 8, y: 36, width: 220, height: 14 },
            confidence: 0.92,
        },
        RecognizedLine {
            text: "Collect 1,250 / 5,000 🌸 Pollen from Clovér Field".to_owned(),
            rect: PixelRect { x: 8, y: 66, width: 220, height: 14 },
            confidence: 0.91,
        },
        RecognizedLine {
            text: "Defeat 3 Ladybugs — 1 / 3".to_owned(),
            rect: PixelRect { x: 8, y: 96, width: 220, height: 14 },
            confidence: 0.93,
        },
    ];
    let utf8_stitcher = QuestLogStitcher::with_defaults(StubTextRecognizer::with_lines(utf8_lines))
        .expect("utf8 stitcher");
    let utf8_crop = RgbImage::from_pixel(260, 140, Rgb([48, 36, 26]));
    let utf8_log = utf8_stitcher
        .stitch_and_parse_crops(&[utf8_crop])
        .expect("multibyte UTF-8 parse must never panic");

    // Headerless line preserved losslessly in orphan_lines with missing numeric counts
    assert_eq!(utf8_log.orphan_lines.len(), 1);
    assert_eq!(utf8_log.orphan_lines[0].current, None);
    assert_eq!(utf8_log.orphan_lines[0].target, None);
    assert_eq!(
        utf8_log.orphan_lines[0].matched_field.as_deref(),
        Some("Rose Field")
    );

    // Multi-byte UTF-8 non-v1 bear preserved losslessly
    assert_eq!(utf8_log.quests.len(), 1);
    assert_eq!(
        utf8_log.quests[0].bear,
        QuestBearId::Other("Étoile — Bear ✨".to_owned())
    );
    assert_eq!(utf8_log.quests[0].objectives.len(), 2);
    assert_eq!(utf8_log.quests[0].objectives[0].current, Some(1_250));
    assert_eq!(utf8_log.quests[0].objectives[0].target, Some(5_000));
    assert_eq!(utf8_log.quests[0].objectives[1].current, Some(1));
    assert_eq!(utf8_log.quests[0].objectives[1].target, Some(3));
    assert_eq!(
        utf8_log.quests[0].objectives[1].matched_mob.as_deref(),
        Some("Ladybug")
    );

    // Verify QuestLogStitcher::is_bottom_plateau on full FrameBuffer pairs with moving scrollbar thumb (D-13, PROHIB-04)
    let panel = PixelRect { x: 20, y: 100, width: 300, height: 240 };
    let panel_anchors = HudAnchors { quest_panel: Some(panel), ..HudAnchors::default() };
    let (canvas, _) = render_quest_canvas(
        273,
        &[
            RowSpec { text: "Black Bear", bar_fill_ratio: None, is_header: true },
            RowSpec { text: "Collect 1 / 2 Pollen", bar_fill_ratio: Some(0.5), is_header: false },
            RowSpec { text: "Mother Bear", bar_fill_ratio: None, is_header: true },
            RowSpec { text: "Feed Treats", bar_fill_ratio: Some(0.3), is_header: false },
            RowSpec { text: "Brown Bear", bar_fill_ratio: None, is_header: true },
            RowSpec { text: "Collect 3 / 4 Pollen", bar_fill_ratio: Some(0.75), is_header: false },
            RowSpec { text: "Panda Bear", bar_fill_ratio: None, is_header: true },
            RowSpec { text: "Defeat 1 / 3 Ants", bar_fill_ratio: Some(0.33), is_header: false },
            RowSpec { text: "Polar Bear", bar_fill_ratio: None, is_header: true },
            RowSpec { text: "Defeat 1 / 2 Mantises", bar_fill_ratio: Some(0.5), is_header: false },
        ],
        34,
    );
    let f_top = embed_crop_in_frame(&slice_rgb(&canvas, 0, 240), panel, 10);
    let f_bot_1 = embed_crop_in_frame(&slice_rgb(&canvas, 100, 240), panel, 160);
    let f_bot_2 = embed_crop_in_frame(&slice_rgb(&canvas, 100, 240), panel, 185);

    assert!(
        !stitcher
            .is_bottom_plateau(&f_top, &f_bot_1, &panel_anchors)
            .expect("scrolled frames plateau check")
    );
    assert!(
        stitcher
            .is_bottom_plateau(&f_bot_1, &f_bot_2, &panel_anchors)
            .expect("identical content with moved scrollbar must be plateau")
    );
}
