//! Pure, input-free Quest Log scroll-stitching, bottom-plateau detection, visual progress-bar
//! correlation, and lossless `ParsedQuestLog` parsing (`D-13`, `D-14`, `D-15`, `D-16`).
//!
//! Strictly isolated inside `prism-vision` with zero `InputDriver`, `ScreenCapture`, Win32,
//! or sleep dependencies (`PROHIB-04`).

use image::RgbImage;
use prism_ports::FrameBuffer;
use serde::{Deserialize, Serialize};

use crate::profile::VisionProfile;
use crate::{HudAnchors, VisionError};

/// Default hard cap on frames processed in a single Quest Log scroll scan (`T-02-16`).
pub const DEFAULT_MAX_QUEST_SCAN_FRAMES: usize = 32;

/// Hard upper ceiling on any stitched RGB strip height in pixels to prevent OOM DoS (`T-02-16`).
pub const MAX_STITCHED_STRIP_HEIGHT_PX: u32 = 6144;

/// Default minimum vertical overlap in pixel rows required for 1D NCC seam alignment (`D-14`).
pub const DEFAULT_MIN_OVERLAP_ROWS: u32 = 16;

/// Sanitized configuration controlling Quest Panel cropping, plateau detection, and NCC stitching.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct QuestStitchConfig {
    pub max_frames: usize,
    pub max_stitched_height_px: u32,
    pub scrollbar_margin_frac: f32,
    pub ncc_seam_min_score: f32,
    pub plateau_max_mad: f32,
    pub plateau_consecutive_frames: usize,
}

impl Default for QuestStitchConfig {
    fn default() -> Self {
        Self {
            max_frames: DEFAULT_MAX_QUEST_SCAN_FRAMES,
            max_stitched_height_px: MAX_STITCHED_STRIP_HEIGHT_PX,
            scrollbar_margin_frac: 0.09,
            ncc_seam_min_score: 0.85,
            plateau_max_mad: 2.5,
            plateau_consecutive_frames: 2,
        }
    }
}

impl QuestStitchConfig {
    /// Builds a sanitized [`QuestStitchConfig`] from `profile.thresholds.quest_log`.
    pub fn from_profile(profile: &VisionProfile) -> Self {
        let ql = &profile.thresholds.quest_log;
        Self {
            max_frames: DEFAULT_MAX_QUEST_SCAN_FRAMES,
            max_stitched_height_px: ql.max_stitched_strip_height_px,
            scrollbar_margin_frac: ql.scrollbar_margin_frac,
            ncc_seam_min_score: ql.ncc_seam_min_score,
            plateau_max_mad: ql.plateau_max_mad,
            plateau_consecutive_frames: ql.plateau_consecutive_frames as usize,
        }
        .sanitized()
    }

    /// Clamps every field into safe, finite, OOM-resistant bounds (`T-02-16`).
    pub fn sanitized(self) -> Self {
        Self {
            max_frames: self.max_frames.clamp(1, 64),
            max_stitched_height_px: self
                .max_stitched_height_px
                .clamp(1, MAX_STITCHED_STRIP_HEIGHT_PX),
            scrollbar_margin_frac: if self.scrollbar_margin_frac.is_finite() {
                self.scrollbar_margin_frac.clamp(0.0, 0.40)
            } else {
                0.09
            },
            ncc_seam_min_score: if self.ncc_seam_min_score.is_finite() {
                self.ncc_seam_min_score.clamp(0.10, 1.0)
            } else {
                0.85
            },
            plateau_max_mad: if self.plateau_max_mad.is_finite() {
                self.plateau_max_mad.clamp(0.0, 64.0)
            } else {
                2.5
            },
            plateau_consecutive_frames: self.plateau_consecutive_frames.max(2),
        }
    }
}

/// Best vertical overlap alignment found between two consecutive scroll viewport crops (`D-14`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SeamMatch {
    pub shift_rows: u32,
    pub overlap_rows: u32,
    pub ncc_score: f32,
}

/// A single continuous RGB strip segment stitched from one or more overlapping scroll frames.
#[derive(Debug, Clone, PartialEq)]
pub struct StitchedStripSegment {
    pub image: RgbImage,
    pub source_frame_indices: Vec<usize>,
    pub seam_scores: Vec<f32>,
    pub height_capped: bool,
}

/// Aggregated output of multi-frame Quest Panel strip stitching (`D-14`, `T-02-16`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StitchResult {
    pub segments: Vec<StitchedStripSegment>,
    pub frames_processed: usize,
    pub frames_truncated: bool,
    pub plateau_detected: bool,
    pub seam_stitch_count: usize,
    pub fallback_split_count: usize,
}

/// Validates `frame`, resolves `RoiId::QuestPanel` via `ViewportMapper`, and trims the rightmost
/// `scrollbar_margin_frac` strip so moving scrollbar thumbs never corrupt stitching (`D-13`).
pub fn crop_quest_panel_excluding_scrollbar(
    _frame: &FrameBuffer,
    _profile: &VisionProfile,
    _anchors: &HudAnchors,
) -> Result<RgbImage, VisionError> {
    Ok(RgbImage::new(0, 0))
}

/// Computes mean absolute RGB difference between two Quest Panel crops (`D-13`).
pub fn panel_crop_mad(_prev: &RgbImage, _curr: &RgbImage) -> f32 {
    255.0
}

/// Returns `true` when two consecutive Quest Panel crops are within `max_mad` (`D-13`).
pub fn is_panel_crop_plateau(_prev: &RgbImage, _curr: &RgbImage, _max_mad: f32) -> bool {
    false
}

/// Computes a 1D per-row luminance + horizontal gradient signature for fast vertical NCC (`D-14`).
pub fn compute_row_signature(_img: &RgbImage) -> Vec<f32> {
    Vec::new()
}

/// Finds the best vertical scroll seam alignment between `prev` and `curr` using 1D row-signature
/// NCC verified by strided 2D grayscale NCC (`D-14`).
pub fn find_vertical_seam_ncc(
    _prev: &RgbImage,
    _curr: &RgbImage,
    _min_overlap_rows: u32,
) -> Option<SeamMatch> {
    None
}

/// Stitches consecutive scrollbar-excluded Quest Panel crops into continuous RGB strip segments,
/// stopping on bottom-of-list plateaus and enforcing hard OOM bounds (`D-14`, `T-02-16`).
pub fn stitch_panel_crops(_crops: &[RgbImage], _config: &QuestStitchConfig) -> StitchResult {
    StitchResult::default()
}

#[cfg(test)]
mod tests {
    use image::Rgb;
    use prism_ports::FrameBuffer;

    use super::*;
    use crate::PixelRect;

    fn make_bgra_frame(width: u32, height: u32, dpi_scale: f32, bg_rgb: [u8; 3]) -> FrameBuffer {
        let mut pixels = Vec::with_capacity((width as usize) * (height as usize) * 4);
        for _ in 0..((width as usize) * (height as usize)) {
            pixels.extend_from_slice(&[bg_rgb[2], bg_rgb[1], bg_rgb[0], 255]);
        }
        FrameBuffer {
            width,
            height,
            dpi_scale,
            captured_at_ms: 1_000,
            bgra_pixels: pixels,
        }
    }

    fn paint_bgra_rect(frame: &mut FrameBuffer, rect: PixelRect, rgb: [u8; 3]) {
        let clamped = rect.clamp_to(frame.width, frame.height);
        for y in clamped.y..clamped.bottom() {
            for x in clamped.x..clamped.right() {
                let idx = ((y as usize) * (frame.width as usize) + (x as usize)) * 4;
                frame.bgra_pixels[idx] = rgb[2];
                frame.bgra_pixels[idx + 1] = rgb[1];
                frame.bgra_pixels[idx + 2] = rgb[0];
                frame.bgra_pixels[idx + 3] = 255;
            }
        }
    }

    fn build_synthetic_quest_canvas(width: u32, height: u32) -> RgbImage {
        let mut img = RgbImage::from_pixel(width, height, Rgb([48, 35, 24]));
        // Draw unique textured quest cards with non-repeating horizontal patterns and bars every 45px
        for card_idx in 0..(height / 45) {
            let y0 = card_idx * 45 + 4;
            let header_r = ((card_idx * 37 + 90) % 150 + 80) as u8;
            let header_g = ((card_idx * 53 + 60) % 140 + 70) as u8;
            let header_b = ((card_idx * 71 + 40) % 130 + 60) as u8;
            // Distinct header stripe with unique glyph-like horizontal dashes
            for y in y0..(y0 + 10).min(height) {
                for x in 12..width.saturating_sub(14) {
                    let dash = ((x + card_idx * 17) / (5 + (card_idx % 7))) % 2 == 0;
                    if dash && x < 70 + ((card_idx * 29) % 130) {
                        img.put_pixel(x, y, Rgb([header_r, header_g, header_b]));
                    } else {
                        img.put_pixel(x, y, Rgb([62, 46, 32]));
                    }
                }
            }
            // Distinct objective bar with unique length per card
            let bar_w = 40 + ((card_idx * 43) % (width.saturating_sub(60).max(1)));
            for y in (y0 + 18)..(y0 + 28).min(height) {
                for x in 14..width.saturating_sub(14) {
                    if x < 14 + bar_w {
                        img.put_pixel(x, y, Rgb([46, 188, 72]));
                    } else {
                        img.put_pixel(x, y, Rgb([32, 24, 18]));
                    }
                }
            }
            // Distinct secondary line pattern
            for y in (y0 + 32)..(y0 + 38).min(height) {
                for x in 16..width.saturating_sub(16) {
                    let dot = ((x * 3 + y * 5 + card_idx * 11) % 13) < 4;
                    if dot {
                        img.put_pixel(x, y, Rgb([215, 205, 190]));
                    }
                }
            }
        }
        img
    }

    fn slice_crop(canvas: &RgbImage, y_offset: u32, height: u32) -> RgbImage {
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

    #[test]
    fn crop_quest_panel_validates_frame_excludes_scrollbar_and_handles_1x1() {
        let profile = VisionProfile::embedded_default().unwrap();

        // Invalid 0x0 frame rejected cleanly
        let zero = FrameBuffer {
            width: 0,
            height: 0,
            dpi_scale: 1.0,
            captured_at_ms: 0,
            bgra_pixels: Vec::new(),
        };
        assert!(crop_quest_panel_excluding_scrollbar(&zero, &profile, &HudAnchors::default()).is_err());

        // Valid 1080p frame with explicit QuestPanel anchor and bright magenta scrollbar thumb on far right
        let mut frame = make_bgra_frame(1920, 1080, 1.0, [20, 20, 20]);
        let panel = PixelRect {
            x: 20,
            y: 100,
            width: 300,
            height: 400,
        };
        paint_bgra_rect(&mut frame, panel, [50, 38, 28]);
        // Paint bright magenta scrollbar thumb inside the rightmost 8% of panel (width 24px -> 300*0.09 = 27px trimmed)
        let scrollbar = PixelRect {
            x: panel.right() - 20,
            y: panel.y + 40,
            width: 20,
            height: 90,
        };
        paint_bgra_rect(&mut frame, scrollbar, [255, 0, 255]);

        let anchors = HudAnchors {
            quest_panel: Some(panel),
            ..HudAnchors::default()
        };
        let cropped = crop_quest_panel_excluding_scrollbar(&frame, &profile, &anchors).unwrap();
        // 300 - round(300 * 0.09) = 273
        assert_eq!(cropped.width(), 273);
        assert_eq!(cropped.height(), 400);
        // Zero magenta scrollbar pixels leaked into crop
        for px in cropped.pixels() {
            assert_ne!(px.0, [255, 0, 255], "scrollbar pixel leaked into cropped panel");
        }

        // Minimal valid 1x1 frame never panics or underflows width
        let tiny = make_bgra_frame(1, 1, 1.0, [42, 42, 42]);
        let tiny_crop =
            crop_quest_panel_excluding_scrollbar(&tiny, &profile, &HudAnchors::default()).unwrap();
        assert_eq!(tiny_crop.dimensions(), (1, 1));
    }

    #[test]
    fn panel_crop_mad_and_plateau_ignore_scrollbar_motion_and_reject_mismatches() {
        let profile = VisionProfile::embedded_default().unwrap();
        let canvas = build_synthetic_quest_canvas(260, 400);
        let crop_a = slice_crop(&canvas, 0, 240);
        let crop_b = slice_crop(&canvas, 0, 240);
        let crop_scrolled = slice_crop(&canvas, 60, 240);

        assert_eq!(panel_crop_mad(&crop_a, &crop_b), 0.0);
        assert!(is_panel_crop_plateau(&crop_a, &crop_b, 2.5));

        // Subtle +/-1 luminance jitter stays within plateau_max_mad (2.5)
        let mut crop_jitter = crop_a.clone();
        for px in crop_jitter.pixels_mut() {
            px.0[0] = px.0[0].saturating_add(1);
            px.0[1] = px.0[1].saturating_sub(1);
        }
        assert!(panel_crop_mad(&crop_a, &crop_jitter) <= 2.5);
        assert!(is_panel_crop_plateau(&crop_a, &crop_jitter, 2.5));

        // Scrolled content exceeds plateau_max_mad
        assert!(panel_crop_mad(&crop_a, &crop_scrolled) > 2.5);
        assert!(!is_panel_crop_plateau(&crop_a, &crop_scrolled, 2.5));

        // Empty or dimension-mismatched crops return 255.0 (never false-plateau)
        assert_eq!(panel_crop_mad(&RgbImage::new(0, 0), &crop_a), 255.0);
        assert_eq!(panel_crop_mad(&crop_a, &RgbImage::new(100, 100)), 255.0);
        assert!(!is_panel_crop_plateau(&crop_a, &RgbImage::new(100, 100), 2.5));

        // Two full frames with identical quest content but different far-right scrollbar thumb
        // positions must still report plateau after scrollbar exclusion (D-13).
        let panel = PixelRect {
            x: 20,
            y: 100,
            width: 300,
            height: 360,
        };
        let anchors = HudAnchors {
            quest_panel: Some(panel),
            ..HudAnchors::default()
        };
        let mut frame1 = make_bgra_frame(1920, 1080, 1.0, [20, 20, 20]);
        let mut frame2 = make_bgra_frame(1920, 1080, 1.0, [20, 20, 20]);
        paint_bgra_rect(&mut frame1, panel, [52, 40, 30]);
        paint_bgra_rect(&mut frame2, panel, [52, 40, 30]);
        paint_bgra_rect(
            &mut frame1,
            PixelRect {
                x: panel.right() - 18,
                y: panel.y + 10,
                width: 18,
                height: 80,
            },
            [240, 240, 240],
        );
        paint_bgra_rect(
            &mut frame2,
            PixelRect {
                x: panel.right() - 18,
                y: panel.bottom() - 90,
                width: 18,
                height: 80,
            },
            [240, 240, 240],
        );

        let c1 = crop_quest_panel_excluding_scrollbar(&frame1, &profile, &anchors).unwrap();
        let c2 = crop_quest_panel_excluding_scrollbar(&frame2, &profile, &anchors).unwrap();
        assert!(is_panel_crop_plateau(&c1, &c2, profile.thresholds.quest_log.plateau_max_mad));
    }

    #[test]
    fn vertical_ncc_recovers_exact_shift_stitches_continuous_strip_and_rejects_flat_blanks() {
        let canvas = build_synthetic_quest_canvas(260, 900);
        let crops = vec![
            slice_crop(&canvas, 0, 300),
            slice_crop(&canvas, 180, 300),
            slice_crop(&canvas, 360, 300),
            slice_crop(&canvas, 540, 300),
        ];

        // Exact shift and overlap recovery on pair (0, 1)
        let seam = find_vertical_seam_ncc(&crops[0], &crops[1], DEFAULT_MIN_OVERLAP_ROWS)
            .expect("expected exact vertical seam match");
        assert_eq!(seam.shift_rows, 180);
        assert_eq!(seam.overlap_rows, 120);
        assert!(
            seam.ncc_score >= 0.95,
            "expected high NCC >= 0.95, got {}",
            seam.ncc_score
        );

        // Multi-frame stitch builds a single seamless 260x840 strip
        let config = QuestStitchConfig::default();
        let stitched = stitch_panel_crops(&crops, &config);
        assert_eq!(stitched.segments.len(), 1);
        assert_eq!(stitched.seam_stitch_count, 3);
        assert_eq!(stitched.fallback_split_count, 0);
        assert!(!stitched.plateau_detected);
        assert!(!stitched.frames_truncated);
        assert_eq!(stitched.segments[0].image.dimensions(), (260, 840));
        assert!(!stitched.segments[0].height_capped);

        // Verify pixel-exact alignment across the full stitched strip
        let expected_strip = slice_crop(&canvas, 0, 840);
        assert_eq!(stitched.segments[0].image, expected_strip);

        // Uniform flat blank crops return None cleanly without NaN or div-by-zero panic
        let flat_a = RgbImage::from_pixel(260, 300, Rgb([48, 35, 24]));
        let flat_b = RgbImage::from_pixel(260, 300, Rgb([48, 35, 24]));
        assert_eq!(
            find_vertical_seam_ncc(&flat_a, &flat_b, DEFAULT_MIN_OVERLAP_ROWS),
            None
        );
    }

    #[test]
    fn stitch_panel_crops_handles_empty_single_fallback_split_plateau_and_oom_caps() {
        let config = QuestStitchConfig::default();

        // 0 crops -> empty StitchResult
        let empty = stitch_panel_crops(&[], &config);
        assert!(empty.segments.is_empty());
        assert_eq!(empty.frames_processed, 0);

        // 1 crop -> 1 segment without panicking
        let canvas = build_synthetic_quest_canvas(260, 1200);
        let single = stitch_panel_crops(&[slice_crop(&canvas, 0, 240)], &config);
        assert_eq!(single.segments.len(), 1);
        assert_eq!(single.frames_processed, 1);
        assert_eq!(single.segments[0].image.dimensions(), (260, 240));

        // Two unrelated non-overlapping crops split cleanly into 2 fallback segments
        let non_overlap = vec![
            slice_crop(&canvas, 0, 240),
            slice_crop(&canvas, 700, 240),
        ];
        let split = stitch_panel_crops(&non_overlap, &config);
        assert_eq!(split.segments.len(), 2);
        assert_eq!(split.fallback_split_count, 1);

        // Trailing identical frames trigger plateau_detected without duplicating rows
        let with_plateau = vec![
            slice_crop(&canvas, 0, 300),
            slice_crop(&canvas, 180, 300),
            slice_crop(&canvas, 180, 300),
        ];
        let plateau_res = stitch_panel_crops(&with_plateau, &config);
        assert!(plateau_res.plateau_detected);
        assert_eq!(plateau_res.segments.len(), 1);
        assert_eq!(plateau_res.segments[0].image.height(), 480);

        // > max_frames truncates cleanly with frames_truncated == true (T-02-16)
        let small_cap_cfg = QuestStitchConfig {
            max_frames: 4,
            ..QuestStitchConfig::default()
        };
        let many: Vec<RgbImage> = (0..7)
            .map(|i| slice_crop(&canvas, i * 120, 240))
            .collect();
        let trunc = stitch_panel_crops(&many, &small_cap_cfg);
        assert!(trunc.frames_truncated);
        assert_eq!(trunc.frames_processed, 4);

        // Cumulative height exceeding max_stitched_height_px caps strictly with height_capped == true (T-02-16)
        let height_cap_cfg = QuestStitchConfig {
            max_stitched_height_px: 400,
            ..QuestStitchConfig::default()
        };
        let tall_crops = vec![
            slice_crop(&canvas, 0, 300),
            slice_crop(&canvas, 180, 300),
            slice_crop(&canvas, 360, 300),
        ];
        let capped = stitch_panel_crops(&tall_crops, &height_cap_cfg);
        assert_eq!(capped.segments.len(), 1);
        assert!(capped.segments[0].height_capped);
        assert!(capped.segments[0].image.height() <= 400);
    }
}
