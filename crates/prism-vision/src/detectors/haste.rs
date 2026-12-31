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

fn extract_gray_roi(frame: &FrameBuffer, rect: PixelRect) -> Option<(GrayImage, u8)> {
    let clamped = rect.clamp_to(frame.width, frame.height);
    if clamped.is_empty() {
        return None;
    }

    let w = clamped.width as usize;
    let h = clamped.height as usize;
    let stride = (frame.width as usize).saturating_mul(4);
    let pixels = &frame.bgra_pixels;

    let mut raw = vec![0u8; w.saturating_mul(h)];
    let mut min_luma = u8::MAX;
    let mut max_luma = u8::MIN;

    for dy in 0..h {
        let sy = (clamped.y as usize).saturating_add(dy);
        let row_start = sy.saturating_mul(stride);
        let dst_row = dy.saturating_mul(w);
        if let Some(row) = pixels.get(row_start..row_start + stride) {
            for dx in 0..w {
                let sx = (clamped.x as usize).saturating_add(dx);
                let off = sx.saturating_mul(4);
                let luma = if off + 4 <= row.len() {
                    bgr_to_luma(row[off], row[off + 1], row[off + 2])
                } else {
                    0
                };
                min_luma = min_luma.min(luma);
                max_luma = max_luma.max(luma);
                raw[dst_row + dx] = luma;
            }
        }
    }

    let contrast = max_luma.saturating_sub(min_luma);
    GrayImage::from_raw(clamped.width, clamped.height, raw).map(|img| (img, contrast))
}

fn best_template_ccn_zncc(
    search: &GrayImage,
    template: &[u8],
    dim: u32,
) -> (f32, u32, u32) {
    let dim_usize = dim as usize;
    let n = dim_usize * dim_usize;
    if template.len() != n || search.width() < dim || search.height() < dim {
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

    let mut t_mean = 0.0f32;
    for &v in template {
        t_mean += f32::from(v);
    }
    t_mean /= n as f32;

    let mut t_centered = vec![0.0f32; n];
    let mut t_sq = 0.0f32;
    for (dst, &v) in t_centered.iter_mut().zip(template.iter()) {
        let d = f32::from(v) - t_mean;
        *dst = d;
        t_sq += d * d;
    }
    let t_norm = t_sq.sqrt();
    if t_norm <= f32::EPSILON {
        return (0.0, 0, 0);
    }

    let raw = search.as_raw();
    let img_w = search.width() as usize;

    let mut best_score = 0.0f32;
    let mut best_ox = 0u32;
    let mut best_oy = 0u32;

    for (ox, oy, px) in response.enumerate_pixels() {
        let ccn = px.0[0];
        if !ccn.is_finite() || ccn <= best_score {
            continue;
        }

        let mut sum = 0.0f32;
        for dy in 0..dim_usize {
            let row_start = (oy as usize + dy) * img_w + (ox as usize);
            for dx in 0..dim_usize {
                sum += f32::from(raw[row_start + dx]);
            }
        }
        let p_mean = sum / (n as f32);

        let mut num = 0.0f32;
        let mut p_sq = 0.0f32;
        for dy in 0..dim_usize {
            let row_start = (oy as usize + dy) * img_w + (ox as usize);
            let t_row = dy * dim_usize;
            for dx in 0..dim_usize {
                let diff = f32::from(raw[row_start + dx]) - p_mean;
                num += diff * t_centered[t_row + dx];
                p_sq += diff * diff;
            }
        }
        let p_norm = p_sq.sqrt();
        if p_norm <= 1e-3 {
            continue;
        }
        let zncc = num / (p_norm * t_norm);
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

struct SlotPrefilter {
    passed: bool,
    min_yellow_x: u32,
}

fn prefilter_yellow_slot(
    frame: &FrameBuffer,
    slot: PixelRect,
    yellow_range: HueRange,
    min_sat: f32,
    min_val: f32,
) -> SlotPrefilter {
    let step = (slot.width / 12).clamp(1, 6);
    let stride = (frame.width as usize).saturating_mul(4);
    let pixels = &frame.bgra_pixels;

    let min_v_u8 = (min_val.clamp(0.0, 1.0) * 255.0).floor() as u8;
    let min_sat_pct = (min_sat.clamp(0.0, 1.0) * 100.0).floor() as u32;

    let mut total = 0u32;
    let mut yellow_hits = 0u32;
    let mut min_luma = u8::MAX;
    let mut max_luma = u8::MIN;
    let mut min_yellow_x = u32::MAX;

    let mut y = slot.y;
    while y < slot.bottom() {
        let row_base = (y as usize).saturating_mul(stride);
        let mut x = slot.x;
        while x < slot.right() {
            let idx = row_base.saturating_add((x as usize).saturating_mul(4));
            if let Some(px) = pixels.get(idx..idx + 4) {
                total = total.saturating_add(1);
                let (b, g, r) = (px[0], px[1], px[2]);
                let luma = bgr_to_luma(b, g, r);
                min_luma = min_luma.min(luma);
                max_luma = max_luma.max(luma);

                // Fast integer pre-gate for bright yellow before calling float HSV conversion (D-07).
                let max = r.max(g).max(b);
                if max >= min_v_u8 && r > b && g > b {
                    let min = r.min(g).min(b);
                    if u32::from(max - min) * 100 >= u32::from(max) * min_sat_pct {
                        let hsv = bgr_to_hsv(b, g, r);
                        if hsv.s >= min_sat
                            && hsv.v >= min_val
                            && hue_in_range(hsv.h, yellow_range)
                        {
                            yellow_hits = yellow_hits.saturating_add(1);
                            min_yellow_x = min_yellow_x.min(x);
                        }
                    }
                }
            }
            x = x.saturating_add(step);
        }
        y = y.saturating_add(step);
    }

    if total == 0 || max_luma.saturating_sub(min_luma) < 28 {
        return SlotPrefilter {
            passed: false,
            min_yellow_x: slot.x,
        };
    }

    let yellow_ratio = yellow_hits as f32 / total as f32;
    SlotPrefilter {
        passed: (0.05..=0.82).contains(&yellow_ratio),
        min_yellow_x: if min_yellow_x == u32::MAX {
            slot.x
        } else {
            min_yellow_x
        },
    }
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

    let w = w_total as u32;
    let h = h_total as u32;
    let stride = (frame.width as usize).saturating_mul(4);
    let pixels = &frame.bgra_pixels;
    let max_fx = (frame.width - 1) as i64;
    let max_fy = (frame.height - 1) as i64;

    let mut raw = vec![0u8; (w as usize).saturating_mul(h as usize)];
    let mut min_val = u8::MAX;
    let mut max_val = u8::MIN;

    for dy in 0..h {
        let sy = (rect.y as i64 - pad_y + i64::from(dy)).clamp(0, max_fy) as usize;
        let row_start = sy.saturating_mul(stride);
        let dst_row = (dy as usize).saturating_mul(w as usize);
        if let Some(row) = pixels.get(row_start..row_start + stride) {
            for dx in 0..w {
                let sx = (rect.x as i64 - pad_x + i64::from(dx)).clamp(0, max_fx) as usize;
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
    GrayImage::from_raw(w, h, raw).map(|img| (img, contrast))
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

    let Some((gray, contrast)) = extract_gray_roi(frame, badge_rect) else {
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
    let mut padded = GrayImage::from_pixel(DIGIT_SEARCH_DIM, DIGIT_SEARCH_DIM, image::Luma([24u8]));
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
    let max_x = roi.right().saturating_sub(slot_size);
    let stride_x = (slot_size / 2).max(4);

    let mut coarse_xs = Vec::with_capacity(((roi.width / stride_x) as usize).saturating_add(2));
    let mut cx = roi.x;
    while cx <= max_x {
        coarse_xs.push(cx);
        if cx == max_x {
            break;
        }
        cx = cx.saturating_add(stride_x).min(max_x);
    }

    let mut best_icon_ncc = 0.0f32;
    let mut best_slot = PixelRect::default();
    let mut evaluated_xs: Vec<u32> = Vec::with_capacity(8);

    for slot_x in coarse_xs {
        let candidate = PixelRect {
            x: slot_x,
            y: roi.y,
            width: slot_size,
            height: slot_size,
        };
        let pre = prefilter_yellow_slot(
            frame,
            candidate,
            yellow_range,
            ht.yellow_min_saturation,
            ht.yellow_min_value,
        );
        if !pre.passed {
            continue;
        }

        // Estimate the exact tile left edge from the leftmost yellow lightning stroke (~12.5% inset)
        // so tiles at arbitrary slot indices and inter-slot gaps align cleanly within 1-2 px.
        let bolt_inset = ((slot_size as f32) * 0.125).round() as u32;
        let aligned_x = pre
            .min_yellow_x
            .saturating_sub(bolt_inset)
            .clamp(roi.x, max_x);

        for test_x in [slot_x, aligned_x] {
            if evaluated_xs.contains(&test_x) {
                continue;
            }
            evaluated_xs.push(test_x);

            let test_rect = PixelRect {
                x: test_x,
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
                    let mut frame = make_solid_frame(w, h, dpi, sky);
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
                                0 => [235, 130, 45, 255], // blue boost
                                1 => [55, 65, 235, 255],  // red boost
                                _ => [75, 215, 70, 255],  // focus green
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

        // 1. Empty buff strip
        let empty_day = make_solid_frame(1920, 1080, 1.0, [235, 195, 130, 255]);
        let res_empty = detect_haste_stacks(&empty_day, &profile, &mapper, &anchors_present);
        assert_eq!(res_empty.haste_stacks, 0);
        assert_eq!(res_empty.icon_ncc, 0.0);
        assert_eq!(res_empty.confidence, 0.0);

        // 2. Non-Haste blue/red/green buff tiles only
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

        // 3. Uniform solid black, white, and bright yellow screens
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

        // 4. Minimal 1x1 valid frame
        let tiny = make_solid_frame(1, 1, 1.0, [20, 230, 250, 255]);
        let res_tiny = detect_haste_stacks(&tiny, &profile, &mapper, &HudAnchors::default());
        assert_eq!(res_tiny.haste_stacks, 0);
        assert_eq!(res_tiny.icon_ncc, 0.0);
        assert_eq!(res_tiny.confidence, 0.0);

        // 5. Missing primary HUD anchors scale confidence down by <= anchor_loss_confidence_scale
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
