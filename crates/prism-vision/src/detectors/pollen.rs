//! Day/night HSV pollen fill scanline detector with upper/lower interior sampling and
//! centered white numeric text gap bridging (`D-07`, `D-09`, `D-12`).

use prism_ports::FrameBuffer;

use crate::HudAnchors;
use crate::profile::VisionProfile;
use crate::viewport::ViewportMapper;

/// Output of the backpack pollen fill scanline detector.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PollenDetectionResult {
    pub bag_fill_pct: f32,
    pub confidence: f32,
    pub bar_present: bool,
}

/// Estimates backpack pollen fill percentage (`0.0..=100.0`) from the pollen bar ROI without OCR.
pub fn detect_pollen_fill(
    _frame: &FrameBuffer,
    _profile: &VisionProfile,
    _mapper: &ViewportMapper<'_>,
    _anchors: &HudAnchors,
) -> PollenDetectionResult {
    PollenDetectionResult::default()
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
                    draw_pollen_bar_with_text(&mut frame, bar_rect, target_pct, night, full_height_gap);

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
            fallback.confidence > 0.0 && fallback.confidence <= profile.anchor_loss_confidence_scale,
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
