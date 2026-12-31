//! Non-OCR Roblox topbar, pollen bar, and quest panel anchor locator plus chat/leaderboard
//! HUD hygiene detectors with uniform loading-screen rejection (`D-07`, `D-09`, `D-10`, `D-12`).

use prism_ports::FrameBuffer;

use crate::color::{bgra_pixel_at, bgra_to_hsv, bgra_to_luma, hue_in_range, roi_row_luma_profile};
use crate::profile::{HueRange, RoiId, VisionProfile};
use crate::viewport::ViewportMapper;
use crate::{HudAnchors, PixelRect};

/// Output of the HUD anchor and overlay hygiene pass for a single frame.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct AnchorDetectionResult {
    pub hud_anchors_detected: bool,
    pub anchors: HudAnchors,
    pub chat_open: bool,
    pub leaderboard_open: bool,
    pub confidence: f32,
}

#[derive(Debug, Clone, Copy, Default)]
struct RegionSampleStats {
    total: u32,
    dark: u32,
    bright: u32,
    luma_sum: u64,
}

impl RegionSampleStats {
    fn dark_frac(&self) -> f32 {
        if self.total == 0 {
            0.0
        } else {
            self.dark as f32 / self.total as f32
        }
    }

    fn bright_frac(&self) -> f32 {
        if self.total == 0 {
            0.0
        } else {
            self.bright as f32 / self.total as f32
        }
    }

    fn mean_luma(&self) -> f32 {
        if self.total == 0 {
            0.0
        } else {
            self.luma_sum as f32 / self.total as f32
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct SampleCriteria {
    dark_luma_min: u8,
    dark_luma_max: u8,
    dark_max_sat: f32,
    bright_luma_min: u8,
}

fn sample_dark_and_bright(
    frame: &FrameBuffer,
    rect: PixelRect,
    step_x: u32,
    step_y: u32,
    criteria: SampleCriteria,
) -> RegionSampleStats {
    let clamped = rect.clamp_to(frame.width, frame.height);
    if clamped.is_empty() {
        return RegionSampleStats::default();
    }
    let sx = step_x.max(1);
    let sy = step_y.max(1);
    let mut stats = RegionSampleStats::default();
    let mut y = clamped.y;
    while y < clamped.bottom() {
        let mut x = clamped.x;
        while x < clamped.right() {
            if let Some(px) = bgra_pixel_at(frame, x, y) {
                let luma = bgra_to_luma(px);
                let hsv = bgra_to_hsv(px);
                stats.total = stats.total.saturating_add(1);
                stats.luma_sum = stats.luma_sum.saturating_add(u64::from(luma));
                if luma >= criteria.dark_luma_min
                    && luma <= criteria.dark_luma_max
                    && hsv.s <= criteria.dark_max_sat
                {
                    stats.dark = stats.dark.saturating_add(1);
                }
                if luma >= criteria.bright_luma_min {
                    stats.bright = stats.bright.saturating_add(1);
                }
            }
            x = x.saturating_add(sx);
        }
        y = y.saturating_add(sy);
    }
    stats
}

fn sample_mean_luma_strided(frame: &FrameBuffer, rect: PixelRect, step_x: u32, step_y: u32) -> Option<f32> {
    let clamped = rect.clamp_to(frame.width, frame.height);
    if clamped.is_empty() {
        return None;
    }
    let sx = step_x.max(1);
    let sy = step_y.max(1);
    let mut sum = 0u64;
    let mut count = 0u64;
    let mut y = clamped.y;
    while y < clamped.bottom() {
        let mut x = clamped.x;
        while x < clamped.right() {
            if let Some(px) = bgra_pixel_at(frame, x, y) {
                sum = sum.saturating_add(u64::from(bgra_to_luma(px)));
                count = count.saturating_add(1);
            }
            x = x.saturating_add(sx);
        }
        y = y.saturating_add(sy);
    }
    if count == 0 {
        None
    } else {
        Some(sum as f32 / count as f32)
    }
}

fn detect_topbar_anchor(
    frame: &FrameBuffer,
    profile: &VisionProfile,
    mapper: &ViewportMapper<'_>,
) -> Option<PixelRect> {
    let nominal = mapper.resolve_proportional_roi(
        frame.width,
        frame.height,
        frame.dpi_scale,
        RoiId::Topbar,
    );
    if nominal.width < 4 || nominal.height < 4 {
        return None;
    }

    let scale = ViewportMapper::effective_dpi_scale(frame.dpi_scale);
    let pad_h = (6.0 * scale).round() as u32;
    let search = PixelRect {
        x: nominal.x,
        y: 0,
        width: nominal.width,
        height: nominal.height.saturating_add(pad_h),
    }
    .clamp_to(frame.width, frame.height);

    if search.width < 4 || search.height < 4 {
        return None;
    }

    let min_dark = profile.thresholds.hygiene.topbar_min_dark_coverage;
    let step_x = (search.width / 320).clamp(1, 4);
    let mut row_dark_frac = Vec::with_capacity(search.height as usize);
    let mut row_bright_frac = Vec::with_capacity(search.height as usize);
    let mut row_luma_mean = Vec::with_capacity(search.height as usize);

    for dy in 0..search.height {
        let y = search.y.saturating_add(dy);
        let mut total = 0u32;
        let mut dark = 0u32;
        let mut bright = 0u32;
        let mut luma_sum = 0u64;
        let mut x = search.x;
        while x < search.right() {
            if let Some(px) = bgra_pixel_at(frame, x, y) {
                let luma = bgra_to_luma(px);
                let hsv = bgra_to_hsv(px);
                total = total.saturating_add(1);
                luma_sum = luma_sum.saturating_add(u64::from(luma));
                if luma <= 88 && hsv.s <= 0.28 {
                    dark = dark.saturating_add(1);
                }
                if luma >= 125 {
                    bright = bright.saturating_add(1);
                }
            }
            x = x.saturating_add(step_x);
        }
        let denom = total.max(1) as f32;
        row_dark_frac.push(dark as f32 / denom);
        row_bright_frac.push(bright as f32 / denom);
        row_luma_mean.push(luma_sum as f32 / denom);
    }

    let is_bar_row = |idx: usize| -> bool {
        let d = row_dark_frac[idx];
        let b = row_bright_frac[idx];
        d >= min_dark || (d >= 0.25 && (d + b) >= 0.45)
    };

    // Walk downward from the top edge allowing at most a 1-row seam tolerance.
    let mut detected_h = 0usize;
    let mut idx = 0usize;
    while idx < row_dark_frac.len() {
        if is_bar_row(idx) {
            detected_h = idx + 1;
            idx += 1;
        } else if idx + 1 < row_dark_frac.len() && is_bar_row(idx + 1) && detected_h > 0 {
            detected_h = idx + 2;
            idx += 2;
        } else {
            break;
        }
    }

    let min_expected_h = (nominal.height / 2).max(4) as usize;
    if detected_h < min_expected_h {
        return None;
    }

    let dark_cov: f32 = row_dark_frac[..detected_h].iter().sum::<f32>() / detected_h as f32;
    let bright_cov: f32 = row_bright_frac[..detected_h].iter().sum::<f32>() / detected_h as f32;
    let bar_mean_luma: f32 = row_luma_mean[..detected_h].iter().sum::<f32>() / detected_h as f32;

    if dark_cov < min_dark {
        return None;
    }

    // Measure bottom-edge luminance contrast against a narrow strip right below the topbar.
    let strip_h = (6.0 * scale).round().clamp(4.0, 8.0) as u32;
    let below_strip = PixelRect {
        x: search.x.saturating_add(search.width / 4),
        y: search.y.saturating_add(detected_h as u32),
        width: (search.width / 2).max(4),
        height: strip_h,
    }
    .clamp_to(frame.width, frame.height);

    let below_profile = if below_strip.width <= 480 {
        roi_row_luma_profile(frame, below_strip)
    } else {
        let narrow = PixelRect {
            x: below_strip.x,
            y: below_strip.y,
            width: 320,
            height: below_strip.height,
        }
        .clamp_to(frame.width, frame.height);
        roi_row_luma_profile(frame, narrow)
    };
    let vertical_contrast = if below_profile.is_empty() {
        0.0
    } else {
        let below_mean = below_profile.iter().sum::<f32>() / below_profile.len() as f32;
        (below_mean - bar_mean_luma).abs()
    };

    // Reject uniform dark/black/gray loading screens (VISN-02 empty edge, T-02-13).
    let has_icon_highlights = (0.004..=0.45).contains(&bright_cov);
    let has_bottom_edge_contrast = vertical_contrast >= 10.0;
    if !(has_icon_highlights || has_bottom_edge_contrast) {
        return None;
    }

    Some(
        PixelRect {
            x: search.x,
            y: search.y,
            width: search.width,
            height: detected_h as u32,
        }
        .clamp_to(frame.width, frame.height),
    )
}

fn rect_union(a: PixelRect, b: PixelRect) -> PixelRect {
    if a.is_empty() {
        return b;
    }
    if b.is_empty() {
        return a;
    }
    let x = a.x.min(b.x);
    let y = a.y.min(b.y);
    let right = a.right().max(b.right());
    let bottom = a.bottom().max(b.bottom());
    PixelRect {
        x,
        y,
        width: right.saturating_sub(x),
        height: bottom.saturating_sub(y),
    }
}

fn longest_true_run(flags: &[bool]) -> Option<(usize, usize)> {
    let mut best: Option<(usize, usize)> = None;
    let mut cur_start: Option<usize> = None;

    for (i, &flag) in flags.iter().enumerate() {
        if flag {
            if cur_start.is_none() {
                cur_start = Some(i);
            }
        } else if let Some(start) = cur_start.take() {
            let len = i - start;
            if best.is_none_or(|(bs, be)| len > (be - bs)) {
                best = Some((start, i));
            }
        }
    }
    if let Some(start) = cur_start {
        let len = flags.len() - start;
        if best.is_none_or(|(bs, be)| len > (be - bs)) {
            best = Some((start, flags.len()));
        }
    }
    best
}

fn detect_pollen_bar_anchor(
    frame: &FrameBuffer,
    profile: &VisionProfile,
    mapper: &ViewportMapper<'_>,
    partial_anchors: &HudAnchors,
) -> Option<PixelRect> {
    let nominal_anchor = mapper.resolve_roi(frame, partial_anchors, RoiId::PollenBar);
    let nominal_prop = mapper.resolve_proportional_roi(
        frame.width,
        frame.height,
        frame.dpi_scale,
        RoiId::PollenBar,
    );
    if nominal_anchor.width < 8 || nominal_anchor.height < 4 {
        return None;
    }

    let scale = ViewportMapper::effective_dpi_scale(frame.dpi_scale);
    let pad = (8.0 * scale).round().max(4.0) as u32;
    let combined = rect_union(nominal_anchor, nominal_prop);

    let min_y = partial_anchors
        .topbar
        .map_or(0, |tb| tb.bottom().saturating_add(1));
    let raw_x = combined.x.saturating_sub(pad);
    let raw_y = combined.y.saturating_sub(pad).max(min_y);
    let raw_right = combined.right().saturating_add(pad);
    let raw_bottom = combined.bottom().saturating_add(pad);

    let search = PixelRect {
        x: raw_x,
        y: raw_y,
        width: raw_right.saturating_sub(raw_x),
        height: raw_bottom.saturating_sub(raw_y),
    }
    .clamp_to(frame.width, frame.height);

    if search.width < 8 || search.height < 4 {
        return None;
    }

    let pt = &profile.thresholds.pollen;
    let primary_hue = HueRange {
        min_deg: pt.hue_min_deg,
        max_deg: pt.hue_max_deg,
    };
    let wrap_hue = HueRange {
        min_deg: pt.wrap_hue_min_deg,
        max_deg: 360.0,
    };
    let track_max_v = (pt.unfilled_max_value + 0.08).clamp(0.0, 1.0);
    let track_max_s = (pt.unfilled_max_saturation + 0.08).clamp(0.0, 1.0);

    let step_x = if search.width > 360 { 2u32 } else { 1u32 };
    let cols = (search.width.saturating_add(step_x - 1) / step_x) as usize;
    let rows = search.height as usize;

    // 0 = background, 1 = dark track, 2 = warm fill, 3 = white label
    let mut grid = vec![0u8; rows.saturating_mul(cols)];
    let mut row_flags = vec![false; rows];
    let min_row_bar_cols = ((nominal_anchor.width as f32 / step_x as f32) * 0.42).max(2.0) as usize;

    for (dy, row_flag) in row_flags.iter_mut().enumerate() {
        let y = search.y.saturating_add(dy as u32);
        let mut bar_hits = 0usize;
        let mut white_hits = 0usize;
        let row_offset = dy * cols;
        for col in 0..cols {
            let x = search.x.saturating_add((col as u32).saturating_mul(step_x));
            if let Some(px) = bgra_pixel_at(frame, x, y) {
                let hsv = bgra_to_hsv(px);
                let luma = bgra_to_luma(px);
                let is_warm = (hue_in_range(hsv.h, primary_hue) || hue_in_range(hsv.h, wrap_hue))
                    && hsv.s >= pt.min_saturation
                    && hsv.v >= pt.min_value;
                let is_dark = hsv.v <= track_max_v && hsv.s <= track_max_s;
                let is_white = luma >= 170 && hsv.s <= 0.22;

                if is_warm {
                    grid[row_offset + col] = 2;
                    bar_hits += 1;
                } else if is_dark {
                    grid[row_offset + col] = 1;
                    bar_hits += 1;
                } else if is_white {
                    grid[row_offset + col] = 3;
                    white_hits += 1;
                }
            }
        }
        // White centered text sits inside a bar row; count it only when genuine bar pixels exist.
        let effective_hits = if bar_hits > 0 {
            bar_hits + white_hits.min(bar_hits)
        } else {
            0
        };
        *row_flag = effective_hits >= min_row_bar_cols;
    }

    let (y_start, y_end) = longest_true_run(&row_flags)?;
    let det_h = (y_end - y_start) as u32;
    let min_h = ((nominal_anchor.height as f32) * 0.40).round().max(4.0) as u32;
    let max_h = ((nominal_anchor.height as f32) * 1.45).round() as u32;
    if det_h < min_h || det_h > max_h {
        return None;
    }

    let mut col_flags = vec![false; cols];
    let min_col_hits = ((det_h as f32) * 0.45).ceil().max(2.0) as usize;
    for (col, col_flag) in col_flags.iter_mut().enumerate() {
        let mut bar_hits = 0usize;
        let mut white_hits = 0usize;
        for dy in y_start..y_end {
            match grid[dy * cols + col] {
                1 | 2 => bar_hits += 1,
                3 => white_hits += 1,
                _ => {}
            }
        }
        let effective = if bar_hits > 0 {
            bar_hits + white_hits
        } else {
            0
        };
        *col_flag = effective >= min_col_hits;
    }

    let (cx_start, cx_end) = longest_true_run(&col_flags)?;
    let det_x = search.x.saturating_add((cx_start as u32).saturating_mul(step_x));
    let det_w = ((cx_end - cx_start) as u32)
        .saturating_mul(step_x)
        .min(search.right().saturating_sub(det_x));
    let min_w = ((nominal_anchor.width as f32) * 0.45).round().max(8.0) as u32;
    let max_w = ((nominal_anchor.width as f32) * 1.20).round() as u32;
    if det_w < min_w || det_w > max_w {
        return None;
    }

    let cand = PixelRect {
        x: det_x,
        y: search.y.saturating_add(y_start as u32),
        width: det_w,
        height: det_h,
    }
    .clamp_to(frame.width, frame.height);

    // Verify non-uniform bar structure or border contrast (rejects solid dark screens, T-02-13).
    let mut total = 0u32;
    let mut warm_count = 0u32;
    let mut dark_count = 0u32;
    let mut white_count = 0u32;
    for dy in y_start..y_end {
        let row_offset = dy * cols;
        for col in cx_start..cx_end {
            total = total.saturating_add(1);
            match grid[row_offset + col] {
                1 => dark_count = dark_count.saturating_add(1),
                2 => warm_count = warm_count.saturating_add(1),
                3 => white_count = white_count.saturating_add(1),
                _ => {}
            }
        }
    }
    let denom = total.max(1) as f32;
    let warm_frac = warm_count as f32 / denom;
    let dark_frac = dark_count as f32 / denom;
    let white_frac = white_count as f32 / denom;

    let cand_mean = sample_mean_luma_strided(frame, cand, 2, 2).unwrap_or(0.0);
    let below_ring = PixelRect {
        x: cand.x,
        y: cand.bottom().saturating_add(2),
        width: cand.width,
        height: 4,
    }
    .clamp_to(frame.width, frame.height);
    let ext_contrast = sample_mean_luma_strided(frame, below_ring, 2, 1)
        .map_or(0.0, |ext| (ext - cand_mean).abs());

    let has_structure = warm_frac >= 0.01
        || ((0.005..=0.45).contains(&white_frac) && dark_frac >= 0.30)
        || (ext_contrast >= 12.0 && dark_frac >= 0.35);
    if !has_structure {
        return None;
    }

    Some(cand)
}

fn detect_quest_panel_anchor(
    frame: &FrameBuffer,
    mapper: &ViewportMapper<'_>,
    partial_anchors: &HudAnchors,
) -> Option<PixelRect> {
    let rect = mapper
        .resolve_roi(frame, partial_anchors, RoiId::QuestPanel)
        .clamp_to(frame.width, frame.height);
    if rect.width < 12 || rect.height < 12 {
        return None;
    }

    let step = (rect.width.min(rect.height) / 64).clamp(1, 4);
    let half_h = rect.height / 2;
    let upper = PixelRect {
        x: rect.x,
        y: rect.y,
        width: rect.width,
        height: half_h.max(1),
    };
    let lower = PixelRect {
        x: rect.x,
        y: rect.y.saturating_add(half_h),
        width: rect.width,
        height: rect.height.saturating_sub(half_h).max(1),
    };

    let quest_criteria = SampleCriteria {
        dark_luma_min: 16,
        dark_luma_max: 100,
        dark_max_sat: 0.48,
        bright_luma_min: 140,
    };
    let upper_stats = sample_dark_and_bright(frame, upper, step, step, quest_criteria);
    let lower_stats = sample_dark_and_bright(frame, lower, step, step, quest_criteria);

    // Require BOTH upper and lower halves to carry dark quest-panel pixels so a ChatOverlay
    // covering only the upper ~40% of the QuestPanel ROI never false-triggers quest_panel.
    if upper_stats.dark_frac() < 0.35 || lower_stats.dark_frac() < 0.35 {
        return None;
    }

    let total = upper_stats.total.saturating_add(lower_stats.total).max(1) as f32;
    let dark_frac = (upper_stats.dark.saturating_add(lower_stats.dark)) as f32 / total;
    let bright_frac = (upper_stats.bright.saturating_add(lower_stats.bright)) as f32 / total;
    let panel_mean = (upper_stats.luma_sum.saturating_add(lower_stats.luma_sum)) as f32 / total;

    if dark_frac < 0.40 {
        return None;
    }

    let ext_right = PixelRect {
        x: rect.right().saturating_add(2),
        y: rect.y,
        width: 8,
        height: rect.height,
    }
    .clamp_to(frame.width, frame.height);
    let edge_contrast = sample_mean_luma_strided(frame, ext_right, 2, step)
        .map_or(0.0, |ext| (ext - panel_mean).abs());

    let has_text = (0.005..=0.45).contains(&bright_frac);
    if !(has_text || edge_contrast >= 12.0) {
        return None;
    }

    Some(rect)
}

fn detect_overlay_open(
    frame: &FrameBuffer,
    roi: PixelRect,
    min_coverage: f32,
    is_left_aligned: bool,
) -> bool {
    let clamped = roi.clamp_to(frame.width, frame.height);
    if clamped.width < 12 || clamped.height < 12 {
        return false;
    }

    let overlay_criteria = SampleCriteria {
        dark_luma_min: 14,
        dark_luma_max: 92,
        dark_max_sat: 0.25,
        bright_luma_min: 135,
    };
    let step = (clamped.width.min(clamped.height) / 64).clamp(1, 3);
    let stats = sample_dark_and_bright(frame, clamped, step, step, overlay_criteria);
    if stats.dark_frac() < min_coverage {
        return false;
    }

    // Verify both the top strip and the inner vertical edge strip carry dark overlay pixels
    // so an open QuestPanel (which sits lower and narrower than ChatOverlay) cannot false-trigger
    // chat_open.
    let edge_cov_min = min_coverage * 0.75;
    let top_band = PixelRect {
        x: clamped.x,
        y: clamped.y,
        width: clamped.width,
        height: (clamped.height / 10).max(4),
    };
    let top_stats = sample_dark_and_bright(frame, top_band, step, 1, overlay_criteria);
    if top_stats.dark_frac() < edge_cov_min {
        return false;
    }

    let side_w = (clamped.width / 10).max(4);
    let side_band = if is_left_aligned {
        PixelRect {
            x: clamped.right().saturating_sub(side_w),
            y: clamped.y,
            width: side_w,
            height: clamped.height,
        }
    } else {
        PixelRect {
            x: clamped.x,
            y: clamped.y,
            width: side_w,
            height: clamped.height,
        }
    };
    let side_stats = sample_dark_and_bright(frame, side_band, 1, step, overlay_criteria);
    if side_stats.dark_frac() < edge_cov_min {
        return false;
    }

    // Require non-uniform overlay structure (light text rows or exterior border contrast)
    // so uniform dark loading screens or dark night skies never false-trigger (T-02-13).
    let has_text = (0.004..=0.45).contains(&stats.bright_frac());
    let ext_strip = if is_left_aligned {
        PixelRect {
            x: clamped.right().saturating_add(2),
            y: clamped.y,
            width: 8,
            height: clamped.height,
        }
    } else {
        PixelRect {
            x: clamped.x.saturating_sub(10),
            y: clamped.y,
            width: 8,
            height: clamped.height,
        }
    }
    .clamp_to(frame.width, frame.height);
    let edge_contrast = sample_mean_luma_strided(frame, ext_strip, 2, step)
        .map_or(0.0, |ext| (ext - stats.mean_luma()).abs());

    has_text || edge_contrast >= 12.0
}

/// Locates primary BSS/Roblox HUD anchors (`topbar`, `pollen_bar`, `quest_panel`) and detects
/// open `chat_open` / `leaderboard_open` overlays without invoking OCR or cloning the frame.
pub fn detect_hud_anchors_and_hygiene(
    frame: &FrameBuffer,
    profile: &VisionProfile,
    mapper: &ViewportMapper<'_>,
) -> AnchorDetectionResult {
    if frame.width < 4 || frame.height < 4 {
        return AnchorDetectionResult::default();
    }

    let topbar = detect_topbar_anchor(frame, profile, mapper);
    let partial_after_topbar = HudAnchors {
        topbar,
        pollen_bar: None,
        quest_panel: None,
    };

    let pollen_bar = detect_pollen_bar_anchor(frame, profile, mapper, &partial_after_topbar);
    let partial_with_primary = HudAnchors {
        topbar,
        pollen_bar,
        quest_panel: None,
    };

    let quest_panel = detect_quest_panel_anchor(frame, mapper, &partial_with_primary);
    let anchors = HudAnchors {
        topbar,
        pollen_bar,
        quest_panel,
    };

    let chat_roi = mapper.resolve_roi(frame, &anchors, RoiId::ChatOverlay);
    let lb_roi = mapper.resolve_roi(frame, &anchors, RoiId::LeaderboardOverlay);
    let chat_open = detect_overlay_open(
        frame,
        chat_roi,
        profile.thresholds.hygiene.chat_dark_panel_min_coverage,
        true,
    );
    let leaderboard_open = detect_overlay_open(
        frame,
        lb_roi,
        profile.thresholds.hygiene.leaderboard_dark_panel_min_coverage,
        false,
    );

    let hud_anchors_detected = topbar.is_some() || pollen_bar.is_some();
    let base_confidence: f32 = match (topbar.is_some(), pollen_bar.is_some()) {
        (true, true) => {
            if chat_open || leaderboard_open {
                0.90
            } else {
                1.0
            }
        }
        (true, false) | (false, true) => 0.65,
        (false, false) => 0.0,
    };

    AnchorDetectionResult {
        hud_anchors_detected,
        anchors,
        chat_open,
        leaderboard_open,
        confidence: base_confidence.clamp(0.0, 1.0),
    }
}

#[cfg(test)]
mod tests {
    use prism_ports::FrameBuffer;

    use super::*;
    use crate::PixelRect;
    use crate::profile::{RoiId, VisionProfile};

    fn make_solid_frame(width: u32, height: u32, dpi_scale: f32, bgra: [u8; 4]) -> FrameBuffer {
        let pixel_count = (width as usize) * (height as usize);
        let mut pixels = Vec::with_capacity(pixel_count * 4);
        for _ in 0..pixel_count {
            pixels.extend_from_slice(&bgra);
        }
        FrameBuffer {
            width,
            height,
            dpi_scale,
            captured_at_ms: 1_000,
            bgra_pixels: pixels,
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
        // Dark translucent Roblox topbar chrome + crisp white Roblox/menu icons on the left.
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

    fn draw_pollen_bar(frame: &mut FrameBuffer, rect: PixelRect, fill_pct: f32) {
        // Outer dark border + track
        fill_rect(frame, rect, [24, 24, 28, 255]);
        let inset_x = (rect.width / 40).max(2);
        let inset_y = (rect.height / 8).max(2);
        let inner = PixelRect {
            x: rect.x + inset_x,
            y: rect.y + inset_y,
            width: rect.width.saturating_sub(inset_x * 2),
            height: rect.height.saturating_sub(inset_y * 2),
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
                // Warm amber-yellow BSS pollen in BGRA (B=32, G=190, R=248)
                [32, 190, 248, 255],
            );
        }
        // Small centered white numeric label band
        let text_w = (inner.width / 6).max(16);
        let text_h = (inner.height / 3).max(4);
        fill_rect(
            frame,
            PixelRect {
                x: inner.x + (inner.width.saturating_sub(text_w)) / 2,
                y: inner.y + (inner.height.saturating_sub(text_h)) / 2,
                width: text_w,
                height: text_h,
            },
            [245, 245, 245, 255],
        );
    }

    fn draw_quest_panel(frame: &mut FrameBuffer, rect: PixelRect) {
        // Warm charcoal BSS quest log panel with light objective lines.
        fill_rect(frame, rect, [42, 46, 54, 255]);
        let line_h = 8u32;
        let mut y = rect.y + 18;
        while y + line_h + 6 < rect.bottom() {
            fill_rect(
                frame,
                PixelRect {
                    x: rect.x + 14,
                    y,
                    width: rect.width.saturating_sub(44),
                    height: line_h,
                },
                [230, 232, 235, 255],
            );
            y += 28;
        }
    }

    fn draw_dark_overlay_with_text(frame: &mut FrameBuffer, rect: PixelRect) {
        // Translucent dark Roblox chat / leaderboard overlay + bright text rows.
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

    #[test]
    fn detects_primary_hud_anchors_across_dpi_scales_and_day_night_lighting() {
        let profile = VisionProfile::embedded_default().unwrap();
        let mapper = ViewportMapper::new(&profile);

        let configs = [
            (1920u32, 1080u32, 1.0f32),
            (1920, 1080, 1.25),
            (2560, 1440, 1.5),
            (1280, 720, 1.0),
        ];
        // Bright daytime sky (BGRA) vs dark nighttime sky (BGRA)
        let skies = [
            ("day", [235u8, 195, 130, 255]),
            ("night", [68u8, 34, 24, 255]),
        ];

        for (w, h, dpi) in configs {
            for (lighting, sky) in skies {
                let mut frame = make_solid_frame(w, h, dpi, sky);
                let topbar_roi = mapper.resolve_proportional_roi(w, h, dpi, RoiId::Topbar);
                draw_topbar(&mut frame, topbar_roi);

                let partial = HudAnchors {
                    topbar: Some(topbar_roi),
                    ..HudAnchors::default()
                };
                let pollen_roi = mapper.resolve_roi(&frame, &partial, RoiId::PollenBar);
                let quest_roi = mapper.resolve_roi(&frame, &partial, RoiId::QuestPanel);
                draw_pollen_bar(&mut frame, pollen_roi, 62.0);
                draw_quest_panel(&mut frame, quest_roi);

                let res = detect_hud_anchors_and_hygiene(&frame, &profile, &mapper);
                assert!(
                    res.hud_anchors_detected,
                    "expected hud_anchors_detected at {w}x{h}@{dpi} ({lighting})"
                );
                assert!(
                    res.anchors.topbar.is_some(),
                    "missing topbar anchor at {w}x{h}@{dpi} ({lighting})"
                );
                assert!(
                    res.anchors.pollen_bar.is_some(),
                    "missing pollen_bar anchor at {w}x{h}@{dpi} ({lighting})"
                );
                assert!(
                    res.anchors.quest_panel.is_some(),
                    "missing quest_panel anchor at {w}x{h}@{dpi} ({lighting})"
                );
                assert!(
                    !res.chat_open,
                    "unexpected chat_open at {w}x{h}@{dpi} ({lighting})"
                );
                assert!(
                    !res.leaderboard_open,
                    "unexpected leaderboard_open at {w}x{h}@{dpi} ({lighting})"
                );
                assert!(
                    res.confidence >= 0.85,
                    "expected anchor confidence >= 0.85 at {w}x{h}@{dpi} ({lighting}), got {}",
                    res.confidence
                );
            }
        }
    }

    #[test]
    fn tracks_pollen_bar_positional_jitter_within_3px() {
        let profile = VisionProfile::embedded_default().unwrap();
        let mapper = ViewportMapper::new(&profile);

        for (dx, dy) in [(4i32, 3i32), (-3, -2)] {
            let mut frame = make_solid_frame(1920, 1080, 1.0, [230, 195, 135, 255]);
            let topbar_roi = mapper.resolve_proportional_roi(1920, 1080, 1.0, RoiId::Topbar);
            draw_topbar(&mut frame, topbar_roi);

            let partial = HudAnchors {
                topbar: Some(topbar_roi),
                ..HudAnchors::default()
            };
            let nominal = mapper.resolve_roi(&frame, &partial, RoiId::PollenBar);
            let shifted = PixelRect {
                x: (nominal.x as i32 + dx).max(0) as u32,
                y: (nominal.y as i32 + dy).max(0) as u32,
                width: nominal.width,
                height: nominal.height,
            };
            draw_pollen_bar(&mut frame, shifted, 55.0);

            let res = detect_hud_anchors_and_hygiene(&frame, &profile, &mapper);
            let detected = res
                .anchors
                .pollen_bar
                .expect("shifted pollen bar should still be detected");
            let expected_cx = shifted.x as f32 + shifted.width as f32 * 0.5;
            let expected_cy = shifted.y as f32 + shifted.height as f32 * 0.5;
            let actual_cx = detected.x as f32 + detected.width as f32 * 0.5;
            let actual_cy = detected.y as f32 + detected.height as f32 * 0.5;
            assert!(
                (actual_cx - expected_cx).abs() <= 3.0 && (actual_cy - expected_cy).abs() <= 3.0,
                "jitter ({dx}, {dy}) drifted too far: expected center ({expected_cx}, {expected_cy}), got ({actual_cx}, {actual_cy})"
            );
        }
    }

    #[test]
    fn classifies_chat_and_leaderboard_hygiene_overlays_and_handles_occlusion() {
        let profile = VisionProfile::embedded_default().unwrap();
        let mapper = ViewportMapper::new(&profile);

        let base_hud = || {
            let mut frame = make_solid_frame(1920, 1080, 1.0, [225, 190, 130, 255]);
            let tb = mapper.resolve_proportional_roi(1920, 1080, 1.0, RoiId::Topbar);
            draw_topbar(&mut frame, tb);
            let partial = HudAnchors {
                topbar: Some(tb),
                ..HudAnchors::default()
            };
            let pb = mapper.resolve_roi(&frame, &partial, RoiId::PollenBar);
            draw_pollen_bar(&mut frame, pb, 40.0);
            frame
        };

        let chat_roi = mapper.resolve_proportional_roi(1920, 1080, 1.0, RoiId::ChatOverlay);
        let lb_roi = mapper.resolve_proportional_roi(1920, 1080, 1.0, RoiId::LeaderboardOverlay);

        // Chat only
        let mut chat_frame = base_hud();
        draw_dark_overlay_with_text(&mut chat_frame, chat_roi);
        let res_chat = detect_hud_anchors_and_hygiene(&chat_frame, &profile, &mapper);
        assert!(res_chat.chat_open);
        assert!(!res_chat.leaderboard_open);

        // Leaderboard only
        let mut lb_frame = base_hud();
        draw_dark_overlay_with_text(&mut lb_frame, lb_roi);
        let res_lb = detect_hud_anchors_and_hygiene(&lb_frame, &profile, &mapper);
        assert!(!res_lb.chat_open);
        assert!(res_lb.leaderboard_open);

        // Both open
        let mut both_frame = base_hud();
        draw_dark_overlay_with_text(&mut both_frame, chat_roi);
        draw_dark_overlay_with_text(&mut both_frame, lb_roi);
        let res_both = detect_hud_anchors_and_hygiene(&both_frame, &profile, &mapper);
        assert!(res_both.chat_open);
        assert!(res_both.leaderboard_open);

        // Opaque overlay occluding topbar and pollen bar -> hud_anchors_detected = false, reduced confidence
        let mut occluded = make_solid_frame(1920, 1080, 1.0, [225, 190, 130, 255]);
        draw_dark_overlay_with_text(&mut occluded, chat_roi);
        draw_dark_overlay_with_text(&mut occluded, lb_roi);
        let res_occ = detect_hud_anchors_and_hygiene(&occluded, &profile, &mapper);
        assert!(!res_occ.hud_anchors_detected);
        assert!(res_occ.chat_open);
        assert!(res_occ.leaderboard_open);
        assert!(res_occ.confidence <= profile.anchor_loss_confidence_scale);
    }

    #[test]
    fn rejects_uniform_loading_screens_and_handles_1x1_frames_safely() {
        let profile = VisionProfile::embedded_default().unwrap();
        let mapper = ViewportMapper::new(&profile);

        let solid_colors = [
            [0u8, 0, 0, 255],
            [30, 30, 30, 255],
            [128, 128, 128, 255],
            [255, 255, 255, 255],
        ];
        for bgra in solid_colors {
            let frame = make_solid_frame(1920, 1080, 1.0, bgra);
            let res = detect_hud_anchors_and_hygiene(&frame, &profile, &mapper);
            assert!(
                !res.hud_anchors_detected,
                "solid screen {bgra:?} must not trigger hud_anchors_detected"
            );
            assert_eq!(res.anchors, HudAnchors::default());
            assert!(
                !res.chat_open,
                "solid screen {bgra:?} must not trigger chat_open"
            );
            assert!(
                !res.leaderboard_open,
                "solid screen {bgra:?} must not trigger leaderboard_open"
            );
            assert_eq!(res.confidence, 0.0);
        }

        // Minimal valid 1x1 frame must never panic or return false positives
        let tiny = make_solid_frame(1, 1, 1.0, [25, 25, 25, 255]);
        let res_tiny = detect_hud_anchors_and_hygiene(&tiny, &profile, &mapper);
        assert!(!res_tiny.hud_anchors_detected);
        assert_eq!(res_tiny.anchors, HudAnchors::default());
        assert!(!res_tiny.chat_open);
        assert!(!res_tiny.leaderboard_open);
        assert_eq!(res_tiny.confidence, 0.0);
    }
}
