//! Scale-invariant `16x16` `[E]` keycap NCC + accent-hue [`HivePromptKind`] classifier and
//! contiguous HSV-cluster hive balloon detector with zero OCR (`D-07`, `D-09`, `D-10`, `T-02-13`).

use image::GrayImage;
use image::imageops::{FilterType, resize};
use imageproc::template_matching::{MatchTemplateMethod, match_template};
use prism_ports::FrameBuffer;

use crate::color::{bgr_to_hsv, hue_in_range};
use crate::profile::{HueRange, RoiId, VisionProfile};
use crate::viewport::ViewportMapper;
use crate::{HivePromptKind, HudAnchors, PixelRect};

/// Output of the non-OCR `[E]` hive interaction prompt classifier.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct HivePromptDetection {
    pub prompt: HivePromptKind,
    pub confidence: f32,
    pub keycap_ncc: f32,
}

/// Output of the Buoyant Bee hive balloon contiguous HSV-cluster detector.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct HiveBalloonDetection {
    pub present: bool,
    pub confidence: f32,
    pub cluster_area_frac: f32,
}

const KEYCAP_TEMPLATE_DIM: u32 = 16;

const fn build_keycap_e_template_16x16() -> [u8; 256] {
    let mut buf = [242u8; 256];
    let mut y = 0usize;
    while y < 16 {
        let mut x = 0usize;
        while x < 16 {
            let is_border = x == 0 || x == 15 || y == 0 || y == 15;
            let is_spine = (x == 4 || x == 5) && y >= 3 && y <= 12;
            let is_top = (y == 3 || y == 4) && x >= 4 && x <= 11;
            let is_mid = (y == 7 || y == 8) && x >= 4 && x <= 10;
            let is_bot = (y == 11 || y == 12) && x >= 4 && x <= 11;

            if is_border {
                buf[y * 16 + x] = 28;
            } else if is_spine || is_top || is_mid || is_bot {
                buf[y * 16 + x] = 24;
            }
            x += 1;
        }
        y += 1;
    }
    buf
}

/// Canonical `16x16` grayscale `[E]` keycap template (dark border, bright face, dark `'E'` strokes).
const KEYCAP_E_TEMPLATE_16X16: [u8; 256] = build_keycap_e_template_16x16();

fn patch_zncc_16x16(
    img: &GrayImage,
    ox: u32,
    oy: u32,
    template_centered: &[f32; 256],
    template_norm: f32,
) -> f32 {
    if template_norm <= f32::EPSILON {
        return 0.0;
    }

    let raw = img.as_raw();
    let img_w = img.width() as usize;
    let mut sum = 0.0f32;
    let mut patch = [0.0f32; 256];
    for dy in 0..16usize {
        let row_start = (oy as usize + dy) * img_w + (ox as usize);
        let p_off = dy * 16;
        for dx in 0..16usize {
            let v = f32::from(raw[row_start + dx]);
            patch[p_off + dx] = v;
            sum += v;
        }
    }
    let mean = sum / 256.0;

    let mut num = 0.0f32;
    let mut denom_sq = 0.0f32;
    for i in 0..256 {
        let diff = patch[i] - mean;
        num += diff * template_centered[i];
        denom_sq += diff * diff;
    }
    let patch_norm = denom_sq.sqrt();
    if patch_norm <= 1e-3 {
        return 0.0;
    }
    let score = num / (patch_norm * template_norm);
    if score.is_finite() {
        score.clamp(-1.0, 1.0)
    } else {
        0.0
    }
}

fn best_keycap_ncc_on_crop(
    crop: &GrayImage,
    template_img: &GrayImage,
    template_centered: &[f32; 256],
    template_norm: f32,
    min_ccn_gate: f32,
) -> f32 {
    if crop.width() < KEYCAP_TEMPLATE_DIM || crop.height() < KEYCAP_TEMPLATE_DIM {
        return 0.0;
    }
    let response = match_template(
        crop,
        template_img,
        MatchTemplateMethod::CrossCorrelationNormalized,
    );

    // Check only the top local CCN candidates with true zero-mean ZNCC to avoid per-pixel overhead
    // while rejecting uncentered-NCC false positives on uniform bright boxes (T-02-13).
    let mut candidates = [(0.0f32, 0u32, 0u32); 6];
    for (ox, oy, px) in response.enumerate_pixels() {
        let ccn = px.0[0];
        if !ccn.is_finite() || ccn < min_ccn_gate {
            continue;
        }
        if ccn > candidates[5].0 {
            candidates[5] = (ccn, ox, oy);
            let mut k = 5usize;
            while k > 0 && candidates[k].0 > candidates[k - 1].0 {
                candidates.swap(k, k - 1);
                k -= 1;
            }
        }
    }

    let mut best = 0.0f32;
    for &(ccn, ox, oy) in &candidates {
        if ccn < min_ccn_gate {
            break;
        }
        let zncc = patch_zncc_16x16(crop, ox, oy, template_centered, template_norm);
        let combined = ccn.min(zncc).clamp(-1.0, 1.0);
        if combined > best {
            best = combined;
        }
    }
    best
}

fn evaluate_keycap_ncc(frame: &FrameBuffer, roi: PixelRect, min_ncc: f32) -> f32 {
    let search_w = ((roi.width as f32) * 0.40)
        .round()
        .max(12.0)
        .min(roi.width as f32) as u32;
    let search_rect = PixelRect {
        x: roi.x,
        y: roi.y,
        width: search_w,
        height: roi.height,
    }
    .clamp_to(frame.width, frame.height);

    if search_rect.width < 8 || search_rect.height < 8 {
        return 0.0;
    }

    // Integer-stride downsample into a compact GrayImage (height ~20..39 px) via raw Vec<u8>
    // so 720p keeps full 1:1 stroke fidelity while 1080p..4K stay <= ~1,400 pixels (D-07).
    let ds = (search_rect.height / 20).max(1);
    let gw = (search_rect.width / ds).max(8);
    let gh = (search_rect.height / ds).max(8);
    let stride = (frame.width as usize).saturating_mul(4);
    let pixels = &frame.bgra_pixels;

    let mut raw_gray = vec![0u8; (gw as usize) * (gh as usize)];
    let mut min_luma = u8::MAX;
    let mut max_luma = u8::MIN;
    for dy in 0..gh {
        let sy = search_rect.y.saturating_add(dy.saturating_mul(ds));
        let row_start = (sy as usize).saturating_mul(stride);
        let dst_row = (dy as usize) * (gw as usize);
        if let Some(row) = pixels.get(row_start..row_start + stride) {
            for dx in 0..gw {
                let sx = search_rect.x.saturating_add(dx.saturating_mul(ds)) as usize;
                let off = sx * 4;
                let luma = if off + 4 <= row.len() {
                    ((299u32 * u32::from(row[off + 2])
                        + 587u32 * u32::from(row[off + 1])
                        + 114u32 * u32::from(row[off]))
                        / 1000) as u8
                } else {
                    0
                };
                min_luma = min_luma.min(luma);
                max_luma = max_luma.max(luma);
                raw_gray[dst_row + (dx as usize)] = luma;
            }
        }
    }

    // Flat-image guard: prevent uninformative/flat crops from spiking NCC (T-02-13).
    if max_luma.saturating_sub(min_luma) < 24 {
        return 0.0;
    }

    let Some(gray) = GrayImage::from_raw(gw, gh, raw_gray) else {
        return 0.0;
    };

    let Some(template_img) = GrayImage::from_raw(
        KEYCAP_TEMPLATE_DIM,
        KEYCAP_TEMPLATE_DIM,
        KEYCAP_E_TEMPLATE_16X16.to_vec(),
    ) else {
        return 0.0;
    };

    let mut template_mean = 0.0f32;
    for &v in &KEYCAP_E_TEMPLATE_16X16 {
        template_mean += f32::from(v);
    }
    template_mean /= 256.0;
    let mut template_centered = [0.0f32; 256];
    let mut template_sq = 0.0f32;
    for i in 0..256 {
        let d = f32::from(KEYCAP_E_TEMPLATE_16X16[i]) - template_mean;
        template_centered[i] = d;
        template_sq += d * d;
    }
    let template_norm = template_sq.sqrt();
    let gate = (min_ncc * 0.85).clamp(0.25, 0.95);

    let mut best_score = 0.0f32;
    // Try nominal 22 px height first, exiting immediately once a strong keycap match is confirmed.
    for target_h in [22u32, 18u32, 26u32] {
        let target_w = ((gw as f32) * (target_h as f32) / (gh as f32))
            .round()
            .clamp(KEYCAP_TEMPLATE_DIM as f32, 80.0) as u32;
        let resized = resize(&gray, target_w, target_h, FilterType::Triangle);

        let direct = best_keycap_ncc_on_crop(
            &resized,
            &template_img,
            &template_centered,
            template_norm,
            gate,
        );
        best_score = best_score.max(direct);
        if best_score >= min_ncc {
            break;
        }

        let mut inverted = resized;
        for px in inverted.pixels_mut() {
            px.0[0] = 255u8.saturating_sub(px.0[0]);
        }
        let inv = best_keycap_ncc_on_crop(
            &inverted,
            &template_img,
            &template_centered,
            template_norm,
            gate,
        );
        best_score = best_score.max(inv);
        if best_score >= min_ncc {
            break;
        }
    }

    best_score.clamp(0.0, 1.0)
}

/// Classifies [`HivePromptKind`] (`ClaimHive`, `MakeHoney`, `None`) using scale-invariant `[E]`
/// keycap template NCC plus green/amber banner accent signatures with zero OCR.
pub fn detect_hive_prompt(
    frame: &FrameBuffer,
    profile: &VisionProfile,
    mapper: &ViewportMapper<'_>,
    anchors: &HudAnchors,
) -> HivePromptDetection {
    let roi = mapper
        .resolve_roi(frame, anchors, RoiId::HivePrompt)
        .clamp_to(frame.width, frame.height);
    if roi.width < 12 || roi.height < 8 {
        return HivePromptDetection::default();
    }

    let ht = &profile.thresholds.hive;

    // Fast accent pre-check on the banner region to the right of the [E] keycap (25%..95% width).
    // Skipping NCC when no green/amber banner accent exists keeps non-prompt frames < 0.02 ms (D-07).
    let banner_x = roi.x.saturating_add(roi.width / 4);
    let banner_right = roi.x.saturating_add((roi.width.saturating_mul(95)) / 100);
    let banner = PixelRect {
        x: banner_x,
        y: roi.y,
        width: banner_right.saturating_sub(banner_x),
        height: roi.height,
    }
    .clamp_to(frame.width, frame.height);
    if banner.is_empty() {
        return HivePromptDetection::default();
    }

    let claim_range = HueRange {
        min_deg: ht.claim_hue_min_deg,
        max_deg: ht.claim_hue_max_deg,
    };
    let honey_range = HueRange {
        min_deg: ht.honey_hue_min_deg,
        max_deg: ht.honey_hue_max_deg,
    };

    let step_x = (banner.width / 24).clamp(1, 8);
    let step_y = (banner.height / 10).clamp(1, 6);
    let stride = (frame.width as usize).saturating_mul(4);
    let pixels = &frame.bgra_pixels;

    let mut total = 0u32;
    let mut claim_hits = 0u32;
    let mut honey_hits = 0u32;
    let mut y = banner.y;
    while y < banner.bottom() {
        let row_base = (y as usize).saturating_mul(stride);
        let mut x = banner.x;
        while x < banner.right() {
            let idx = row_base.saturating_add((x as usize).saturating_mul(4));
            if let Some(px) = pixels.get(idx..idx + 4) {
                total = total.saturating_add(1);
                let (b, g, r) = (px[0], px[1], px[2]);
                let max = r.max(g).max(b);
                let min = r.min(g).min(b);
                if max >= 64 && u32::from(max - min) * 100 >= u32::from(max) * 30 {
                    let hsv = bgr_to_hsv(b, g, r);
                    if hsv.s >= 0.30 && hsv.v >= 0.25 {
                        if hue_in_range(hsv.h, claim_range) {
                            claim_hits = claim_hits.saturating_add(1);
                        } else if hue_in_range(hsv.h, honey_range) {
                            honey_hits = honey_hits.saturating_add(1);
                        }
                    }
                }
            }
            x = x.saturating_add(step_x);
        }
        y = y.saturating_add(step_y);
    }

    let denom = total.max(1) as f32;
    let claim_ratio = claim_hits as f32 / denom;
    let honey_ratio = honey_hits as f32 / denom;
    let peak_accent = claim_ratio.max(honey_ratio);

    if peak_accent < 0.08 {
        return HivePromptDetection::default();
    }

    // Stage A: verify scale-invariant 16x16 [E] keycap badge via imageproc NCC + ZNCC (T-02-13).
    let keycap_ncc = evaluate_keycap_ncc(frame, roi, ht.prompt_keycap_min_ncc);
    if keycap_ncc < ht.prompt_keycap_min_ncc {
        return HivePromptDetection {
            prompt: HivePromptKind::None,
            confidence: 0.0,
            keycap_ncc,
        };
    }

    let prompt = if claim_ratio > honey_ratio {
        HivePromptKind::ClaimHive
    } else {
        HivePromptKind::MakeHoney
    };
    let accent_strength = (peak_accent / 0.45).clamp(0.0, 1.0);
    let base_confidence = (0.65 * keycap_ncc + 0.35 * accent_strength).clamp(0.0, 1.0);
    let confidence = if anchors.pollen_bar.is_some() {
        base_confidence
    } else {
        (base_confidence * profile.anchor_loss_confidence_scale).clamp(0.0, 1.0)
    };

    HivePromptDetection {
        prompt,
        confidence,
        keycap_ncc,
    }
}

fn is_balloon_canopy_hue(hue_deg: f32) -> bool {
    let pink_red = HueRange {
        min_deg: 300.0,
        max_deg: 25.0,
    };
    let gold = HueRange {
        min_deg: 35.0,
        max_deg: 65.0,
    };
    let cyan = HueRange {
        min_deg: 175.0,
        max_deg: 225.0,
    };
    hue_in_range(hue_deg, pink_red) || hue_in_range(hue_deg, gold) || hue_in_range(hue_deg, cyan)
}

/// Detects an active Buoyant Bee balloon canopy above the hive using adaptive-strided iterative
/// 4-connected BFS over high-saturation HSV cells.
pub fn detect_hive_balloon(
    frame: &FrameBuffer,
    profile: &VisionProfile,
    mapper: &ViewportMapper<'_>,
    anchors: &HudAnchors,
) -> HiveBalloonDetection {
    let roi = mapper
        .resolve_roi(frame, anchors, RoiId::HiveBalloon)
        .clamp_to(frame.width, frame.height);
    if roi.width < 8 || roi.height < 8 {
        return HiveBalloonDetection::default();
    }

    // Target ~48 cells along the longest axis so BFS stays <= ~1,400 cells across 720p..4K (D-07).
    let max_dim = roi.width.max(roi.height);
    let stride = (max_dim / 48).max(1);

    let cols = (roi.width.saturating_add(stride - 1) / stride) as usize;
    let rows = (roi.height.saturating_add(stride - 1) / stride) as usize;
    let total_cells = rows.saturating_mul(cols);
    if total_cells == 0 {
        return HiveBalloonDetection::default();
    }

    let ht = &profile.thresholds.hive;
    let min_v_u8 = (ht.balloon_min_value.clamp(0.0, 1.0) * 255.0).floor() as u8;
    let min_sat_pct = (ht.balloon_min_saturation.clamp(0.0, 1.0) * 100.0).floor() as u32;
    let row_stride = (frame.width as usize).saturating_mul(4);
    let pixels = &frame.bgra_pixels;

    let mut mask = vec![false; total_cells];
    let mut candidate_cells = 0usize;

    for r in 0..rows {
        let y = roi.y.saturating_add((r as u32).saturating_mul(stride));
        let row_base = (y as usize).saturating_mul(row_stride);
        let row_offset = r * cols;
        for c in 0..cols {
            let x = roi.x.saturating_add((c as u32).saturating_mul(stride));
            let idx = row_base.saturating_add((x as usize).saturating_mul(4));
            if let Some(px) = pixels.get(idx..idx + 4) {
                let (b, g, r_ch) = (px[0], px[1], px[2]);
                let max = r_ch.max(g).max(b);
                if max < min_v_u8 {
                    continue;
                }
                let min = r_ch.min(g).min(b);
                if u32::from(max - min) * 100 < u32::from(max) * min_sat_pct {
                    continue;
                }
                let hsv = bgr_to_hsv(b, g, r_ch);
                if hsv.s >= ht.balloon_min_saturation
                    && hsv.v >= ht.balloon_min_value
                    && is_balloon_canopy_hue(hsv.h)
                {
                    mask[row_offset + c] = true;
                    candidate_cells += 1;
                }
            }
        }
    }

    // Fast path: if total candidate cells cannot even reach threshold, skip BFS.
    let min_cells = ((total_cells as f32) * ht.balloon_min_area_frac).ceil() as usize;
    if candidate_cells < min_cells.max(2) {
        return HiveBalloonDetection {
            present: false,
            confidence: 0.0,
            cluster_area_frac: 0.0,
        };
    }

    // Iterative 4-connected BFS (zero recursion, bounded pre-allocated buffers, T-02-12).
    let mut visited = vec![false; total_cells];
    let mut stack = Vec::with_capacity(candidate_cells.min(512));
    let mut largest_cluster = 0usize;

    for r in 0..rows {
        for c in 0..cols {
            let start_idx = r * cols + c;
            if !mask[start_idx] || visited[start_idx] {
                continue;
            }
            visited[start_idx] = true;
            stack.push((r, c));
            let mut size = 0usize;

            while let Some((cr, cc)) = stack.pop() {
                size += 1;
                if cr > 0 {
                    let ni = (cr - 1) * cols + cc;
                    if mask[ni] && !visited[ni] {
                        visited[ni] = true;
                        stack.push((cr - 1, cc));
                    }
                }
                if cr + 1 < rows {
                    let ni = (cr + 1) * cols + cc;
                    if mask[ni] && !visited[ni] {
                        visited[ni] = true;
                        stack.push((cr + 1, cc));
                    }
                }
                if cc > 0 {
                    let ni = cr * cols + (cc - 1);
                    if mask[ni] && !visited[ni] {
                        visited[ni] = true;
                        stack.push((cr, cc - 1));
                    }
                }
                if cc + 1 < cols {
                    let ni = cr * cols + (cc + 1);
                    if mask[ni] && !visited[ni] {
                        visited[ni] = true;
                        stack.push((cr, cc + 1));
                    }
                }
            }

            if size > largest_cluster {
                largest_cluster = size;
            }
        }
    }

    let cluster_area_frac = largest_cluster as f32 / total_cells as f32;
    let present = cluster_area_frac >= ht.balloon_min_area_frac;
    if !present {
        return HiveBalloonDetection {
            present: false,
            confidence: 0.0,
            cluster_area_frac,
        };
    }

    let base_confidence =
        (cluster_area_frac / (ht.balloon_min_area_frac * 2.5).max(0.01)).clamp(0.60, 1.0);
    let has_primary_anchor = anchors.topbar.is_some() || anchors.pollen_bar.is_some();
    let confidence = if has_primary_anchor {
        base_confidence
    } else {
        (base_confidence * profile.anchor_loss_confidence_scale).clamp(0.0, 1.0)
    };

    HiveBalloonDetection {
        present: true,
        confidence,
        cluster_area_frac,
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
        let mut pixels = vec![0u8; byte_len];
        let mut tile = [0u8; 4096];
        for chunk in tile.as_chunks_mut::<4>().0 {
            *chunk = bgra;
        }
        let mut offset = 0usize;
        while offset < byte_len {
            let take = (byte_len - offset).min(tile.len());
            pixels[offset..offset + take].copy_from_slice(&tile[..take]);
            offset += take;
        }
        FrameBuffer {
            width,
            height,
            dpi_scale,
            captured_at_ms: 3_000,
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

    fn draw_hive_prompt(
        frame: &mut FrameBuffer,
        roi: PixelRect,
        accent_bgra: Option<[u8; 4]>,
        with_keycap: bool,
    ) {
        if let Some(bgra) = accent_bgra {
            fill_rect(frame, roi, bgra);
        }
        if with_keycap {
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
    }

    #[test]
    fn classifies_claim_hive_make_honey_and_none_across_dpi_and_rejects_false_prompts() {
        let profile = VisionProfile::embedded_default().unwrap();
        let mapper = ViewportMapper::new(&profile);

        let configs = [
            (1920u32, 1080u32, 1.0f32),
            (2560, 1440, 1.5),
            (3840, 2160, 1.5),
        ];
        let skies = [
            ("day", [235u8, 195, 130, 255]),
            ("night", [68u8, 34, 24, 255]),
        ];

        let claim_bgra = [85u8, 215, 60, 255];
        let honey_bgra = [28u8, 175, 245, 255];

        for (w, h, dpi) in configs {
            for (lighting, sky) in skies {
                let mut claim_frame = make_solid_frame(w, h, dpi, sky);
                let pb = mapper.resolve_proportional_roi(w, h, dpi, RoiId::PollenBar);
                let anchors = HudAnchors {
                    pollen_bar: Some(pb),
                    ..HudAnchors::default()
                };
                let prompt_roi = mapper.resolve_roi(&claim_frame, &anchors, RoiId::HivePrompt);
                draw_hive_prompt(&mut claim_frame, prompt_roi, Some(claim_bgra), true);

                let claim_res = detect_hive_prompt(&claim_frame, &profile, &mapper, &anchors);
                assert_eq!(
                    claim_res.prompt,
                    HivePromptKind::ClaimHive,
                    "expected ClaimHive at {w}x{h}@{dpi} ({lighting}), got {claim_res:?}"
                );
                assert!(
                    claim_res.keycap_ncc >= profile.thresholds.hive.prompt_keycap_min_ncc,
                    "expected keycap_ncc >= {}, got {}",
                    profile.thresholds.hive.prompt_keycap_min_ncc,
                    claim_res.keycap_ncc
                );
                assert!(claim_res.confidence >= 0.65);

                let mut honey_frame = make_solid_frame(w, h, dpi, sky);
                draw_hive_prompt(&mut honey_frame, prompt_roi, Some(honey_bgra), true);
                let honey_res = detect_hive_prompt(&honey_frame, &profile, &mapper, &anchors);
                assert_eq!(
                    honey_res.prompt,
                    HivePromptKind::MakeHoney,
                    "expected MakeHoney at {w}x{h}@{dpi} ({lighting}), got {honey_res:?}"
                );
                assert!(honey_res.keycap_ncc >= profile.thresholds.hive.prompt_keycap_min_ncc);
                assert!(honey_res.confidence >= 0.65);
            }
        }

        let mut green_scenery = make_solid_frame(1920, 1080, 1.0, [230, 190, 130, 255]);
        let prompt_roi = mapper.resolve_proportional_roi(1920, 1080, 1.0, RoiId::HivePrompt);
        draw_hive_prompt(&mut green_scenery, prompt_roi, Some(claim_bgra), false);
        assert_eq!(
            detect_hive_prompt(&green_scenery, &profile, &mapper, &HudAnchors::default()).prompt,
            HivePromptKind::None
        );

        let mut keycap_only = make_solid_frame(1920, 1080, 1.0, [230, 190, 130, 255]);
        draw_hive_prompt(&mut keycap_only, prompt_roi, None, true);
        assert_eq!(
            detect_hive_prompt(&keycap_only, &profile, &mapper, &HudAnchors::default()).prompt,
            HivePromptKind::None
        );

        for bgra in [[0, 0, 0, 255], [240, 240, 240, 255]] {
            let blank = make_solid_frame(1920, 1080, 1.0, bgra);
            let res = detect_hive_prompt(&blank, &profile, &mapper, &HudAnchors::default());
            assert_eq!(res.prompt, HivePromptKind::None);
            assert_eq!(res.confidence, 0.0);
        }
        let tiny = make_solid_frame(1, 1, 1.0, [85, 215, 60, 255]);
        assert_eq!(
            detect_hive_prompt(&tiny, &profile, &mapper, &HudAnchors::default()).prompt,
            HivePromptKind::None
        );
    }

    #[test]
    fn detects_contiguous_hive_balloon_under_day_night_and_rejects_scattered_noise() {
        let profile = VisionProfile::embedded_default().unwrap();
        let mapper = ViewportMapper::new(&profile);

        let canopy_colors = [
            ("pink", [185u8, 40, 245, 255]),
            ("cyan", [245u8, 220, 30, 255]),
            ("gold", [30u8, 205, 250, 255]),
        ];
        let skies = [
            ("day", [235u8, 195, 130, 255]),
            ("night", [68u8, 34, 24, 255]),
        ];

        for (lighting, sky) in skies {
            for (color_name, canopy) in canopy_colors {
                let mut frame = make_solid_frame(1920, 1080, 1.0, sky);
                let roi = mapper.resolve_proportional_roi(1920, 1080, 1.0, RoiId::HiveBalloon);
                let blob_w = (roi.width / 4).max(24);
                let blob_h = (roi.height / 3).max(24);
                fill_rect(
                    &mut frame,
                    PixelRect {
                        x: roi.x + (roi.width - blob_w) / 2,
                        y: roi.y + (roi.height - blob_h) / 2,
                        width: blob_w,
                        height: blob_h,
                    },
                    canopy,
                );
                let anchors = HudAnchors {
                    topbar: Some(mapper.resolve_proportional_roi(1920, 1080, 1.0, RoiId::Topbar)),
                    ..HudAnchors::default()
                };
                let res = detect_hive_balloon(&frame, &profile, &mapper, &anchors);
                assert!(
                    res.present,
                    "expected balloon present for {color_name} ({lighting}), got {res:?}"
                );
                assert!(
                    res.cluster_area_frac >= profile.thresholds.hive.balloon_min_area_frac,
                    "cluster_area_frac {} below threshold",
                    res.cluster_area_frac
                );
                assert!(res.confidence > 0.0);
            }
        }

        let mut sparkles = make_solid_frame(1920, 1080, 1.0, [68, 34, 24, 255]);
        let roi = mapper.resolve_proportional_roi(1920, 1080, 1.0, RoiId::HiveBalloon);
        let mut y = roi.y + 4;
        while y + 4 < roi.bottom() {
            let mut x = roi.x + 4;
            while x + 4 < roi.right() {
                fill_rect(
                    &mut sparkles,
                    PixelRect {
                        x,
                        y,
                        width: 1,
                        height: 1,
                    },
                    [185, 40, 245, 255],
                );
                x += 8;
            }
            y += 8;
        }
        let res_sparkles =
            detect_hive_balloon(&sparkles, &profile, &mapper, &HudAnchors::default());
        assert!(
            !res_sparkles.present,
            "scattered sparkles must not trigger hive_balloon_present, got {res_sparkles:?}"
        );

        let blank_night = make_solid_frame(1920, 1080, 1.0, [68, 34, 24, 255]);
        let res_blank =
            detect_hive_balloon(&blank_night, &profile, &mapper, &HudAnchors::default());
        assert!(!res_blank.present);
        assert_eq!(res_blank.confidence, 0.0);

        let tiny = make_solid_frame(1, 1, 1.0, [185, 40, 245, 255]);
        assert!(!detect_hive_balloon(&tiny, &profile, &mapper, &HudAnchors::default()).present);
    }
}
