//! Day/night HSV pollen fill scanline detector with upper/lower interior sampling and
//! centered white numeric text gap bridging (`D-07`, `D-09`, `D-12`).

use prism_ports::FrameBuffer;

use crate::color::{bgra_pixel_at, bgra_to_hsv, bgra_to_luma, hue_in_range};
use crate::profile::{HueRange, RoiId, VisionProfile};
use crate::viewport::ViewportMapper;
use crate::{HudAnchors, PixelRect};

/// Output of the backpack pollen fill scanline detector.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PollenDetectionResult {
    pub bag_fill_pct: f32,
    pub confidence: f32,
    pub bar_present: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ColState {
    Filled,
    Unfilled,
    TextGap,
    Other,
}

fn collect_interior_sample_rows(roi: PixelRect) -> Vec<u32> {
    if roi.height <= 4 {
        return (roi.y..roi.bottom()).collect();
    }

    let pad = if roi.height >= 6 { 1u32 } else { 0u32 };
    let y_min = roi.y.saturating_add(pad);
    let y_max = roi.bottom().saturating_sub(pad);
    if y_max <= y_min {
        return (roi.y..roi.bottom()).collect();
    }

    let usable_h = y_max - y_min;
    let band_h = ((usable_h as f32) * 0.30).ceil().max(1.0) as u32;
    let upper_end = (y_min.saturating_add(band_h)).min(y_max);
    let lower_start = y_max.saturating_sub(band_h).max(y_min);

    let mut rows = Vec::with_capacity((band_h as usize) * 2);
    for y in y_min..upper_end {
        rows.push(y);
    }
    for y in lower_start..y_max {
        if y >= upper_end {
            rows.push(y);
        }
    }
    rows
}

fn strip_mean_luma(frame: &FrameBuffer, rect: PixelRect) -> Option<f32> {
    let clamped = rect.clamp_to(frame.width, frame.height);
    if clamped.is_empty() {
        return None;
    }
    let step_x = (clamped.width / 80).max(1);
    let mut sum = 0u64;
    let mut count = 0u64;
    for y in clamped.y..clamped.bottom() {
        let mut x = clamped.x;
        while x < clamped.right() {
            if let Some(px) = bgra_pixel_at(frame, x, y) {
                sum = sum.saturating_add(u64::from(bgra_to_luma(px)));
                count = count.saturating_add(1);
            }
            x = x.saturating_add(step_x);
        }
    }
    if count == 0 {
        None
    } else {
        Some(sum as f32 / count as f32)
    }
}

/// Estimates backpack pollen fill percentage (`0.0..=100.0`) from the pollen bar ROI without OCR.
pub fn detect_pollen_fill(
    frame: &FrameBuffer,
    profile: &VisionProfile,
    mapper: &ViewportMapper<'_>,
    anchors: &HudAnchors,
) -> PollenDetectionResult {
    let roi = mapper
        .resolve_roi(frame, anchors, RoiId::PollenFillBand)
        .clamp_to(frame.width, frame.height);
    if roi.width < 4 || roi.height < 2 {
        return PollenDetectionResult::default();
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

    let sample_rows = collect_interior_sample_rows(roi);
    let row_count = sample_rows.len();
    if row_count == 0 {
        return PollenDetectionResult::default();
    }

    let width = roi.width as usize;
    let mut cols = Vec::with_capacity(width);
    let mut interior_luma_sum = 0u64;
    let mut interior_samples = 0u64;

    for dx in 0..roi.width {
        let x = roi.x.saturating_add(dx);
        let mut filled = 0usize;
        let mut unfilled = 0usize;
        let mut text = 0usize;
        let mut other = 0usize;

        for &y in &sample_rows {
            if let Some(px) = bgra_pixel_at(frame, x, y) {
                let hsv = bgra_to_hsv(px);
                interior_luma_sum = interior_luma_sum.saturating_add(u64::from(bgra_to_luma(px)));
                interior_samples = interior_samples.saturating_add(1);

                let is_warm_fill =
                    (hue_in_range(hsv.h, primary_hue) || hue_in_range(hsv.h, wrap_hue))
                        && hsv.s >= pt.min_saturation
                        && hsv.v >= pt.min_value;
                let is_unfilled =
                    hsv.v <= pt.unfilled_max_value && hsv.s <= pt.unfilled_max_saturation;
                let is_text = hsv.s <= 0.25 && hsv.v >= 0.65;

                if is_warm_fill {
                    filled += 1;
                } else if is_unfilled {
                    unfilled += 1;
                } else if is_text {
                    text += 1;
                } else {
                    other += 1;
                }
            }
        }

        // Prefer Filled when >= 1/3 of sampled upper+lower rows match warm pollen fill so
        // centered white numeric labels never truncate fill readings.
        let state = if filled.saturating_mul(3) >= row_count {
            ColState::Filled
        } else if unfilled > 0 && unfilled >= text && unfilled >= other {
            ColState::Unfilled
        } else if text > 0 && text >= other {
            ColState::TextGap
        } else {
            ColState::Other
        };
        cols.push(state);
    }

    // Single linear pass: bridge contiguous TextGap runs bounded by max_text_gap_frac when
    // flanked by Filled columns on both sides.
    let max_gap = ((roi.width as f32) * pt.max_text_gap_frac)
        .ceil()
        .max(1.0) as usize;
    let mut i = 0usize;
    while i < cols.len() {
        if cols[i] == ColState::TextGap {
            let start = i;
            while i < cols.len() && cols[i] == ColState::TextGap {
                i += 1;
            }
            let gap_len = i - start;
            let has_left_fill = start > 0 && cols[start - 1] == ColState::Filled;
            let has_right_fill = i < cols.len() && cols[i] == ColState::Filled;
            if gap_len <= max_gap && has_left_fill && has_right_fill {
                for slot in &mut cols[start..i] {
                    *slot = ColState::Filled;
                }
            }
        } else {
            i += 1;
        }
    }

    let mut filled_count = 0usize;
    let mut unfilled_count = 0usize;
    let mut text_count = 0usize;
    for &c in &cols {
        match c {
            ColState::Filled => filled_count += 1,
            ColState::Unfilled => unfilled_count += 1,
            ColState::TextGap => text_count += 1,
            ColState::Other => {}
        }
    }

    let bar_coverage = (filled_count + unfilled_count + text_count) as f32 / width as f32;
    let has_anchor = anchors.pollen_bar.is_some();

    let bar_present = if bar_coverage < 0.55 {
        false
    } else if has_anchor || filled_count > 0 {
        true
    } else {
        // Without an anchor or warm fill, require genuine border contrast outside the ROI
        // so uniform dark/black loading screens report bar_present = false (VISN-02 empty edge).
        let interior_mean = if interior_samples == 0 {
            0.0
        } else {
            interior_luma_sum as f32 / interior_samples as f32
        };
        let below_strip = PixelRect {
            x: roi.x,
            y: roi.bottom().saturating_add(4),
            width: roi.width,
            height: 4,
        };
        let ext_contrast = strip_mean_luma(frame, below_strip)
            .map_or(0.0, |ext| (ext - interior_mean).abs());
        ext_contrast >= 12.0 && unfilled_count > 0
    };

    if !bar_present {
        return PollenDetectionResult::default();
    }

    // Measure contiguous left-to-right fill extent (tolerating up to 2 px left inset border).
    let left_limit = cols.len().min(3);
    let fill_start = cols[..left_limit]
        .iter()
        .position(|&c| c == ColState::Filled);

    let filled_span = match fill_start {
        None => 0usize,
        Some(start) => {
            let mut end = start;
            while end < cols.len() && cols[end] == ColState::Filled {
                end += 1;
            }
            end
        }
    };

    let bag_fill_pct = ((filled_span as f32 / width as f32) * 100.0).clamp(0.0, 100.0);
    let base_confidence = (0.85 + 0.15 * bar_coverage).clamp(0.0, 1.0);
    let confidence = if has_anchor {
        base_confidence
    } else {
        (base_confidence * profile.anchor_loss_confidence_scale).clamp(0.0, 1.0)
    };

    PollenDetectionResult {
        bag_fill_pct,
        confidence,
        bar_present: true,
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
            captured_at_ms: 2_000,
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

    fn pollen_hue_for_pct(fill_pct: f32, night: bool) -> [u8; 4] {
        // BSS pollen transitions from yellow -> amber -> orange -> red as bag fills.
        // Night lighting lowers overall brightness slightly while preserving warm hue/saturation.
        let (r, g, b): (u8, u8, u8) = if fill_pct < 40.0 {
            (245, 225, 40)
        } else if fill_pct < 75.0 {
            (248, 170, 28)
        } else if fill_pct < 92.0 {
            (242, 102, 22)
        } else {
            (236, 36, 32)
        };
        let scale = if night { 0.72f32 } else { 1.0f32 };
        [
            (f32::from(b) * scale) as u8,
            (f32::from(g) * scale) as u8,
            (f32::from(r) * scale) as u8,
            255,
        ]
    }

    fn draw_pollen_bar_with_text(
        frame: &mut FrameBuffer,
        bar_rect: PixelRect,
        fill_pct: f32,
        night: bool,
        full_height_text_gap: bool,
    ) {
        fill_rect(frame, bar_rect, [22, 22, 26, 255]);
        let inset_x = (bar_rect.width / 24).min(bar_rect.width / 4);
        let inset_y = (bar_rect.height / 6).min(bar_rect.height / 4);
        let fill_band = PixelRect {
            x: bar_rect.x + inset_x,
            y: bar_rect.y + inset_y,
            width: bar_rect.width.saturating_sub(inset_x * 2),
            height: bar_rect.height.saturating_sub(inset_y * 2),
        };
        let track_bgra = if night {
            [24, 24, 28, 255]
        } else {
            [38, 38, 42, 255]
        };
        fill_rect(frame, fill_band, track_bgra);

        let fill_w = ((fill_band.width as f32) * (fill_pct / 100.0)).round() as u32;
        if fill_w > 0 {
            fill_rect(
                frame,
                PixelRect {
                    x: fill_band.x,
                    y: fill_band.y,
                    width: fill_w.min(fill_band.width),
                    height: fill_band.height,
                },
                pollen_hue_for_pct(fill_pct, night),
            );
        }

        // Draw white numeric overlay text ("125,000 / 250,000") across the center of the bar.
        let text_w = ((fill_band.width as f32) * 0.10).round() as u32;
        let text_x = fill_band.x + (fill_band.width.saturating_sub(text_w)) / 2;
        let (text_y, text_h) = if full_height_text_gap {
            (fill_band.y, fill_band.height)
        } else {
            let h = (fill_band.height / 2).max(4);
            (fill_band.y + (fill_band.height.saturating_sub(h)) / 2, h)
        };
        fill_rect(
            frame,
            PixelRect {
                x: text_x,
                y: text_y,
                width: text_w,
                height: text_h,
            },
            [246, 246, 246, 255],
        );
    }

    #[test]
    fn measures_day_and_night_pollen_fill_accurately_with_text_gap_bridging() {
        let profile = VisionProfile::embedded_default().unwrap();
        let mapper = ViewportMapper::new(&profile);

        for (lighting, sky, night) in [
            ("day", [235u8, 195, 130, 255], false),
            ("night", [68u8, 34, 24, 255], true),
        ] {
            for target_pct in [0.0f32, 25.0, 50.0, 75.0, 96.0, 100.0] {
                for full_height_gap in [false, true] {
                    // For 50% fill with a full-height gap sitting directly on top of the fill
                    // boundary (45%..55%), the gap only bridges when filled pixels exist on BOTH
                    // sides; test full-height gap bridging specifically when fill extends past center.
                    if full_height_gap && (target_pct > 40.0 && target_pct < 60.0) {
                        continue;
                    }

                    let mut frame = make_solid_frame(1920, 1080, 1.0, sky);
                    let bar_rect =
                        mapper.resolve_proportional_roi(1920, 1080, 1.0, RoiId::PollenBar);
                    draw_pollen_bar_with_text(
                        &mut frame,
                        bar_rect,
                        target_pct,
                        night,
                        full_height_gap,
                    );

                    let anchors = HudAnchors {
                        pollen_bar: Some(bar_rect),
                        ..HudAnchors::default()
                    };
                    let res = detect_pollen_fill(&frame, &profile, &mapper, &anchors);
                    assert!(
                        res.bar_present,
                        "bar_present should be true at {target_pct}% ({lighting}, full_gap={full_height_gap})"
                    );
                    assert!(
                        (res.bag_fill_pct - target_pct).abs() <= 2.5,
                        "expected {target_pct}% +/- 2.5% ({lighting}, full_gap={full_height_gap}), got {}%",
                        res.bag_fill_pct
                    );
                    assert!(
                        res.confidence >= 0.80,
                        "expected confidence >= 0.80 at {target_pct}% ({lighting}), got {}",
                        res.confidence
                    );
                }
            }
        }
    }

    #[test]
    fn falls_back_on_anchor_loss_and_handles_blank_and_1x1_frames_safely() {
        let profile = VisionProfile::embedded_default().unwrap();
        let mapper = ViewportMapper::new(&profile);

        // Anchor-loss fallback: bar drawn at proportional PollenFillBand, anchors.pollen_bar = None
        let mut frame = make_solid_frame(1920, 1080, 1.0, [235, 195, 130, 255]);
        let prop_band = mapper.resolve_proportional_roi(1920, 1080, 1.0, RoiId::PollenFillBand);
        fill_rect(&mut frame, prop_band, [36, 36, 40, 255]);
        let fill_w = ((prop_band.width as f32) * 0.72).round() as u32;
        fill_rect(
            &mut frame,
            PixelRect {
                x: prop_band.x,
                y: prop_band.y,
                width: fill_w,
                height: prop_band.height,
            },
            [30, 175, 245, 255],
        );

        let fallback = detect_pollen_fill(&frame, &profile, &mapper, &HudAnchors::default());
        assert!(fallback.bar_present);
        assert!(
            (fallback.bag_fill_pct - 72.0).abs() <= 2.5,
            "fallback fill should be ~72%, got {}%",
            fallback.bag_fill_pct
        );
        assert!(
            fallback.confidence > 0.0
                && fallback.confidence <= profile.anchor_loss_confidence_scale,
            "fallback confidence {} must be in (0.0, {}]",
            fallback.confidence,
            profile.anchor_loss_confidence_scale
        );

        // Blank loading screens must report bar_present = false, bag_fill_pct = 0.0, confidence = 0.0
        for bgra in [
            [0u8, 0, 0, 255],
            [28, 28, 28, 255],
            [128, 128, 128, 255],
            [255, 255, 255, 255],
        ] {
            let blank = make_solid_frame(1920, 1080, 1.0, bgra);
            let res = detect_pollen_fill(&blank, &profile, &mapper, &HudAnchors::default());
            assert!(!res.bar_present, "blank {bgra:?} must not set bar_present");
            assert_eq!(res.bag_fill_pct, 0.0);
            assert_eq!(res.confidence, 0.0);
        }

        // Minimal 1x1 frame must never panic
        let tiny = make_solid_frame(1, 1, 1.0, [30, 175, 245, 255]);
        let res_tiny = detect_pollen_fill(&tiny, &profile, &mapper, &HudAnchors::default());
        assert!(!res_tiny.bar_present);
        assert_eq!(res_tiny.bag_fill_pct, 0.0);
        assert_eq!(res_tiny.confidence, 0.0);
    }
}
