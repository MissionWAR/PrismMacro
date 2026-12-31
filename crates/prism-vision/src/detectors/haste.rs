//! Zero-OCR buff-strip Haste lightning icon NCC and `1..=10` stack-badge bitmap NCC detector
//! (`D-07`, `D-10`, `D-12`).

use image::GrayImage;
use image::imageops::{FilterType, resize};
use imageproc::template_matching::{MatchTemplateMethod, match_template};
use prism_ports::FrameBuffer;

use crate::color::{bgr_to_hsv, bgr_to_luma, hue_in_range};
use crate::profile::{HueRange, RoiId, VisionProfile};
use crate::viewport::ViewportMapper;
use crate::{HudAnchors, PixelRect};

/// Output of the zero-OCR Haste buff stack detector.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct HasteDetectionResult {
    pub haste_stacks: u8,
    pub confidence: f32,
    pub icon_ncc: f32,
    pub digit_ncc: f32,
}

const ICON_TEMPLATE_DIM: u32 = 16;
const ICON_SEARCH_DIM: u32 = 18;
const DIGIT_TEMPLATE_DIM: u32 = 10;
const DIGIT_SEARCH_DIM: u32 = 12;

const fn bitmap_16x16(rows: [&[u8; 16]; 16], bg: u8, fg: u8) -> [u8; 256] {
    let mut out = [bg; 256];
    let mut y = 0usize;
    while y < 16 {
        let mut x = 0usize;
        while x < 16 {
            if rows[y][x] == b'#' {
                out[y * 16 + x] = fg;
            }
            x += 1;
        }
        y += 1;
    }
    out
}

const fn bitmap_10x10(rows: [&[u8; 10]; 10], bg: u8, fg: u8) -> [u8; 100] {
    let mut out = [bg; 100];
    let mut y = 0usize;
    while y < 10 {
        let mut x = 0usize;
        while x < 10 {
            if rows[y][x] == b'#' {
                out[y * 10 + x] = fg;
            }
            x += 1;
        }
        y += 1;
    }
    out
}

/// Canonical `16x16` grayscale Haste lightning-bolt icon template (`28` background, `245` strokes).
pub const HASTE_ICON_TEMPLATE_16X16: [u8; 256] = bitmap_16x16(
    [
        b"................",
        b".......####.....",
        b"......####......",
        b".....####.......",
        b"....####........",
        b"...####.........",
        b"..##########....",
        b"..##########....",
        b"......####......",
        b".....####.......",
        b"....####........",
        b"...####.........",
        b"..####..........",
        b"..###...........",
        b"..##............",
        b"................",
    ],
    28,
    245,
);

/// Canonical `10x10` grayscale stack-badge bitmap templates for Haste stack counts `1..=10`
/// (index `0` = `"1"` through index `9` = `"10"`).
pub const STACK_BADGE_TEMPLATES_10X10: [[u8; 100]; 10] = [
    // "1"
    bitmap_10x10(
        [
            b"..........",
            b"....##....",
            b"...###....",
            b"..####....",
            b"....##....",
            b"....##....",
            b"....##....",
            b"....##....",
            b"..######..",
            b"..........",
        ],
        24,
        246,
    ),
    // "2"
    bitmap_10x10(
        [
            b"..........",
            b"..######..",
            b".##....##.",
            b".......##.",
            b".....###..",
            b"...###....",
            b"..##......",
            b".##.......",
            b".########.",
            b"..........",
        ],
        24,
        246,
    ),
    // "3"
    bitmap_10x10(
        [
            b"..........",
            b"..######..",
            b".##....##.",
            b".......##.",
            b"....####..",
            b".......##.",
            b".##....##.",
            b".##....##.",
            b"..######..",
            b"..........",
        ],
        24,
        246,
    ),
    // "4"
    bitmap_10x10(
        [
            b"..........",
            b".....###..",
            b"....####..",
            b"...##.##..",
            b"..##..##..",
            b".########.",
            b"......##..",
            b"......##..",
            b"......##..",
            b"..........",
        ],
        24,
        246,
    ),
    // "5"
    bitmap_10x10(
        [
            b"..........",
            b".########.",
            b".##.......",
            b".##.......",
            b".#######..",
            b".......##.",
            b".......##.",
            b".##....##.",
            b"..######..",
            b"..........",
        ],
        24,
        246,
    ),
    // "6"
    bitmap_10x10(
        [
            b"..........",
            b"...#####..",
            b"..##......",
            b".##.......",
            b".#######..",
            b".##....##.",
            b".##....##.",
            b".##....##.",
            b"..######..",
            b"..........",
        ],
        24,
        246,
    ),
    // "7"
    bitmap_10x10(
        [
            b"..........",
            b".########.",
            b".########.",
            b"......##..",
            b".....##...",
            b"....##....",
            b"...##.....",
            b"...##.....",
            b"...##.....",
            b"..........",
        ],
        24,
        246,
    ),
    // "8"
    bitmap_10x10(
        [
            b"..........",
            b"..######..",
            b".##....##.",
            b".##....##.",
            b"..######..",
            b".##....##.",
            b".##....##.",
            b".##....##.",
            b"..######..",
            b"..........",
        ],
        24,
        246,
    ),
    // "9"
    bitmap_10x10(
        [
            b"..........",
            b"..######..",
            b".##....##.",
            b".##....##.",
            b"..#######.",
            b".......##.",
            b"......##..",
            b"....###...",
            b"..####....",
            b"..........",
        ],
        24,
        246,
    ),
    // "10"
    bitmap_10x10(
        [
            b"..........",
            b"..#..###..",
            b".##.##.##.",
            b"..#.##.##.",
            b"..#.##.##.",
            b"..#.##.##.",
            b"..#.##.##.",
            b"..#.##.##.",
            b".###.###..",
            b"..........",
        ],
        24,
        246,
    ),
];

fn extract_gray_roi_compact(frame: &FrameBuffer, rect: PixelRect, target_max: u32) -> Option<(GrayImage, u8)> {
    let clamped = rect.clamp_to(frame.width, frame.height);
    if clamped.is_empty() {
        return None;
    }

    let ds = (clamped.width.max(clamped.height) / target_max.max(8)).max(1);
    let gw = (clamped.width / ds).max(1);
    let gh = (clamped.height / ds).max(1);
    let stride = (frame.width as usize).saturating_mul(4);
    let pixels = &frame.bgra_pixels;

    let mut raw = vec![0u8; (gw as usize).saturating_mul(gh as usize)];
    let mut min_luma = u8::MAX;
    let mut max_luma = u8::MIN;

    for dy in 0..gh {
        let sy = clamped.y.saturating_add(dy.saturating_mul(ds)) as usize;
        let row_start = sy.saturating_mul(stride);
        let dst_row = (dy as usize).saturating_mul(gw as usize);
        if let Some(row) = pixels.get(row_start..row_start + stride) {
            for dx in 0..gw {
                let sx = clamped.x.saturating_add(dx.saturating_mul(ds)) as usize;
                let off = sx.saturating_mul(4);
                let luma = if off + 4 <= row.len() {
                    bgr_to_luma(row[off], row[off + 1], row[off + 2])
                } else {
                    0
                };
                min_luma = min_luma.min(luma);
                max_luma = max_luma.max(luma);
                raw[dst_row + (dx as usize)] = luma;
            }
        }
    }

    let contrast = max_luma.saturating_sub(min_luma);
    GrayImage::from_raw(gw, gh, raw).map(|img| (img, contrast))
}

fn extract_padded_yellow_gray(
    frame: &FrameBuffer,
    rect: PixelRect,
    pad_x: i64,
    pad_y: i64,
) -> Option<(GrayImage, u8)> {
    let w_total = (rect.width as i64).saturating_add(pad_x.saturating_mul(2));
    let h_total = (rect.height as i64).saturating_add(pad_y.saturating_mul(2));
    if w_total <= 0 || h_total <= 0 || frame.width == 0 || frame.height == 0 {
        return None;
    }

    // Integer-decimate down to ~18..35 px per axis before resizing to 18x18 (D-07).
    let ds = ((w_total.max(h_total) as u32) / 22).max(1) as i64;
    let gw = ((w_total / ds) as u32).max(ICON_SEARCH_DIM);
    let gh = ((h_total / ds) as u32).max(ICON_SEARCH_DIM);

    let stride = (frame.width as usize).saturating_mul(4);
    let pixels = &frame.bgra_pixels;
    let max_fx = (frame.width - 1) as i64;
    let max_fy = (frame.height - 1) as i64;

    let mut raw = vec![0u8; (gw as usize).saturating_mul(gh as usize)];
    let mut min_val = u8::MAX;
    let mut max_val = u8::MIN;

    for dy in 0..gh {
        let sy = (rect.y as i64 - pad_y + (i64::from(dy) * h_total) / i64::from(gh))
            .clamp(0, max_fy) as usize;
        let row_start = sy.saturating_mul(stride);
        let dst_row = (dy as usize).saturating_mul(gw as usize);
        if let Some(row) = pixels.get(row_start..row_start + stride) {
            for dx in 0..gw {
                let sx = (rect.x as i64 - pad_x + (i64::from(dx) * w_total) / i64::from(gw))
                    .clamp(0, max_fx) as usize;
                let off = sx.saturating_mul(4);
                // Yellow-chroma intensity (`min(R, G) - B`) isolates the bright yellow Haste
                // lightning strokes while suppressing white stack-badge digits and non-yellow UI.
                let val = if off + 4 <= row.len() {
                    row[off + 2].min(row[off + 1]).saturating_sub(row[off])
                } else {
                    0
                };
                min_val = min_val.min(val);
                max_val = max_val.max(val);
                raw[dst_row + (dx as usize)] = val;
            }
        }
    }

    let contrast = max_val.saturating_sub(min_val);
    GrayImage::from_raw(gw, gh, raw).map(|img| (img, contrast))
}

/// Evaluates `imageproc::template_matching::match_template` (`CrossCorrelationNormalized`) and
/// confirms the peak candidate via single-pass zero-mean ZNCC with zero heap allocations.
fn best_template_ccn_zncc<const N: usize>(
    search: &GrayImage,
    template: &[u8; N],
    dim: u32,
) -> (f32, u32, u32) {
    let dim_usize = dim as usize;
    if dim_usize * dim_usize != N || search.width() < dim || search.height() < dim {
        return (0.0, 0, 0);
    }

    let Some(template_img) = GrayImage::from_raw(dim, dim, template.to_vec()) else {
        return (0.0, 0, 0);
    };

    let response = match_template(
        search,
        &template_img,
        MatchTemplateMethod::CrossCorrelationNormalized,
    );

    // Keep top 2 CCN peaks (tiny 3x3 search space) so ZNCC executes at most twice per template.
    let mut top = [(0.0f32, 0u32, 0u32); 2];
    for (ox, oy, px) in response.enumerate_pixels() {
        let ccn = px.0[0];
        if !ccn.is_finite() || ccn <= 0.0 {
            continue;
        }
        if ccn > top[0].0 {
            top[1] = top[0];
            top[0] = (ccn, ox, oy);
        } else if ccn > top[1].0 {
            top[1] = (ccn, ox, oy);
        }
    }

    if top[0].0 <= 0.0 {
        return (0.0, 0, 0);
    }

    let mut t_mean = 0.0f32;
    for &v in template {
        t_mean += f32::from(v);
    }
    t_mean /= N as f32;

    let mut t_centered = [0.0f32; N];
    let mut t_sq = 0.0f32;
    for i in 0..N {
        let d = f32::from(template[i]) - t_mean;
        t_centered[i] = d;
        t_sq += d * d;
    }
    let t_norm = t_sq.sqrt();
    if t_norm <= f32::EPSILON {
        return (0.0, 0, 0);
    }

    let raw = search.as_raw();
    let img_w = search.width() as usize;
    let inv_n = 1.0f32 / (N as f32);

    let mut best_score = 0.0f32;
    let mut best_ox = 0u32;
    let mut best_oy = 0u32;

    for &(ccn, ox, oy) in &top {
        if ccn <= best_score {
            break;
        }
        // Single-pass ZNCC: since sum(t_centered) == 0, dot(x - mean, t_centered) == dot(x, t_centered)
        // and sum((x - mean)^2) == sum(x^2) - (sum(x))^2 / N.
        let mut sum_x = 0.0f32;
        let mut sum_x2 = 0.0f32;
        let mut dot = 0.0f32;
        for dy in 0..dim_usize {
            let row_start = (oy as usize + dy) * img_w + (ox as usize);
            let t_row = dy * dim_usize;
            for dx in 0..dim_usize {
                let x = f32::from(raw[row_start + dx]);
                sum_x += x;
                sum_x2 += x * x;
                dot += x * t_centered[t_row + dx];
            }
        }
        let var_sum = (sum_x2 - sum_x * sum_x * inv_n).max(0.0);
        let p_norm = var_sum.sqrt();
        if p_norm <= 1e-3 {
            continue;
        }
        let zncc = dot / (p_norm * t_norm);
        if !zncc.is_finite() {
            continue;
        }
        let combined = ccn.min(zncc).clamp(-1.0, 1.0);
        if combined > best_score {
            best_score = combined;
            best_ox = ox;
            best_oy = oy;
        }
    }

    (best_score.clamp(0.0, 1.0), best_ox, best_oy)
}

fn find_yellow_candidate_xs(
    frame: &FrameBuffer,
    roi: PixelRect,
    slot_size: u32,
    yellow_range: HueRange,
    min_sat: f32,
    min_val: f32,
) -> Vec<u32> {
    let step = (slot_size / 8).clamp(2, 8);
    let cols = ((roi.width.saturating_add(step - 1)) / step) as usize;
    if cols == 0 {
        return Vec::new();
    }

    let stride = (frame.width as usize).saturating_mul(4);
    let pixels = &frame.bgra_pixels;
    let min_v_u8 = (min_val.clamp(0.0, 1.0) * 255.0).floor() as u8;
    let min_sat_pct = (min_sat.clamp(0.0, 1.0) * 100.0).floor() as u32;

    let mut col_yellow_hits = vec![0u16; cols];
    let mut rows_sampled = 0u16;
    let mut total_yellow = 0u32;
    let mut total_samples = 0u32;
    let mut min_luma = u8::MAX;
    let mut max_luma = u8::MIN;

    let mut y = roi.y;
    while y < roi.bottom() {
        rows_sampled = rows_sampled.saturating_add(1);
        let row_base = (y as usize).saturating_mul(stride);
        let mut c = 0usize;
        let mut x = roi.x;
        while x < roi.right() && c < cols {
            let idx = row_base.saturating_add((x as usize).saturating_mul(4));
            if let Some(px) = pixels.get(idx..idx + 4) {
                total_samples = total_samples.saturating_add(1);
                let (b, g, r) = (px[0], px[1], px[2]);
                let luma = bgr_to_luma(b, g, r);
                min_luma = min_luma.min(luma);
                max_luma = max_luma.max(luma);

                // Fast integer pre-gate for bright yellow before float HSV conversion (D-07).
                let max = r.max(g).max(b);
                if max >= min_v_u8 && r > b && g > b {
                    let min = r.min(g).min(b);
                    if u32::from(max - min) * 100 >= u32::from(max) * min_sat_pct {
                        let hsv = bgr_to_hsv(b, g, r);
                        if hsv.s >= min_sat
                            && hsv.v >= min_val
                            && hue_in_range(hsv.h, yellow_range)
                        {
                            col_yellow_hits[c] = col_yellow_hits[c].saturating_add(1);
                            total_yellow = total_yellow.saturating_add(1);
                        }
                    }
                }
            }
            c += 1;
            x = x.saturating_add(step);
        }
        y = y.saturating_add(step);
    }

    // Fast rejection: empty strip, non-Haste buffs, or solid flat yellow screen.
    if total_samples == 0
        || total_yellow == 0
        || max_luma.saturating_sub(min_luma) < 28
        || (total_yellow as f32 / total_samples as f32) > 0.82
    {
        return Vec::new();
    }

    let max_x = roi.right().saturating_sub(slot_size);
    let bolt_inset = ((slot_size as f32) * 0.125).round() as u32;
    let slot_cols = ((slot_size / step) as usize).max(1);
    let max_gap_cols = (slot_cols / 3).max(1);
    let mut candidates = Vec::with_capacity(4);

    let mut c = 0usize;
    while c < cols {
        if col_yellow_hits[c] == 0 {
            c += 1;
            continue;
        }
        let run_start = c;
        let mut run_end = c;
        let mut gap = 0usize;
        let mut run_hits = 0u32;
        while c < cols {
            if col_yellow_hits[c] > 0 {
                run_hits = run_hits.saturating_add(u32::from(col_yellow_hits[c]));
                run_end = c;
                gap = 0;
            } else {
                gap += 1;
                if gap > max_gap_cols {
                    break;
                }
            }
            c += 1;
        }

        let slot_total = (slot_cols as u32).saturating_mul(u32::from(rows_sampled)).max(1);
        let ratio = run_hits as f32 / slot_total as f32;
        if (0.05..=0.82).contains(&ratio) {
            let start_px = roi.x.saturating_add((run_start as u32).saturating_mul(step));
            let aligned_x = start_px.saturating_sub(bolt_inset).clamp(roi.x, max_x);
            if !candidates.contains(&aligned_x) {
                candidates.push(aligned_x);
            }
            // If a yellow run spans multiple slots wide, also inspect its right edge.
            let run_w_cols = run_end.saturating_sub(run_start) + 1;
            if run_w_cols > slot_cols {
                let mid_px = roi
                    .x
                    .saturating_add(((run_start + slot_cols) as u32).saturating_mul(step));
                let mid_aligned = mid_px.saturating_sub(bolt_inset).clamp(roi.x, max_x);
                if !candidates.contains(&mid_aligned) {
                    candidates.push(mid_aligned);
                }
            }
        }
    }

    candidates
}

fn evaluate_haste_icon_slot(frame: &FrameBuffer, slot: PixelRect) -> (f32, PixelRect) {
    // Pad by 1/16 of slot_size on each side so resizing to 18x18 preserves exact 1:1 scale
    // against the 16x16 template while granting +-1/16 translation slack.
    let pad_x = i64::from((slot.width / ICON_TEMPLATE_DIM).max(1));
    let pad_y = i64::from((slot.height / ICON_TEMPLATE_DIM).max(1));
    let Some((gray, contrast)) = extract_padded_yellow_gray(frame, slot, pad_x, pad_y) else {
        return (0.0, slot);
    };
    if contrast < 28 {
        return (0.0, slot);
    }

    let resized = resize(&gray, ICON_SEARCH_DIM, ICON_SEARCH_DIM, FilterType::Triangle);
    let (score, ox, oy) =
        best_template_ccn_zncc(&resized, &HASTE_ICON_TEMPLATE_16X16, ICON_TEMPLATE_DIM);

    // ox == 1, oy == 1 corresponds to zero shift; map +-1 offset back to exact frame pixels.
    let shift_x = (i64::from(ox) - 1) * pad_x;
    let shift_y = (i64::from(oy) - 1) * pad_y;
    let refined_x = (slot.x as i64 + shift_x)
        .clamp(0, frame.width.saturating_sub(slot.width) as i64) as u32;
    let refined_y = (slot.y as i64 + shift_y)
        .clamp(0, frame.height.saturating_sub(slot.height) as i64) as u32;

    let refined = PixelRect {
        x: refined_x,
        y: refined_y,
        width: slot.width,
        height: slot.height,
    }
    .clamp_to(frame.width, frame.height);

    (score, refined)
}

fn classify_stack_badge(
    frame: &FrameBuffer,
    winning_slot: PixelRect,
    digit_min_ncc: f32,
) -> (u8, f32) {
    let bx = winning_slot
        .x
        .saturating_add(((winning_slot.width as f32) * 0.44).round() as u32);
    let by = winning_slot
        .y
        .saturating_add(((winning_slot.height as f32) * 0.46).round() as u32);
    let br = winning_slot
        .x
        .saturating_add(((winning_slot.width as f32) * 0.98).round() as u32);
    let bb = winning_slot
        .y
        .saturating_add(((winning_slot.height as f32) * 0.98).round() as u32);

    let badge_rect = PixelRect {
        x: bx,
        y: by,
        width: br.saturating_sub(bx),
        height: bb.saturating_sub(by),
    }
    .clamp_to(frame.width, frame.height);

    let Some((gray, contrast)) = extract_gray_roi_compact(frame, badge_rect, 20) else {
        return (1, 0.0);
    };

    // Bare Haste icon with no rendered stack badge has flat dark bottom-right pixels -> 1 stack.
    if contrast < 24 {
        return (1, 0.0);
    }

    // Resize the badge crop to exact 10x10 template scale and embed inside a 12x12 dark-padded
    // search canvas so match_template preserves 1:1 glyph scale with +-1 px translation slack.
    let badge_10 = resize(
        &gray,
        DIGIT_TEMPLATE_DIM,
        DIGIT_TEMPLATE_DIM,
        FilterType::Triangle,
    );
    let mut padded =
        GrayImage::from_pixel(DIGIT_SEARCH_DIM, DIGIT_SEARCH_DIM, image::Luma([24u8]));
    for y in 0..DIGIT_TEMPLATE_DIM {
        for x in 0..DIGIT_TEMPLATE_DIM {
            padded.put_pixel(x + 1, y + 1, *badge_10.get_pixel(x, y));
        }
    }

    let mut best_stack = 1u8;
    let mut best_score = 0.0f32;

    for (idx, template) in STACK_BADGE_TEMPLATES_10X10.iter().enumerate() {
        let (score, _, _) = best_template_ccn_zncc(&padded, template, DIGIT_TEMPLATE_DIM);
        if score.is_finite() && score > best_score {
            best_score = score;
            best_stack = (idx as u8).saturating_add(1);
        }
    }

    if best_score >= digit_min_ncc {
        (best_stack, best_score)
    } else {
        (1, best_score)
    }
}

/// Scans [`RoiId::BuffStrip`] using yellow-bright HSV pre-filtering, `16x16` Haste
/// lightning icon NCC, and `10x10` stack-badge bitmap NCC with strictly zero OCR.
pub fn detect_haste_stacks(
    frame: &FrameBuffer,
    profile: &VisionProfile,
    mapper: &ViewportMapper<'_>,
    anchors: &HudAnchors,
) -> HasteDetectionResult {
    let roi = mapper
        .resolve_roi(frame, anchors, RoiId::BuffStrip)
        .clamp_to(frame.width, frame.height);
    if roi.width < ICON_TEMPLATE_DIM || roi.height < 12 {
        return HasteDetectionResult::default();
    }

    let ht = &profile.thresholds.haste;
    let yellow_range = HueRange {
        min_deg: ht.yellow_hue_min_deg,
        max_deg: ht.yellow_hue_max_deg,
    };

    let slot_size = roi.height.clamp(ICON_TEMPLATE_DIM, roi.width);
    let candidate_xs = find_yellow_candidate_xs(
        frame,
        roi,
        slot_size,
        yellow_range,
        ht.yellow_min_saturation,
        ht.yellow_min_value,
    );
    if candidate_xs.is_empty() {
        return HasteDetectionResult::default();
    }

    let mut best_icon_ncc = 0.0f32;
    let mut best_slot = PixelRect::default();

    for slot_x in candidate_xs {
        let test_rect = PixelRect {
            x: slot_x,
            y: roi.y,
            width: slot_size,
            height: slot_size,
        };
        let (score, refined_rect) = evaluate_haste_icon_slot(frame, test_rect);
        if score.is_finite() && score > best_icon_ncc {
            best_icon_ncc = score;
            best_slot = refined_rect;
        }
    }

    if best_icon_ncc < ht.icon_min_ncc || best_slot.is_empty() {
        return HasteDetectionResult::default();
    }

    let (haste_stacks, digit_ncc) = classify_stack_badge(frame, best_slot, ht.digit_min_ncc);

    let base_confidence = if digit_ncc >= ht.digit_min_ncc {
        (0.50 * best_icon_ncc + 0.50 * digit_ncc).clamp(0.0, 1.0)
    } else {
        best_icon_ncc.clamp(0.0, 1.0)
    };

    let has_primary_anchor = anchors.topbar.is_some() || anchors.pollen_bar.is_some();
    let confidence = if has_primary_anchor {
        base_confidence
    } else {
        (base_confidence * profile.anchor_loss_confidence_scale).clamp(0.0, 1.0)
    };

    HasteDetectionResult {
        haste_stacks,
        confidence,
        icon_ncc: best_icon_ncc,
        digit_ncc,
    }
}

#[cfg(test)]
mod tests {
    use prism_ports::FrameBuffer;

    use super::*;
    use crate::PixelRect;
    use crate::profile::{RoiId, VisionProfile};

    fn make_solid_frame(width: u32, height: u32, dpi_scale: f32, bgra: [u8; 4]) -> FrameBuffer {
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
            captured_at_ms: 4_000,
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

    fn draw_haste_tile(
        frame: &mut FrameBuffer,
        rect: PixelRect,
        stacks: Option<u8>,
        night: bool,
    ) {
        let clamped = rect.clamp_to(frame.width, frame.height);
        if clamped.is_empty() {
            return;
        }
        let tile_bg: [u8; 4] = if night {
            [24, 24, 30, 255]
        } else {
            [30, 30, 36, 255]
        };
        let bolt_fg: [u8; 4] = if night {
            [18, 200, 232, 255]
        } else {
            [22, 232, 252, 255]
        };

        for dy in 0..clamped.height {
            let ty = ((dy as usize) * 16 / (clamped.height as usize)).min(15);
            for dx in 0..clamped.width {
                let tx = ((dx as usize) * 16 / (clamped.width as usize)).min(15);
                let is_fg = HASTE_ICON_TEMPLATE_16X16[ty * 16 + tx] > 128;
                let px = if is_fg { bolt_fg } else { tile_bg };
                let idx = (((clamped.y + dy) as usize) * (frame.width as usize)
                    + ((clamped.x + dx) as usize))
                    * 4;
                frame.bgra_pixels[idx..idx + 4].copy_from_slice(&px);
            }
        }

        if let Some(count) = stacks
            && (1..=10).contains(&count)
        {
            let badge_x = clamped.x + ((clamped.width as f32) * 0.44).round() as u32;
            let badge_y = clamped.y + ((clamped.height as f32) * 0.46).round() as u32;
            let badge_r = clamped.x + ((clamped.width as f32) * 0.98).round() as u32;
            let badge_b = clamped.y + ((clamped.height as f32) * 0.98).round() as u32;
            let badge = PixelRect {
                x: badge_x,
                y: badge_y,
                width: badge_r.saturating_sub(badge_x).max(1),
                height: badge_b.saturating_sub(badge_y).max(1),
            }
            .clamp_to(frame.width, frame.height);

            let template = &STACK_BADGE_TEMPLATES_10X10[usize::from(count - 1)];
            let badge_bg = [22u8, 22, 26, 255];
            let badge_fg = [246u8, 246, 246, 255];
            for dy in 0..badge.height {
                let ty = ((dy as usize) * 10 / (badge.height as usize)).min(9);
                for dx in 0..badge.width {
                    let tx = ((dx as usize) * 10 / (badge.width as usize)).min(9);
                    let px = if template[ty * 10 + tx] > 128 {
                        badge_fg
                    } else {
                        badge_bg
                    };
                    let idx = (((badge.y + dy) as usize) * (frame.width as usize)
                        + ((badge.x + dx) as usize))
                        * 4;
                    frame.bgra_pixels[idx..idx + 4].copy_from_slice(&px);
                }
            }
        }
    }

    fn draw_non_haste_buff_tile(frame: &mut FrameBuffer, rect: PixelRect, accent: [u8; 4]) {
        fill_rect(frame, rect, [28, 28, 34, 255]);
        let inset = (rect.width / 5).max(2);
        fill_rect(
            frame,
            PixelRect {
                x: rect.x + inset,
                y: rect.y + inset,
                width: rect.width.saturating_sub(inset * 2),
                height: rect.height.saturating_sub(inset * 2),
            },
            accent,
        );
    }

    #[test]
    fn detects_haste_stacks_1_to_10_and_bare_tile_across_dpi_slots_and_day_night() {
        let profile = VisionProfile::embedded_default().unwrap();
        let mapper = ViewportMapper::new(&profile);

        let configs = [
            (1920u32, 1080u32, 1.0f32),
            (2560, 1440, 1.5),
            (1280, 720, 1.0),
        ];
        let skies = [
            ("day", false, [235u8, 195, 130, 255]),
            ("night", true, [68u8, 34, 24, 255]),
        ];

        let anchors_present = HudAnchors {
            topbar: Some(PixelRect {
                x: 0,
                y: 0,
                width: 1920,
                height: 36,
            }),
            ..HudAnchors::default()
        };

        for (w, h, dpi) in configs {
            let strip = mapper.resolve_proportional_roi(w, h, dpi, RoiId::BuffStrip);
            let slot_size = strip.height.clamp(16, strip.width);
            let gap = (slot_size / 8).max(4);

            for (lighting, night, sky) in skies {
                let mut frame = make_solid_frame(w, h, dpi, sky);
                for (slot_idx, badge, expected) in [
                    (0u32, None, 1u8),
                    (0, Some(1), 1),
                    (1, Some(2), 2),
                    (2, Some(3), 3),
                    (3, Some(4), 4),
                    (2, Some(5), 5),
                    (0, Some(6), 6),
                    (1, Some(7), 7),
                    (2, Some(8), 8),
                    (1, Some(9), 9),
                    (3, Some(10), 10),
                ] {
                    fill_rect(&mut frame, strip, sky);
                    for idx in 0..4u32 {
                        let x = strip.x + idx * (slot_size + gap);
                        let tile_rect = PixelRect {
                            x,
                            y: strip.y,
                            width: slot_size,
                            height: slot_size,
                        };
                        if idx == slot_idx {
                            draw_haste_tile(&mut frame, tile_rect, badge, night);
                        } else {
                            let color = match idx % 3 {
                                0 => [235, 130, 45, 255],
                                1 => [55, 65, 235, 255],
                                _ => [75, 215, 70, 255],
                            };
                            draw_non_haste_buff_tile(&mut frame, tile_rect, color);
                        }
                    }

                    let res = detect_haste_stacks(&frame, &profile, &mapper, &anchors_present);
                    assert_eq!(
                        res.haste_stacks, expected,
                        "expected haste_stacks={expected} at {w}x{h}@{dpi} ({lighting}, slot={slot_idx}, badge={badge:?}), got {res:?}"
                    );
                    assert!(
                        res.icon_ncc >= profile.thresholds.haste.icon_min_ncc,
                        "expected icon_ncc >= {}, got {}",
                        profile.thresholds.haste.icon_min_ncc,
                        res.icon_ncc
                    );
                    assert!(
                        res.confidence >= 0.75,
                        "expected confidence >= 0.75, got {res:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn rejects_non_haste_buffs_uniform_screens_1x1_and_scales_confidence_on_anchor_loss() {
        let profile = VisionProfile::embedded_default().unwrap();
        let mapper = ViewportMapper::new(&profile);
        let anchors_present = HudAnchors {
            topbar: Some(PixelRect {
                x: 0,
                y: 0,
                width: 1920,
                height: 36,
            }),
            ..HudAnchors::default()
        };

        let empty_day = make_solid_frame(1920, 1080, 1.0, [235, 195, 130, 255]);
        let res_empty = detect_haste_stacks(&empty_day, &profile, &mapper, &anchors_present);
        assert_eq!(res_empty.haste_stacks, 0);
        assert_eq!(res_empty.icon_ncc, 0.0);
        assert_eq!(res_empty.confidence, 0.0);

        let mut non_haste = make_solid_frame(1920, 1080, 1.0, [235, 195, 130, 255]);
        let strip = mapper.resolve_proportional_roi(1920, 1080, 1.0, RoiId::BuffStrip);
        let slot_size = strip.height.clamp(16, strip.width);
        for (idx, color) in [
            [235u8, 120, 40, 255],
            [45, 55, 235, 255],
            [65, 215, 65, 255],
            [215, 70, 215, 255],
        ]
        .iter()
        .enumerate()
        {
            let rect = PixelRect {
                x: strip.x + (idx as u32) * (slot_size + 6),
                y: strip.y,
                width: slot_size,
                height: slot_size,
            };
            draw_non_haste_buff_tile(&mut non_haste, rect, *color);
        }
        let res_non_haste = detect_haste_stacks(&non_haste, &profile, &mapper, &anchors_present);
        assert_eq!(res_non_haste.haste_stacks, 0);
        assert_eq!(res_non_haste.icon_ncc, 0.0);
        assert_eq!(res_non_haste.confidence, 0.0);

        for bgra in [
            [0u8, 0, 0, 255],
            [255, 255, 255, 255],
            [20, 230, 250, 255],
        ] {
            let uniform = make_solid_frame(1920, 1080, 1.0, bgra);
            let res = detect_haste_stacks(&uniform, &profile, &mapper, &anchors_present);
            assert_eq!(res.haste_stacks, 0);
            assert_eq!(res.icon_ncc, 0.0);
            assert_eq!(res.confidence, 0.0);
        }

        let tiny = make_solid_frame(1, 1, 1.0, [20, 230, 250, 255]);
        let res_tiny = detect_haste_stacks(&tiny, &profile, &mapper, &HudAnchors::default());
        assert_eq!(res_tiny.haste_stacks, 0);
        assert_eq!(res_tiny.icon_ncc, 0.0);
        assert_eq!(res_tiny.confidence, 0.0);

        let mut with_haste = make_solid_frame(1920, 1080, 1.0, [235, 195, 130, 255]);
        draw_haste_tile(
            &mut with_haste,
            PixelRect {
                x: strip.x,
                y: strip.y,
                width: slot_size,
                height: slot_size,
            },
            Some(6),
            false,
        );
        let res_anchored = detect_haste_stacks(&with_haste, &profile, &mapper, &anchors_present);
        let res_unanchored =
            detect_haste_stacks(&with_haste, &profile, &mapper, &HudAnchors::default());
        assert_eq!(res_anchored.haste_stacks, 6);
        assert_eq!(res_unanchored.haste_stacks, 6);
        assert!(res_unanchored.confidence > 0.0);
        assert!(
            res_unanchored.confidence <= profile.anchor_loss_confidence_scale + 1e-6,
            "expected unanchored confidence <= {}, got {}",
            profile.anchor_loss_confidence_scale,
            res_unanchored.confidence
        );
        assert!(res_unanchored.confidence < res_anchored.confidence);
    }
}
