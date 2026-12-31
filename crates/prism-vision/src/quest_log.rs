//! Pure, input-free Quest Log scroll-stitching, bottom-plateau detection, visual progress-bar
//! correlation, and lossless `ParsedQuestLog` parsing (`D-13`, `D-14`, `D-15`, `D-16`).
//!
//! Strictly isolated inside `prism-vision` with zero `InputDriver`, `ScreenCapture`, Win32,
//! or sleep dependencies (`PROHIB-04`).

use image::RgbImage;
use prism_ports::FrameBuffer;
use serde::{Deserialize, Serialize};

use crate::color::{bgr_to_hsv, bgr_to_luma, crop_roi_to_rgb, hue_in_range};
use crate::ocr::{QuestBearId, QuestDictionary, TextRecognizer};
use crate::profile::{HueRange, QuestLogThresholds, RoiId, VisionProfile};
use crate::viewport::ViewportMapper;
use crate::{HudAnchors, PixelRect, VisionError};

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
    frame: &FrameBuffer,
    profile: &VisionProfile,
    anchors: &HudAnchors,
) -> Result<RgbImage, VisionError> {
    crate::validate_frame_buffer(frame)?;

    let roi = ViewportMapper::new(profile)
        .resolve_roi(frame, anchors, RoiId::QuestPanel)
        .clamp_to(frame.width, frame.height);

    let raw_margin = profile.thresholds.quest_log.scrollbar_margin_frac;
    let margin_frac = if raw_margin.is_finite() {
        raw_margin.clamp(0.0, 0.40)
    } else {
        0.09
    };

    let trim_px = ((roi.width as f32) * margin_frac).round() as u32;
    let trimmed_width = if roi.width > 0 {
        roi.width.saturating_sub(trim_px).max(1)
    } else {
        0
    };

    let trimmed = PixelRect {
        x: roi.x,
        y: roi.y,
        width: trimmed_width,
        height: roi.height,
    }
    .clamp_to(frame.width, frame.height);

    Ok(crop_roi_to_rgb(frame, trimmed))
}

/// Computes mean absolute RGB difference between two Quest Panel crops (`D-13`).
pub fn panel_crop_mad(prev: &RgbImage, curr: &RgbImage) -> f32 {
    if prev.width() == 0 || prev.height() == 0 || curr.width() == 0 || curr.height() == 0 {
        return 255.0;
    }

    let max_w = prev.width().max(curr.width());
    let min_w = prev.width().min(curr.width());
    let max_h = prev.height().max(curr.height());
    let min_h = prev.height().min(curr.height());

    // Reject dimension mismatches > 25% so resolution changes never false-plateau.
    if (max_w - min_w).saturating_mul(4) > max_w || (max_h - min_h).saturating_mul(4) > max_h {
        return 255.0;
    }

    let area = u64::from(min_w).saturating_mul(u64::from(min_h));
    let stride = if area > 200_000 { 2usize } else { 1usize };

    let mut diff_sum = 0u64;
    let mut sample_count = 0u64;
    for y in (0..min_h).step_by(stride) {
        for x in (0..min_w).step_by(stride) {
            let p1 = prev.get_pixel(x, y).0;
            let p2 = curr.get_pixel(x, y).0;
            let dr = u64::from(p1[0].abs_diff(p2[0]));
            let dg = u64::from(p1[1].abs_diff(p2[1]));
            let db = u64::from(p1[2].abs_diff(p2[2]));
            diff_sum = diff_sum.saturating_add(dr + dg + db);
            sample_count = sample_count.saturating_add(1);
        }
    }

    if sample_count == 0 {
        255.0
    } else {
        (diff_sum as f64 / (sample_count as f64 * 3.0)) as f32
    }
}

/// Returns `true` when two consecutive Quest Panel crops are within `max_mad` (`D-13`).
pub fn is_panel_crop_plateau(prev: &RgbImage, curr: &RgbImage, max_mad: f32) -> bool {
    max_mad.is_finite() && max_mad >= 0.0 && panel_crop_mad(prev, curr) <= max_mad
}

/// Computes a 1D per-row luminance + horizontal gradient signature for fast vertical NCC (`D-14`).
pub fn compute_row_signature(img: &RgbImage) -> Vec<f32> {
    let w = img.width();
    let h = img.height();
    if w == 0 || h == 0 {
        return Vec::new();
    }

    let mut sig = Vec::with_capacity(h as usize);
    for y in 0..h {
        let mut luma_sum = 0u64;
        let mut dx_sum = 0u64;
        let mut prev_luma = 0u8;
        for x in 0..w {
            let rgb = img.get_pixel(x, y).0;
            let luma = bgr_to_luma(rgb[2], rgb[1], rgb[0]);
            luma_sum = luma_sum.saturating_add(u64::from(luma));
            if x > 0 {
                dx_sum = dx_sum.saturating_add(u64::from(luma.abs_diff(prev_luma)));
            }
            prev_luma = luma;
        }
        let mean_luma = luma_sum as f32 / w as f32;
        let mean_abs_dx = if w > 1 {
            dx_sum as f32 / (w - 1) as f32
        } else {
            0.0
        };
        sig.push(0.65 * mean_luma + 0.35 * mean_abs_dx);
    }

    sig
}

fn zero_mean_ncc_1d(a: &[f32], b: &[f32]) -> Option<f32> {
    let n = a.len().min(b.len());
    if n < 2 {
        return None;
    }

    let inv_n = 1.0 / (n as f64);
    let mean_a = a[..n].iter().map(|&v| f64::from(v)).sum::<f64>() * inv_n;
    let mean_b = b[..n].iter().map(|&v| f64::from(v)).sum::<f64>() * inv_n;

    let mut cov = 0.0f64;
    let mut var_a = 0.0f64;
    let mut var_b = 0.0f64;
    for i in 0..n {
        let da = f64::from(a[i]) - mean_a;
        let db = f64::from(b[i]) - mean_b;
        cov += da * db;
        var_a += da * da;
        var_b += db * db;
    }

    let mean_var_a = var_a * inv_n;
    let mean_var_b = var_b * inv_n;
    if mean_var_a < 1e-4 || mean_var_b < 1e-4 {
        return None;
    }

    let denom = (var_a * var_b).sqrt();
    if !denom.is_finite() || denom <= f64::EPSILON {
        return None;
    }

    let score = (cov / denom) as f32;
    if score.is_finite() {
        Some(score.clamp(-1.0, 1.0))
    } else {
        None
    }
}

fn strided_2d_luma_ncc(
    prev: &RgbImage,
    curr: &RgbImage,
    shift_rows: u32,
    overlap_rows: u32,
    common_w: u32,
) -> Option<f32> {
    if overlap_rows == 0 || common_w == 0 {
        return None;
    }

    let col_stride = (common_w / 48).max(1) as usize;
    let row_stride = (overlap_rows / 48).max(1) as usize;

    let mut count = 0usize;
    let mut sum_a = 0.0f64;
    let mut sum_b = 0.0f64;
    let mut sum_aa = 0.0f64;
    let mut sum_bb = 0.0f64;
    let mut sum_ab = 0.0f64;

    for dy in (0..overlap_rows).step_by(row_stride) {
        let py = shift_rows.saturating_add(dy);
        if py >= prev.height() || dy >= curr.height() {
            break;
        }
        for x in (0..common_w).step_by(col_stride) {
            let pa = prev.get_pixel(x, py).0;
            let pb = curr.get_pixel(x, dy).0;
            let la = f64::from(bgr_to_luma(pa[2], pa[1], pa[0]));
            let lb = f64::from(bgr_to_luma(pb[2], pb[1], pb[0]));
            sum_a += la;
            sum_b += lb;
            sum_aa += la * la;
            sum_bb += lb * lb;
            sum_ab += la * lb;
            count += 1;
        }
    }

    if count < 4 {
        return None;
    }

    let nf = count as f64;
    let var_a = sum_aa - (sum_a * sum_a) / nf;
    let var_b = sum_bb - (sum_b * sum_b) / nf;
    if var_a / nf < 1e-4 || var_b / nf < 1e-4 {
        return None;
    }

    let denom = (var_a * var_b).sqrt();
    if !denom.is_finite() || denom <= f64::EPSILON {
        return None;
    }

    let cov = sum_ab - (sum_a * sum_b) / nf;
    let score = (cov / denom) as f32;
    if score.is_finite() {
        Some(score.clamp(-1.0, 1.0))
    } else {
        None
    }
}

/// Finds the best vertical scroll seam alignment between `prev` and `curr` using 1D row-signature
/// NCC verified by strided 2D grayscale NCC (`D-14`).
pub fn find_vertical_seam_ncc(
    prev: &RgbImage,
    curr: &RgbImage,
    min_overlap_rows: u32,
) -> Option<SeamMatch> {
    if prev.width() == 0 || prev.height() == 0 || curr.width() == 0 || curr.height() == 0 {
        return None;
    }
    if prev.width().abs_diff(curr.width()) > 2 {
        return None;
    }

    let common_w = prev.width().min(curr.width());
    let min_ov = min_overlap_rows.max(4).min(prev.height()).min(curr.height());
    if prev.height() <= min_ov {
        return None;
    }

    let sig_prev = compute_row_signature(prev);
    let sig_curr = compute_row_signature(curr);

    // Keep top-4 1D NCC candidates above 0.45 for fast 2D verification.
    let mut top_candidates: [(u32, u32, f32); 4] = [(0, 0, f32::NEG_INFINITY); 4];
    let mut candidate_count = 0usize;

    let max_shift = prev.height().saturating_sub(min_ov);
    for shift_rows in 1..=max_shift {
        let overlap_rows = prev.height().saturating_sub(shift_rows).min(curr.height());
        if overlap_rows < min_ov {
            continue;
        }
        let s = shift_rows as usize;
        let ov = overlap_rows as usize;
        let (Some(prev_slice), Some(curr_slice)) =
            (sig_prev.get(s..s.saturating_add(ov)), sig_curr.get(0..ov))
        else {
            continue;
        };

        let Some(ncc_1d) = zero_mean_ncc_1d(prev_slice, curr_slice) else {
            continue;
        };
        if ncc_1d < 0.45 {
            continue;
        }

        if candidate_count < 4 {
            top_candidates[candidate_count] = (shift_rows, overlap_rows, ncc_1d);
            candidate_count += 1;
        } else {
            let mut min_idx = 0usize;
            for i in 1..4 {
                if top_candidates[i].2 < top_candidates[min_idx].2 {
                    min_idx = i;
                }
            }
            if ncc_1d > top_candidates[min_idx].2 {
                top_candidates[min_idx] = (shift_rows, overlap_rows, ncc_1d);
            }
        }
    }

    let mut best: Option<SeamMatch> = None;
    for &(shift_rows, overlap_rows, ncc_1d) in &top_candidates[..candidate_count] {
        let Some(ncc_2d) = strided_2d_luma_ncc(prev, curr, shift_rows, overlap_rows, common_w)
        else {
            continue;
        };
        let score = ncc_1d.min(ncc_2d).clamp(-1.0, 1.0);
        if best.is_none_or(|b| score > b.ncc_score) {
            best = Some(SeamMatch {
                shift_rows,
                overlap_rows,
                ncc_score: score,
            });
        }
    }

    best
}

fn clamp_image_height(img: &RgbImage, max_height: u32) -> (RgbImage, bool) {
    if img.height() <= max_height {
        return (img.clone(), false);
    }

    let w = img.width();
    let h = max_height;
    let Some(byte_len) = (w as usize)
        .checked_mul(h as usize)
        .and_then(|px| px.checked_mul(3))
    else {
        return (RgbImage::new(0, 0), true);
    };

    let raw = img.as_raw();
    let Some(slice) = raw.get(..byte_len) else {
        return (RgbImage::new(0, 0), true);
    };

    match RgbImage::from_raw(w, h, slice.to_vec()) {
        Some(clamped) => (clamped, true),
        None => (RgbImage::new(0, 0), true),
    }
}

fn append_crop_rows(base: &mut RgbImage, src: &RgbImage, start_row: u32, row_count: u32) -> bool {
    if row_count == 0 || base.width() != src.width() {
        return false;
    }

    let w = base.width();
    let Some(new_height) = base.height().checked_add(row_count) else {
        return false;
    };
    let Some(row_bytes) = (w as usize).checked_mul(3) else {
        return false;
    };
    let Some(src_offset) = (start_row as usize).checked_mul(row_bytes) else {
        return false;
    };
    let Some(add_bytes) = (row_count as usize).checked_mul(row_bytes) else {
        return false;
    };
    let Some(src_end) = src_offset.checked_add(add_bytes) else {
        return false;
    };
    let Some(src_slice) = src.as_raw().get(src_offset..src_end) else {
        return false;
    };

    let base_raw = base.as_raw();
    let Some(total_bytes) = base_raw.len().checked_add(add_bytes) else {
        return false;
    };

    let mut combined = Vec::with_capacity(total_bytes);
    combined.extend_from_slice(base_raw);
    combined.extend_from_slice(src_slice);

    if let Some(extended) = RgbImage::from_raw(w, new_height, combined) {
        *base = extended;
        true
    } else {
        false
    }
}

/// Stitches consecutive scrollbar-excluded Quest Panel crops into continuous RGB strip segments,
/// stopping on bottom-of-list plateaus and enforcing hard OOM bounds (`D-14`, `T-02-16`).
pub fn stitch_panel_crops(crops: &[RgbImage], config: &QuestStitchConfig) -> StitchResult {
    let cfg = config.sanitized();
    if crops.is_empty() {
        return StitchResult::default();
    }

    let limit = crops.len().min(cfg.max_frames);
    let frames_truncated = crops.len() > cfg.max_frames;

    let (first_img, first_capped) = clamp_image_height(&crops[0], cfg.max_stitched_height_px);
    let mut segments = vec![StitchedStripSegment {
        image: first_img,
        source_frame_indices: vec![0],
        seam_scores: Vec::new(),
        height_capped: first_capped,
    }];

    let mut prev_crop = &crops[0];
    let mut identical_run_len = 1usize;
    let mut frames_processed = 1usize;
    let mut plateau_detected = false;
    let mut seam_stitch_count = 0usize;
    let mut fallback_split_count = 0usize;

    for (idx, curr) in crops.iter().enumerate().take(limit).skip(1) {
        frames_processed += 1;

        if is_panel_crop_plateau(prev_crop, curr, cfg.plateau_max_mad) {
            identical_run_len += 1;
            prev_crop = curr;
            if identical_run_len >= cfg.plateau_consecutive_frames {
                plateau_detected = true;
                break;
            }
            continue;
        }
        identical_run_len = 1;

        let seam_opt = find_vertical_seam_ncc(prev_crop, curr, DEFAULT_MIN_OVERLAP_ROWS);
        let can_stitch = seam_opt
            .zip(segments.last())
            .filter(|(seam, active)| {
                seam.ncc_score >= cfg.ncc_seam_min_score
                    && seam.shift_rows > 0
                    && seam.overlap_rows < curr.height()
                    && curr.width() == active.image.width()
            })
            .map(|(seam, _)| seam);

        if let (Some(seam), Some(active_seg)) = (can_stitch, segments.last_mut()) {
            let new_rows = curr.height().saturating_sub(seam.overlap_rows);
            let remaining = cfg
                .max_stitched_height_px
                .saturating_sub(active_seg.image.height());
            let rows_to_append = new_rows.min(remaining);
            if rows_to_append > 0 {
                let appended = append_crop_rows(
                    &mut active_seg.image,
                    curr,
                    seam.overlap_rows,
                    rows_to_append,
                );
                if !appended {
                    active_seg.height_capped = true;
                }
            }
            if rows_to_append < new_rows {
                active_seg.height_capped = true;
            }
            active_seg.source_frame_indices.push(idx);
            active_seg.seam_scores.push(seam.ncc_score);
            seam_stitch_count += 1;
        } else {
            let (seg_img, capped) = clamp_image_height(curr, cfg.max_stitched_height_px);
            segments.push(StitchedStripSegment {
                image: seg_img,
                source_frame_indices: vec![idx],
                seam_scores: Vec::new(),
                height_capped: capped,
            });
            fallback_split_count += 1;
        }

        prev_crop = curr;
    }

    StitchResult {
        segments,
        frames_processed,
        frames_truncated,
        plateau_detected,
        seam_stitch_count,
        fallback_split_count,
    }
}

/// Losslessly parsed objective row combining OCR text, numeric progress, domain matches, and
/// visual green-bar / `Complete!` cues (`D-15`, `D-16`, `PROHIB-03`, `T-02-17`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ParsedObjective {
    pub raw_ocr_text: String,
    pub normalized_description: String,
    pub current: Option<u64>,
    pub target: Option<u64>,
    pub visual_progress_ratio: Option<f32>,
    pub visually_complete: bool,
    pub is_complete: bool,
    pub matched_field: Option<String>,
    pub matched_mob: Option<String>,
    pub matched_token: Option<String>,
    pub matched_pollen_color: Option<String>,
    pub has_completion_marker: bool,
    pub has_quarantine_keyword: bool,
    pub unrecognized: bool,
    pub confidence: f32,
}

/// Losslessly parsed active quest card grouped under a `KnownV1(V1Bear)` or `Other(String)` NPC.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ParsedQuest {
    pub bear: QuestBearId,
    pub raw_header_text: String,
    pub quest_title: Option<String>,
    pub objectives: Vec<ParsedObjective>,
    pub ready_for_turn_in: bool,
    pub has_unrecognized_objectives: bool,
    pub confidence: f32,
}

/// Complete lossless output of a multi-frame Quest Log scroll-stitching and OCR scan (`D-15`).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ParsedQuestLog {
    pub quests: Vec<ParsedQuest>,
    pub orphan_lines: Vec<ParsedObjective>,
    pub frames_processed: usize,
    pub frames_truncated: bool,
    pub plateau_detected: bool,
    pub seam_stitch_count: usize,
    pub fallback_split_count: usize,
    pub deduplicated_objective_count: usize,
}

impl ParsedQuestLog {
    /// Total count of parsed objectives across all recognized quests.
    pub fn total_objectives(&self) -> usize {
        self.quests.iter().map(|q| q.objectives.len()).sum()
    }

    /// Returns `true` if any quest or orphan line contains an unrecognized objective.
    pub fn has_any_unrecognized(&self) -> bool {
        self.quests.iter().any(|q| q.has_unrecognized_objectives)
            || self.orphan_lines.iter().any(|o| o.unrecognized)
    }

    /// Iterates over quests belonging to one of the 8 core v1 bears (`QuestBearId::KnownV1`).
    pub fn v1_quests(&self) -> impl Iterator<Item = &ParsedQuest> {
        self.quests
            .iter()
            .filter(|q| matches!(q.bear, QuestBearId::KnownV1(_)))
    }

    /// Iterates over quests belonging to non-v1 or unknown event NPCs (`QuestBearId::Other`).
    pub fn other_bear_quests(&self) -> impl Iterator<Item = &ParsedQuest> {
        self.quests
            .iter()
            .filter(|q| matches!(q.bear, QuestBearId::Other(_)))
    }
}

/// Measures green progress-bar fill ratio (`0.0..=1.0`) and visual completion directly behind and
/// beneath a recognized objective line Y-band on the color stitched strip (`D-16`).
pub fn measure_visual_progress_bar(
    strip: &RgbImage,
    line_rect: PixelRect,
    thresholds: &QuestLogThresholds,
) -> (Option<f32>, bool) {
    if strip.width() < 8 || strip.height() < 4 || line_rect.is_empty() {
        return (None, false);
    }

    let y_start = line_rect.y.min(strip.height().saturating_sub(1));
    let extra_below = line_rect.height.clamp(6, 20);
    let y_end = line_rect
        .bottom()
        .saturating_add(extra_below)
        .min(strip.height());
    if y_end <= y_start {
        return (None, false);
    }

    let margin_x = strip.width() / 25;
    let x_start = margin_x.min(strip.width().saturating_sub(1));
    let x_end = strip
        .width()
        .saturating_sub(margin_x)
        .max(x_start.saturating_add(1))
        .min(strip.width());
    let bar_width = x_end.saturating_sub(x_start);
    if bar_width == 0 {
        return (None, false);
    }

    let green_hue = HueRange {
        min_deg: thresholds.green_bar_hue_min_deg,
        max_deg: thresholds.green_bar_hue_max_deg,
    };
    let min_row_green = (bar_width / 25).max(3);

    let mut qualifying_rows = 0u32;
    let mut min_leftmost_green = u32::MAX;
    let mut max_rightmost_green = 0u32;

    for y in y_start..y_end {
        let mut green_count = 0u32;
        let mut row_left = u32::MAX;
        let mut row_right = 0u32;
        for x in x_start..x_end {
            let rgb = strip.get_pixel(x, y).0;
            let hsv = bgr_to_hsv(rgb[2], rgb[1], rgb[0]);
            if hue_in_range(hsv.h, green_hue)
                && hsv.s >= thresholds.green_bar_min_saturation
                && hsv.v >= thresholds.green_bar_min_value
            {
                green_count = green_count.saturating_add(1);
                if x < row_left {
                    row_left = x;
                }
                if x > row_right {
                    row_right = x;
                }
            }
        }
        if green_count >= min_row_green {
            qualifying_rows = qualifying_rows.saturating_add(1);
            if row_left < min_leftmost_green {
                min_leftmost_green = row_left;
            }
            if row_right > max_rightmost_green {
                max_rightmost_green = row_right;
            }
        }
    }

    let min_qualifying_rows = if y_end.saturating_sub(y_start) <= 3 {
        1
    } else {
        2
    };
    if qualifying_rows < min_qualifying_rows || min_leftmost_green == u32::MAX {
        return (None, false);
    }

    let bar_left = if min_leftmost_green <= x_start.saturating_add(bar_width / 6) {
        min_leftmost_green
    } else {
        x_start
    };
    let span = x_end.saturating_sub(bar_left).max(1) as f32;
    let filled = max_rightmost_green
        .saturating_sub(bar_left)
        .saturating_add(1) as f32;
    let ratio = (filled / span).clamp(0.0, 1.0);
    let complete =
        thresholds.green_complete_ratio.is_finite() && ratio >= thresholds.green_complete_ratio;

    (Some(ratio), complete)
}

/// Computes strict objective completion enforcing the `current < target => false` invariant so
/// partial objectives such as `49,999 / 50,000` are never falsely completed (`PROHIB-03`, `T-02-17`).
fn compute_objective_is_complete(
    current: Option<u64>,
    target: Option<u64>,
    has_completion_marker: bool,
    visual_progress_ratio: Option<f32>,
    green_complete_ratio: f32,
) -> bool {
    if let (Some(curr), Some(tgt)) = (current, target) {
        return tgt > 0 && curr >= tgt;
    }

    has_completion_marker
        && visual_progress_ratio
            .is_none_or(|r| green_complete_ratio.is_finite() && r >= green_complete_ratio)
}

fn is_objective_action_verb(token: &str) -> bool {
    let trimmed = token.trim_matches(|ch: char| !ch.is_alphabetic());
    matches!(
        trimmed.to_ascii_lowercase().as_str(),
        "collect"
            | "defeat"
            | "use"
            | "discover"
            | "harvest"
            | "feed"
            | "earn"
            | "find"
            | "claim"
            | "donate"
            | "pop"
            | "catch"
            | "summon"
            | "complete"
            | "plant"
            | "grow"
            | "buy"
            | "craft"
            | "open"
            | "hatch"
            | "equip"
            | "reach"
            | "activate"
    )
}

/// UTF-8 char-safe heuristic classifying unknown future/event NPC headers as `QuestBearId::Other`.
fn detect_unknown_other_bear_header(cleaned: &str, dict: &QuestDictionary) -> Option<QuestBearId> {
    if cleaned.is_empty()
        || cleaned.chars().any(|ch| ch.is_ascii_digit())
        || dict.parse_progress_counts(cleaned).is_some()
        || dict.is_completion_marker(cleaned)
        || dict.contains_quarantine_keyword(cleaned)
    {
        return None;
    }

    let tokens: Vec<&str> = cleaned.split_whitespace().collect();
    if tokens.is_empty() || tokens.len() > 6 {
        return None;
    }

    let first_alpha = tokens
        .iter()
        .find(|tok| tok.chars().any(char::is_alphabetic))?;
    if is_objective_action_verb(first_alpha) {
        return None;
    }

    let alpha_word_count = tokens
        .iter()
        .filter(|tok| tok.chars().any(char::is_alphabetic))
        .count();

    if cleaned.ends_with(':') && (1..=4).contains(&alpha_word_count) {
        let stripped = cleaned.trim_end_matches(':');
        return QuestDictionary::normalize_other_bear_name(stripped).map(QuestBearId::Other);
    }

    let mentions_bear_or_bee = tokens.iter().any(|tok| {
        let word = tok
            .trim_matches(|ch: char| !ch.is_alphabetic())
            .to_ascii_lowercase();
        word == "bear" || word == "bee"
    });
    if mentions_bear_or_bee && (1..=3).contains(&alpha_word_count) {
        return QuestDictionary::normalize_other_bear_name(cleaned).map(QuestBearId::Other);
    }

    None
}

fn find_matching_quest_index(
    quests: &[ParsedQuest],
    bear: &QuestBearId,
    dict: &QuestDictionary,
) -> Option<usize> {
    quests.iter().position(|q| match (&q.bear, bear) {
        (QuestBearId::KnownV1(a), QuestBearId::KnownV1(b)) => a == b,
        (QuestBearId::Other(a), QuestBearId::Other(b)) => a == b || dict.is_duplicate_line(a, b),
        _ => false,
    })
}

fn clamp_unit(val: f32) -> f32 {
    if val.is_finite() {
        val.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

fn merge_duplicate_objective(
    existing: &mut ParsedObjective,
    candidate: ParsedObjective,
    green_complete_ratio: f32,
) {
    if candidate.confidence > existing.confidence {
        existing.confidence = candidate.confidence;
        if !candidate.normalized_description.is_empty() {
            existing.normalized_description = candidate.normalized_description;
        }
    }
    if existing.current.is_none() && candidate.current.is_some() {
        existing.current = candidate.current;
    }
    if existing.target.is_none() && candidate.target.is_some() {
        existing.target = candidate.target;
    }
    match (existing.visual_progress_ratio, candidate.visual_progress_ratio) {
        (None, Some(r)) => existing.visual_progress_ratio = Some(r),
        (Some(a), Some(b)) if b > a => existing.visual_progress_ratio = Some(b),
        _ => {}
    }
    if existing.matched_field.is_none() {
        existing.matched_field = candidate.matched_field;
    }
    if existing.matched_mob.is_none() {
        existing.matched_mob = candidate.matched_mob;
    }
    if existing.matched_token.is_none() {
        existing.matched_token = candidate.matched_token;
    }
    if existing.matched_pollen_color.is_none() {
        existing.matched_pollen_color = candidate.matched_pollen_color;
    }
    existing.has_completion_marker |= candidate.has_completion_marker;
    existing.has_quarantine_keyword |= candidate.has_quarantine_keyword;
    existing.unrecognized &= candidate.unrecognized;

    let green_complete = existing
        .visual_progress_ratio
        .is_some_and(|r| green_complete_ratio.is_finite() && r >= green_complete_ratio);
    existing.visually_complete =
        existing.visually_complete || green_complete || existing.has_completion_marker;
    existing.is_complete = compute_objective_is_complete(
        existing.current,
        existing.target,
        existing.has_completion_marker,
        existing.visual_progress_ratio,
        green_complete_ratio,
    );
}

fn insert_or_dedup_objective(
    list: &mut Vec<ParsedObjective>,
    candidate: ParsedObjective,
    dict: &QuestDictionary,
    green_complete_ratio: f32,
) -> bool {
    if let Some(existing) = list.iter_mut().find(|existing| {
        let counts_compatible =
            existing.current == candidate.current && existing.target == candidate.target;
        counts_compatible
            && (dict.is_duplicate_line(
                &existing.normalized_description,
                &candidate.normalized_description,
            ) || dict.is_duplicate_line(&existing.raw_ocr_text, &candidate.raw_ocr_text))
    }) {
        merge_duplicate_objective(existing, candidate, green_complete_ratio);
        true
    } else {
        list.push(candidate);
        false
    }
}

/// Pure, input-free Quest Log scroll stitcher and lossless quest parser (`D-13`..`D-16`).
#[derive(Debug, Clone)]
pub struct QuestLogStitcher<R: TextRecognizer> {
    profile: VisionProfile,
    dictionary: QuestDictionary,
    recognizer: R,
    config: QuestStitchConfig,
}

impl<R: TextRecognizer> QuestLogStitcher<R> {
    /// Creates a new `QuestLogStitcher` deriving `QuestStitchConfig` from `profile`.
    pub fn new(profile: VisionProfile, dictionary: QuestDictionary, recognizer: R) -> Self {
        let config = QuestStitchConfig::from_profile(&profile);
        Self {
            profile,
            dictionary,
            recognizer,
            config,
        }
    }

    /// Creates a `QuestLogStitcher` using the embedded default vision profile and BSS dictionary.
    pub fn with_defaults(recognizer: R) -> Result<Self, VisionError> {
        let profile = VisionProfile::embedded_default()?;
        let dictionary = QuestDictionary::embedded_default()?;
        Ok(Self::new(profile, dictionary, recognizer))
    }

    /// Overrides stitch configuration after sanitizing all OOM and threshold bounds (`T-02-16`).
    pub fn with_config(mut self, config: QuestStitchConfig) -> Self {
        self.config = config.sanitized();
        self
    }

    /// Returns the active sanitized [`QuestStitchConfig`].
    pub const fn config(&self) -> &QuestStitchConfig {
        &self.config
    }

    /// Returns the active [`VisionProfile`].
    pub const fn profile(&self) -> &VisionProfile {
        &self.profile
    }

    /// Returns the active [`QuestDictionary`].
    pub const fn dictionary(&self) -> &QuestDictionary {
        &self.dictionary
    }

    /// Returns a reference to the underlying [`TextRecognizer`].
    pub const fn recognizer(&self) -> &R {
        &self.recognizer
    }

    /// Returns `true` when two already-cropped Quest Panel images form a bottom-of-list plateau.
    pub fn is_crop_plateau(&self, prev_crop: &RgbImage, curr_crop: &RgbImage) -> bool {
        is_panel_crop_plateau(prev_crop, curr_crop, self.config.plateau_max_mad)
    }

    /// Crops two full `FrameBuffer`s (excluding the scrollbar margin) and checks bottom plateau.
    pub fn is_bottom_plateau(
        &self,
        prev_frame: &FrameBuffer,
        curr_frame: &FrameBuffer,
        anchors: &HudAnchors,
    ) -> Result<bool, VisionError> {
        let prev_crop = crop_quest_panel_excluding_scrollbar(prev_frame, &self.profile, anchors)?;
        let curr_crop = crop_quest_panel_excluding_scrollbar(curr_frame, &self.profile, anchors)?;
        Ok(self.is_crop_plateau(&prev_crop, &curr_crop))
    }

    /// Validates, crops, stitches, runs OCR on, and losslessly parses a sequence of full frames.
    pub fn stitch_and_parse_frames(
        &self,
        frames: &[FrameBuffer],
        anchors: &HudAnchors,
    ) -> Result<ParsedQuestLog, VisionError> {
        if frames.is_empty() {
            return Ok(ParsedQuestLog::default());
        }

        let cap = self.config.max_frames;
        let frames_truncated = frames.len() > cap;

        let mut crops = Vec::with_capacity(frames.len().min(cap));
        for frame in frames.iter().take(cap) {
            crops.push(crop_quest_panel_excluding_scrollbar(
                frame,
                &self.profile,
                anchors,
            )?);
        }

        let mut log = self.stitch_and_parse_crops(&crops)?;
        log.frames_truncated = log.frames_truncated || frames_truncated;
        Ok(log)
    }

    /// Stitches scrollbar-excluded Quest Panel crops, runs OCR, pairs visual green bars, and
    /// builds a lossless [`ParsedQuestLog`].
    pub fn stitch_and_parse_crops(
        &self,
        crops: &[RgbImage],
    ) -> Result<ParsedQuestLog, VisionError> {
        let stitch = stitch_panel_crops(crops, &self.config);
        if stitch.segments.is_empty() {
            return Ok(ParsedQuestLog::default());
        }

        let ql_thresholds = &self.profile.thresholds.quest_log;
        let green_complete_ratio = ql_thresholds.green_complete_ratio;

        let mut quests: Vec<ParsedQuest> = Vec::new();
        let mut orphan_lines: Vec<ParsedObjective> = Vec::new();
        let mut active_quest_idx: Option<usize> = None;
        let mut deduplicated_objective_count = 0usize;

        for segment in &stitch.segments {
            let lines = self.recognizer.recognize_lines(&segment.image)?;
            for line in lines {
                let cleaned = QuestDictionary::clean_ocr_text(&line.text);
                if cleaned.is_empty() {
                    continue;
                }

                let line_conf = clamp_unit(line.confidence);

                // 1. Check bear header (known v1/other dictionary match first, then unknown Other heuristic).
                let bear_match = if self.dictionary.parse_progress_counts(&cleaned).is_none() {
                    self.dictionary
                        .match_bear_header(&cleaned)
                        .map(|m| (m.bear_id, clamp_unit(m.similarity as f32)))
                        .or_else(|| {
                            detect_unknown_other_bear_header(&cleaned, &self.dictionary)
                                .map(|b| (b, line_conf))
                        })
                } else {
                    None
                };

                if let Some((bear_id, bear_sim)) = bear_match {
                    let header_conf = clamp_unit((line_conf + bear_sim) * 0.5);
                    if let Some(existing_idx) =
                        find_matching_quest_index(&quests, &bear_id, &self.dictionary)
                    {
                        if header_conf > quests[existing_idx].confidence {
                            quests[existing_idx].confidence = header_conf;
                        }
                        active_quest_idx = Some(existing_idx);
                    } else {
                        quests.push(ParsedQuest {
                            bear: bear_id,
                            raw_header_text: line.text.clone(),
                            quest_title: None,
                            objectives: Vec::new(),
                            ready_for_turn_in: false,
                            has_unrecognized_objectives: false,
                            confidence: header_conf,
                        });
                        active_quest_idx = Some(quests.len() - 1);
                    }
                    continue;
                }

                // 2. Check standalone completion marker (e.g., "Complete!") paired with the preceding objective.
                if self.dictionary.is_completion_marker(&cleaned)
                    && cleaned.split_whitespace().count() <= 3
                    && let Some(q_idx) = active_quest_idx
                    && let Some(last_obj) = quests[q_idx].objectives.last_mut()
                {
                    let (marker_visual_ratio, _) =
                        measure_visual_progress_bar(&segment.image, line.rect, ql_thresholds);
                    match (last_obj.visual_progress_ratio, marker_visual_ratio) {
                        (None, Some(r)) => last_obj.visual_progress_ratio = Some(r),
                        (Some(a), Some(b)) if b > a => last_obj.visual_progress_ratio = Some(b),
                        _ => {}
                    }
                    last_obj.has_completion_marker = true;
                    last_obj.visually_complete = true;
                    last_obj.is_complete = compute_objective_is_complete(
                        last_obj.current,
                        last_obj.target,
                        last_obj.has_completion_marker,
                        last_obj.visual_progress_ratio,
                        green_complete_ratio,
                    );
                    continue;
                }

                // 3. Parse objective line and correlate visual green progress bar on the stitched strip.
                let norm = self.dictionary.normalize_objective_line(&cleaned);
                let (visual_progress_ratio, green_complete) =
                    measure_visual_progress_bar(&segment.image, line.rect, ql_thresholds);
                let current = norm.progress.map(|p| p.current);
                let target = norm.progress.map(|p| p.target);
                let visually_complete = green_complete || norm.has_completion_marker;
                let is_complete = compute_objective_is_complete(
                    current,
                    target,
                    norm.has_completion_marker,
                    visual_progress_ratio,
                    green_complete_ratio,
                );
                let confidence =
                    clamp_unit(line_conf * 0.5 + clamp_unit(norm.confidence) * 0.5);

                let candidate = ParsedObjective {
                    raw_ocr_text: line.text.clone(),
                    normalized_description: norm.normalized_description,
                    current,
                    target,
                    visual_progress_ratio,
                    visually_complete,
                    is_complete,
                    matched_field: norm.matched_field,
                    matched_mob: norm.matched_mob,
                    matched_token: norm.matched_token,
                    matched_pollen_color: norm.matched_pollen_color,
                    has_completion_marker: norm.has_completion_marker,
                    has_quarantine_keyword: norm.has_quarantine_keyword,
                    unrecognized: norm.unrecognized,
                    confidence,
                };

                let target_list = if let Some(q_idx) = active_quest_idx {
                    &mut quests[q_idx].objectives
                } else {
                    &mut orphan_lines
                };

                if insert_or_dedup_objective(
                    target_list,
                    candidate,
                    &self.dictionary,
                    green_complete_ratio,
                ) {
                    deduplicated_objective_count += 1;
                }
            }
        }

        // Finalize aggregate quest completion and unrecognized status (D-15, D-16, PROHIB-03, T-02-17).
        for quest in &mut quests {
            quest.has_unrecognized_objectives = quest.objectives.iter().any(|o| o.unrecognized);
            quest.ready_for_turn_in = !quest.objectives.is_empty()
                && quest
                    .objectives
                    .iter()
                    .all(|o| o.is_complete && !o.unrecognized);

            if !quest.objectives.is_empty() {
                let sum: f32 = quest.confidence
                    + quest.objectives.iter().map(|o| o.confidence).sum::<f32>();
                let denom = (quest.objectives.len() + 1) as f32;
                quest.confidence = clamp_unit(sum / denom);
            } else {
                quest.confidence = clamp_unit(quest.confidence);
            }
        }

        Ok(ParsedQuestLog {
            quests,
            orphan_lines,
            frames_processed: stitch.frames_processed,
            frames_truncated: stitch.frames_truncated,
            plateau_detected: stitch.plateau_detected,
            seam_stitch_count: stitch.seam_stitch_count,
            fallback_split_count: stitch.fallback_split_count,
            deduplicated_objective_count,
        })
    }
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
