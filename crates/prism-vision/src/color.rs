//! Fast zero-clone BGRA8 pixel, HSV, luminance, scanline profile, and dark-UI contrast helpers.

use image::{Rgb, RgbImage};
use prism_ports::FrameBuffer;

use crate::PixelRect;
use crate::profile::HueRange;

/// HSV color triplet (`h` in `0.0..360.0`, `s` and `v` in `0.0..=1.0`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hsv {
    pub h: f32,
    pub s: f32,
    pub v: f32,
}

/// Reads a single `[B, G, R, A]` pixel at `(x, y)` using checked arithmetic.
pub fn bgra_pixel_at(frame: &FrameBuffer, x: u32, y: u32) -> Option<[u8; 4]> {
    if x >= frame.width || y >= frame.height {
        return None;
    }
    let idx = (y as usize)
        .checked_mul(frame.width as usize)?
        .checked_add(x as usize)?
        .checked_mul(4)?;
    let slice = frame.bgra_pixels.get(idx..idx.checked_add(4)?)?;
    Some([slice[0], slice[1], slice[2], slice[3]])
}

/// Computes integer BT.601 luminance from `(B, G, R)`.
pub const fn bgr_to_luma(b: u8, g: u8, r: u8) -> u8 {
    ((299u32 * (r as u32) + 587u32 * (g as u32) + 114u32 * (b as u32)) / 1000) as u8
}

/// Computes integer BT.601 luminance from a `[B, G, R, A]` pixel.
pub const fn bgra_to_luma(px: [u8; 4]) -> u8 {
    bgr_to_luma(px[0], px[1], px[2])
}

/// Converts `(B, G, R)` channels to [`Hsv`].
pub fn bgr_to_hsv(b: u8, g: u8, r: u8) -> Hsv {
    let rf = f32::from(r) / 255.0;
    let gf = f32::from(g) / 255.0;
    let bf = f32::from(b) / 255.0;

    let max = rf.max(gf).max(bf);
    let min = rf.min(gf).min(bf);
    let delta = max - min;

    let h = if delta <= f32::EPSILON {
        0.0
    } else if (max - rf).abs() <= f32::EPSILON {
        60.0 * (((gf - bf) / delta).rem_euclid(6.0))
    } else if (max - gf).abs() <= f32::EPSILON {
        60.0 * (((bf - rf) / delta) + 2.0)
    } else {
        60.0 * (((rf - gf) / delta) + 4.0)
    };

    let s = if max <= f32::EPSILON {
        0.0
    } else {
        (delta / max).clamp(0.0, 1.0)
    };

    Hsv {
        h: h.rem_euclid(360.0),
        s,
        v: max.clamp(0.0, 1.0),
    }
}

/// Converts a `[B, G, R, A]` pixel to [`Hsv`].
pub fn bgra_to_hsv(px: [u8; 4]) -> Hsv {
    bgr_to_hsv(px[0], px[1], px[2])
}

/// Returns `true` if `hue_deg` falls within `range`, handling wrap-around ranges (`min > max`).
pub fn hue_in_range(hue_deg: f32, range: HueRange) -> bool {
    if !hue_deg.is_finite() || !range.min_deg.is_finite() || !range.max_deg.is_finite() {
        return false;
    }
    let h = hue_deg.rem_euclid(360.0);
    let min = range.min_deg.rem_euclid(360.0);
    let max = range.max_deg.rem_euclid(360.0);
    if range.min_deg <= range.max_deg {
        h >= range.min_deg && h <= range.max_deg
    } else {
        h >= min || h <= max
    }
}

/// Computes the mean luminance over the clamped ROI inside `frame`.
pub fn roi_mean_luma(frame: &FrameBuffer, roi: PixelRect) -> f32 {
    let clamped = roi.clamp_to(frame.width, frame.height);
    if clamped.is_empty() {
        return 0.0;
    }

    let mut sum = 0u64;
    let mut count = 0u64;
    for y in clamped.y..clamped.bottom() {
        for x in clamped.x..clamped.right() {
            if let Some(px) = bgra_pixel_at(frame, x, y) {
                sum = sum.saturating_add(u64::from(bgra_to_luma(px)));
                count = count.saturating_add(1);
            }
        }
    }

    if count == 0 {
        0.0
    } else {
        sum as f32 / count as f32
    }
}

/// Computes per-row mean luminance across the clamped ROI height.
pub fn roi_row_luma_profile(frame: &FrameBuffer, roi: PixelRect) -> Vec<f32> {
    let clamped = roi.clamp_to(frame.width, frame.height);
    if clamped.is_empty() {
        return Vec::new();
    }

    let mut profile = Vec::with_capacity(clamped.height as usize);
    for y in clamped.y..clamped.bottom() {
        let mut row_sum = 0u64;
        let mut row_count = 0u64;
        for x in clamped.x..clamped.right() {
            if let Some(px) = bgra_pixel_at(frame, x, y) {
                row_sum = row_sum.saturating_add(u64::from(bgra_to_luma(px)));
                row_count = row_count.saturating_add(1);
            }
        }
        let mean = if row_count == 0 {
            0.0
        } else {
            row_sum as f32 / row_count as f32
        };
        profile.push(mean);
    }

    profile
}

/// Converts only the clamped ROI inside `frame` from BGRA8 to an owned `RgbImage`.
pub fn crop_roi_to_rgb(frame: &FrameBuffer, roi: PixelRect) -> RgbImage {
    let clamped = roi.clamp_to(frame.width, frame.height);
    if clamped.is_empty() {
        return RgbImage::new(0, 0);
    }

    let mut out = RgbImage::new(clamped.width, clamped.height);
    for dy in 0..clamped.height {
        let sy = clamped.y.saturating_add(dy);
        for dx in 0..clamped.width {
            let sx = clamped.x.saturating_add(dx);
            if let Some([b, g, r, _a]) = bgra_pixel_at(frame, sx, sy) {
                out.put_pixel(dx, dy, Rgb([r, g, b]));
            }
        }
    }
    out
}

fn histogram_percentile(hist: &[usize; 256], total: usize, num: usize, den: usize) -> u8 {
    let target = (total.saturating_mul(num)) / den.max(1);
    let mut acc = 0usize;
    for (bin, &count) in hist.iter().enumerate() {
        acc = acc.saturating_add(count);
        if acc > target {
            return bin as u8;
        }
    }
    255
}

/// Normalizes game-UI luminance crops for OCR (`D-08`): inverts light-text-on-dark-background
/// crops (`median < 128`) and applies a 1st–95th percentile contrast stretch (with min/max
/// fallback for sparse text crops) into `0..=255`.
pub fn normalize_dark_ui_luma(luma: &[u8]) -> Vec<u8> {
    if luma.is_empty() {
        return Vec::new();
    }

    let mut raw_hist = [0usize; 256];
    for &p in luma {
        raw_hist[usize::from(p)] = raw_hist[usize::from(p)].saturating_add(1);
    }

    let median = histogram_percentile(&raw_hist, luma.len(), 1, 2);
    let invert = median < 128;

    let mut polarity_norm = Vec::with_capacity(luma.len());
    let mut norm_hist = [0usize; 256];
    for &p in luma {
        let v = if invert { 255u8.saturating_sub(p) } else { p };
        polarity_norm.push(v);
        norm_hist[usize::from(v)] = norm_hist[usize::from(v)].saturating_add(1);
    }

    let mut p_low = histogram_percentile(&norm_hist, polarity_norm.len(), 1, 100);
    let mut p_high = histogram_percentile(&norm_hist, polarity_norm.len(), 95, 100);

    if p_high <= p_low {
        p_low = norm_hist.iter().position(|&count| count > 0).unwrap_or(0) as u8;
        p_high = norm_hist
            .iter()
            .rposition(|&count| count > 0)
            .unwrap_or(255) as u8;
    }

    if p_high <= p_low {
        return polarity_norm;
    }

    let span = f32::from(p_high - p_low);
    for v in &mut polarity_norm {
        let clamped = (*v).clamp(p_low, p_high);
        let stretched = (f32::from(clamped - p_low) / span) * 255.0;
        *v = stretched.round().clamp(0.0, 255.0) as u8;
    }

    polarity_norm
}

#[cfg(test)]
mod tests {
    use prism_ports::FrameBuffer;

    use super::*;

    #[test]
    fn bgra_to_hsv_decodes_bgra_byte_order_accurately() {
        // Pure red in BGRA = [0, 0, 255, 255]
        let red = bgra_to_hsv([0, 0, 255, 255]);
        assert!(
            (red.h - 0.0).abs() < 0.5 && (red.s - 1.0).abs() < 1e-4 && (red.v - 1.0).abs() < 1e-4
        );

        // Pure green in BGRA = [0, 255, 0, 255]
        let green = bgra_to_hsv([0, 255, 0, 255]);
        assert!(
            (green.h - 120.0).abs() < 0.5
                && (green.s - 1.0).abs() < 1e-4
                && (green.v - 1.0).abs() < 1e-4
        );

        // Pure blue in BGRA = [255, 0, 0, 255]
        let blue = bgra_to_hsv([255, 0, 0, 255]);
        assert!(
            (blue.h - 240.0).abs() < 0.5
                && (blue.s - 1.0).abs() < 1e-4
                && (blue.v - 1.0).abs() < 1e-4
        );

        // Warm BSS amber pollen: R=245, G=165, B=30 -> BGRA = [30, 165, 245, 255]
        let amber = bgra_to_hsv([30, 165, 245, 255]);
        assert!(
            (20.0..=55.0).contains(&amber.h),
            "expected amber hue in 20..=55, got {}",
            amber.h
        );
        assert!(amber.s > 0.7 && amber.v > 0.9);
    }

    #[test]
    fn hue_in_range_supports_normal_and_wrap_around_red_intervals() {
        let amber = HueRange {
            min_deg: 20.0,
            max_deg: 60.0,
        };
        assert!(hue_in_range(35.0, amber));
        assert!(!hue_in_range(120.0, amber));

        let red_wrap = HueRange {
            min_deg: 340.0,
            max_deg: 20.0,
        };
        assert!(hue_in_range(350.0, red_wrap));
        assert!(hue_in_range(0.0, red_wrap));
        assert!(hue_in_range(15.0, red_wrap));
        assert!(!hue_in_range(180.0, red_wrap));
        assert!(!hue_in_range(f32::NAN, red_wrap));
    }

    #[test]
    fn roi_luma_profile_mean_and_crop_rgb_are_exact_and_deterministic() {
        // 2x2 frame: row 0 pure white [255,255,255,255], row 1 pure black [0,0,0,255]
        let mut pixels = Vec::with_capacity(16);
        pixels.extend_from_slice(&[255, 255, 255, 255]);
        pixels.extend_from_slice(&[255, 255, 255, 255]);
        pixels.extend_from_slice(&[0, 0, 0, 255]);
        pixels.extend_from_slice(&[0, 0, 0, 255]);

        let frame = FrameBuffer {
            width: 2,
            height: 2,
            dpi_scale: 1.0,
            captured_at_ms: 0,
            bgra_pixels: pixels,
        };
        let full = PixelRect {
            x: 0,
            y: 0,
            width: 2,
            height: 2,
        };

        assert_eq!(bgra_pixel_at(&frame, 0, 0), Some([255, 255, 255, 255]));
        assert_eq!(bgra_pixel_at(&frame, 1, 1), Some([0, 0, 0, 255]));
        assert_eq!(bgra_pixel_at(&frame, 2, 0), None);

        let profile = roi_row_luma_profile(&frame, full);
        assert_eq!(profile.len(), 2);
        assert!((profile[0] - 255.0).abs() < 0.01);
        assert!((profile[1] - 0.0).abs() < 0.01);
        assert!((roi_mean_luma(&frame, full) - 127.5).abs() < 0.01);

        let rgb = crop_roi_to_rgb(&frame, full);
        assert_eq!(rgb.dimensions(), (2, 2));
        assert_eq!(rgb.get_pixel(0, 0).0, [255, 255, 255]);
        assert_eq!(rgb.get_pixel(0, 1).0, [0, 0, 0]);
    }

    #[test]
    fn normalize_dark_ui_luma_inverts_dark_backgrounds_leaves_light_uninverted_and_stretches() {
        // Dark background (30) with bright white text (220): median is 30 (<128) -> invert + stretch
        let mut dark_crop = vec![30u8; 90];
        dark_crop.extend(std::iter::repeat_n(220u8, 10));
        let normalized_dark = normalize_dark_ui_luma(&dark_crop);
        assert_eq!(normalized_dark.len(), dark_crop.len());
        // Background becomes bright (near 255), text becomes dark (near 0)
        assert!(
            normalized_dark[0] >= 245,
            "expected inverted light background, got {}",
            normalized_dark[0]
        );
        assert!(
            normalized_dark[95] <= 10,
            "expected inverted dark text, got {}",
            normalized_dark[95]
        );

        // Light background (230) with dark text (40): median is 230 (>=128) -> no inversion, stretch
        let mut light_crop = vec![230u8; 90];
        light_crop.extend(std::iter::repeat_n(40u8, 10));
        let normalized_light = normalize_dark_ui_luma(&light_crop);
        assert!(
            normalized_light[0] >= 245,
            "expected light background preserved, got {}",
            normalized_light[0]
        );
        assert!(
            normalized_light[95] <= 10,
            "expected dark text preserved, got {}",
            normalized_light[95]
        );

        // Sparse (< 5%) bright text on dark background still stretches cleanly (fallback avoids flat p5==p98)
        let mut sparse_dark = vec![34u8; 970];
        sparse_dark.extend(std::iter::repeat_n(240u8, 30));
        let normalized_sparse = normalize_dark_ui_luma(&sparse_dark);
        assert!(
            normalized_sparse[0] >= 245,
            "expected sparse dark bg inverted to near-white, got {}",
            normalized_sparse[0]
        );
        assert!(
            normalized_sparse[985] <= 10,
            "expected sparse bright text inverted to near-black, got {}",
            normalized_sparse[985]
        );

        // Flat input and empty input never panic or divide by zero
        assert_eq!(normalize_dark_ui_luma(&[]), Vec::<u8>::new());
        let flat = normalize_dark_ui_luma(&[100u8; 16]);
        assert_eq!(flat.len(), 16);
    }
}
