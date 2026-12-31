//! Fast zero-clone BGRA8 pixel, HSV, luminance, scanline profile, and dark-UI contrast helpers.

use image::RgbImage;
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
pub fn bgra_pixel_at(_frame: &FrameBuffer, _x: u32, _y: u32) -> Option<[u8; 4]> {
    None
}

/// Computes integer BT.601 luminance from `(B, G, R)`.
pub const fn bgr_to_luma(_b: u8, _g: u8, _r: u8) -> u8 {
    0
}

/// Computes integer BT.601 luminance from a `[B, G, R, A]` pixel.
pub const fn bgra_to_luma(px: [u8; 4]) -> u8 {
    bgr_to_luma(px[0], px[1], px[2])
}

/// Converts `(B, G, R)` channels to [`Hsv`].
pub fn bgr_to_hsv(_b: u8, _g: u8, _r: u8) -> Hsv {
    Hsv {
        h: 0.0,
        s: 0.0,
        v: 0.0,
    }
}

/// Converts a `[B, G, R, A]` pixel to [`Hsv`].
pub fn bgra_to_hsv(px: [u8; 4]) -> Hsv {
    bgr_to_hsv(px[0], px[1], px[2])
}

/// Returns `true` if `hue_deg` falls within `range`, handling wrap-around ranges (`min > max`).
pub fn hue_in_range(_hue_deg: f32, _range: HueRange) -> bool {
    false
}

/// Computes the mean luminance over the clamped ROI inside `frame`.
pub fn roi_mean_luma(_frame: &FrameBuffer, _roi: PixelRect) -> f32 {
    0.0
}

/// Computes per-row mean luminance across the clamped ROI height.
pub fn roi_row_luma_profile(_frame: &FrameBuffer, _roi: PixelRect) -> Vec<f32> {
    Vec::new()
}

/// Converts only the clamped ROI inside `frame` from BGRA8 to an owned `RgbImage`.
pub fn crop_roi_to_rgb(_frame: &FrameBuffer, _roi: PixelRect) -> RgbImage {
    RgbImage::new(0, 0)
}

/// Normalizes game-UI luminance crops for OCR (`D-08`): inverts light-text-on-dark-background
/// crops (`median < 128`) and applies a 5th–98th percentile contrast stretch into `0..=255`.
pub fn normalize_dark_ui_luma(_luma: &[u8]) -> Vec<u8> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use prism_ports::FrameBuffer;

    use super::*;

    #[test]
    fn bgra_to_hsv_decodes_bgra_byte_order_accurately() {
        // Pure red in BGRA = [0, 0, 255, 255]
        let red = bgra_to_hsv([0, 0, 255, 255]);
        assert!((red.h - 0.0).abs() < 0.5 && (red.s - 1.0).abs() < 1e-4 && (red.v - 1.0).abs() < 1e-4);

        // Pure green in BGRA = [0, 255, 0, 255]
        let green = bgra_to_hsv([0, 255, 0, 255]);
        assert!((green.h - 120.0).abs() < 0.5 && (green.s - 1.0).abs() < 1e-4 && (green.v - 1.0).abs() < 1e-4);

        // Pure blue in BGRA = [255, 0, 0, 255]
        let blue = bgra_to_hsv([255, 0, 0, 255]);
        assert!((blue.h - 240.0).abs() < 0.5 && (blue.s - 1.0).abs() < 1e-4 && (blue.v - 1.0).abs() < 1e-4);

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

        // Flat input and empty input never panic or divide by zero
        assert_eq!(normalize_dark_ui_luma(&[]), Vec::<u8>::new());
        let flat = normalize_dark_ui_luma(&[100u8; 16]);
        assert_eq!(flat.len(), 16);
    }
}
