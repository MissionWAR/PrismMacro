//! Day/night character death detector combining four-edge red perimeter vignette dominance and
//! top-right empty/critical health bar chrome checks (`D-07`, `D-10`, `D-12`).

use prism_ports::FrameBuffer;

use crate::HudAnchors;
use crate::profile::VisionProfile;
use crate::viewport::ViewportMapper;

/// Output of the lighting-invariant character death detector.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct DeathDetectionResult {
    pub is_dead: bool,
    pub confidence: f32,
    pub vignette_coverage: f32,
    pub health_bar_empty: bool,
}

/// Classifies whether the player character is dead using four-edge red vignette dominance and
/// top-right empty/red health bar chrome verification with zero OCR.
pub fn detect_character_death(
    _frame: &FrameBuffer,
    _profile: &VisionProfile,
    _mapper: &ViewportMapper<'_>,
    _anchors: &HudAnchors,
) -> DeathDetectionResult {
    DeathDetectionResult::default()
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
            captured_at_ms: 5_000,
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

    fn draw_four_edge_red_vignette(frame: &mut FrameBuffer, night: bool) {
        let bx = (frame.width / 18).max(4);
        let by = (frame.height / 18).max(4);
        let red_bgra: [u8; 4] = if night {
            [26, 24, 148, 255]
        } else {
            [35, 32, 210, 255]
        };

        fill_rect(
            frame,
            PixelRect {
                x: 0,
                y: 0,
                width: frame.width,
                height: by,
            },
            red_bgra,
        );
        fill_rect(
            frame,
            PixelRect {
                x: 0,
                y: frame.height.saturating_sub(by),
                width: frame.width,
                height: by,
            },
            red_bgra,
        );
        fill_rect(
            frame,
            PixelRect {
                x: 0,
                y: 0,
                width: bx,
                height: frame.height,
            },
            red_bgra,
        );
        fill_rect(
            frame,
            PixelRect {
                x: frame.width.saturating_sub(bx),
                y: 0,
                width: bx,
                height: frame.height,
            },
            red_bgra,
        );
    }

    fn draw_health_bar(frame: &mut FrameBuffer, roi: PixelRect, healthy_green: bool, red_sliver: bool) {
        // Outer subtle light border + dark bar track
        fill_rect(frame, roi, [160, 160, 165, 255]);
        let inner = PixelRect {
            x: roi.x + 1,
            y: roi.y + 1,
            width: roi.width.saturating_sub(2),
            height: roi.height.saturating_sub(2),
        };
        fill_rect(frame, inner, [26, 26, 30, 255]);
        if healthy_green {
            fill_rect(
                frame,
                PixelRect {
                    x: inner.x,
                    y: inner.y,
                    width: (inner.width * 9) / 10,
                    height: inner.height,
                },
                [60, 215, 55, 255],
            );
        } else if red_sliver {
            fill_rect(
                frame,
                PixelRect {
                    x: inner.x,
                    y: inner.y,
                    width: (inner.width / 5).max(4),
                    height: inner.height,
                },
                [34, 34, 220, 255],
            );
        }
    }

    #[test]
    fn detects_day_and_night_character_death_and_ignores_rose_pepper_field_scenery() {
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

        let skies = [
            ("day", false, [235u8, 195, 130, 255]),
            ("night", true, [68u8, 34, 24, 255]),
        ];

        for (lighting, night, sky) in skies {
            let health_roi = mapper.resolve_proportional_roi(1920, 1080, 1.0, RoiId::HealthBar);

            // 1. Both four-edge red vignette AND empty/red health bar -> confidence >= 0.90
            let mut both = make_solid_frame(1920, 1080, 1.0, sky);
            draw_four_edge_red_vignette(&mut both, night);
            draw_health_bar(&mut both, health_roi, false, true);
            let res_both = detect_character_death(&both, &profile, &mapper, &anchors_present);
            assert!(
                res_both.is_dead,
                "expected is_dead=true with vignette+empty bar ({lighting}), got {res_both:?}"
            );
            assert!(res_both.health_bar_empty);
            assert!(
                res_both.confidence >= 0.90,
                "expected confidence >= 0.90 when both cues agree ({lighting}), got {res_both:?}"
            );

            // 2. Strong four-edge red vignette alone -> confidence >= 0.75
            let mut vig_only = make_solid_frame(1920, 1080, 1.0, sky);
            draw_four_edge_red_vignette(&mut vig_only, night);
            let res_vig = detect_character_death(&vig_only, &profile, &mapper, &anchors_present);
            assert!(
                res_vig.is_dead,
                "expected is_dead=true on strong four-edge vignette ({lighting}), got {res_vig:?}"
            );
            assert!(
                res_vig.confidence >= 0.75,
                "expected confidence >= 0.75 ({lighting}), got {res_vig:?}"
            );

            // 3. Healthy frame with Rose/Pepper red field foliage in lower/center viewport + green health bar
            let mut healthy_rose = make_solid_frame(1920, 1080, 1.0, sky);
            fill_rect(
                &mut healthy_rose,
                PixelRect {
                    x: 160,
                    y: 520,
                    width: 1600,
                    height: 560,
                },
                [42, 42, 225, 255],
            );
            draw_health_bar(&mut healthy_rose, health_roi, true, false);
            let res_healthy =
                detect_character_death(&healthy_rose, &profile, &mapper, &anchors_present);
            assert!(
                !res_healthy.is_dead,
                "Rose/Pepper red foliage with green health bar must NOT trigger death ({lighting}), got {res_healthy:?}"
            );
            assert!(!res_healthy.health_bar_empty);
        }
    }

    #[test]
    fn rejects_uniform_screens_and_1x1_frames_and_scales_confidence_on_anchor_loss() {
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

        // 1. Uniform solid screens (black, charcoal, mid-gray, white, flat red)
        for bgra in [
            [0u8, 0, 0, 255],
            [28, 28, 32, 255],
            [128, 128, 128, 255],
            [255, 255, 255, 255],
            [30, 30, 220, 255],
        ] {
            let uniform = make_solid_frame(1920, 1080, 1.0, bgra);
            let res = detect_character_death(&uniform, &profile, &mapper, &anchors_present);
            assert!(
                !res.is_dead,
                "uniform screen {bgra:?} must return is_dead=false, got {res:?}"
            );
            assert_eq!(res.confidence, 0.0);
        }

        // 2. Minimal 1x1 valid frame
        let tiny = make_solid_frame(1, 1, 1.0, [20, 20, 220, 255]);
        let res_tiny = detect_character_death(&tiny, &profile, &mapper, &HudAnchors::default());
        assert!(!res_tiny.is_dead);
        assert_eq!(res_tiny.confidence, 0.0);

        // 3. Missing primary HUD anchors scale death confidence by anchor_loss_confidence_scale
        let mut dead = make_solid_frame(1920, 1080, 1.0, [235, 195, 130, 255]);
        draw_four_edge_red_vignette(&mut dead, false);
        let health_roi = mapper.resolve_proportional_roi(1920, 1080, 1.0, RoiId::HealthBar);
        draw_health_bar(&mut dead, health_roi, false, true);

        let anchored = detect_character_death(&dead, &profile, &mapper, &anchors_present);
        let unanchored = detect_character_death(&dead, &profile, &mapper, &HudAnchors::default());
        assert!(anchored.is_dead && unanchored.is_dead);
        assert!(
            unanchored.confidence <= profile.anchor_loss_confidence_scale + 1e-6,
            "expected unanchored confidence <= {}, got {}",
            profile.anchor_loss_confidence_scale,
            unanchored.confidence
        );
        assert!(unanchored.confidence < anchored.confidence);
    }
}
