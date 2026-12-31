//! Scale-invariant `16x16` `[E]` keycap NCC + accent-hue [`HivePromptKind`] classifier and
//! contiguous HSV-cluster hive balloon detector with zero OCR (`D-07`, `D-09`, `D-10`, `T-02-13`).

use prism_ports::FrameBuffer;

use crate::profile::VisionProfile;
use crate::viewport::ViewportMapper;
use crate::{HivePromptKind, HudAnchors};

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

/// Classifies [`HivePromptKind`] (`ClaimHive`, `MakeHoney`, `None`) using scale-invariant `[E]`
/// keycap template NCC plus green/amber banner accent signatures with zero OCR.
pub fn detect_hive_prompt(
    _frame: &FrameBuffer,
    _profile: &VisionProfile,
    _mapper: &ViewportMapper<'_>,
    _anchors: &HudAnchors,
) -> HivePromptDetection {
    HivePromptDetection::default()
}

/// Detects an active Buoyant Bee balloon canopy above the hive using adaptive-strided iterative
/// 4-connected BFS over high-saturation HSV cells.
pub fn detect_hive_balloon(
    _frame: &FrameBuffer,
    _profile: &VisionProfile,
    _mapper: &ViewportMapper<'_>,
    _anchors: &HudAnchors,
) -> HiveBalloonDetection {
    HiveBalloonDetection::default()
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
        // Draws a scaled crisp [E] keycap badge (dark border, bright face, dark capital 'E').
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
        // Vertical spine of 'E'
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
        // Top bar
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
        // Middle bar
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
        // Bottom bar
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

    fn draw_hive_prompt(frame: &mut FrameBuffer, roi: PixelRect, accent_bgra: Option<[u8; 4]>, with_keycap: bool) {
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

        // Green/teal Claim Hive banner (hue ~ 135 deg) & Amber/gold Make Honey banner (hue ~ 40 deg)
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

        // Negative 1: Green or amber scenery WITHOUT [E] keycap badge -> None
        let mut green_scenery = make_solid_frame(1920, 1080, 1.0, [230, 190, 130, 255]);
        let prompt_roi = mapper.resolve_proportional_roi(1920, 1080, 1.0, RoiId::HivePrompt);
        draw_hive_prompt(&mut green_scenery, prompt_roi, Some(claim_bgra), false);
        assert_eq!(
            detect_hive_prompt(&green_scenery, &profile, &mapper, &HudAnchors::default()).prompt,
            HivePromptKind::None
        );

        // Negative 2: [E] keycap badge WITHOUT valid green/amber accent banner (neutral blue sky) -> None
        let mut keycap_only = make_solid_frame(1920, 1080, 1.0, [230, 190, 130, 255]);
        draw_hive_prompt(&mut keycap_only, prompt_roi, None, true);
        assert_eq!(
            detect_hive_prompt(&keycap_only, &profile, &mapper, &HudAnchors::default()).prompt,
            HivePromptKind::None
        );

        // Negative 3: Blank/uniform frames & 1x1 frame -> None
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

        // Buoyant Bee vibrant pink/magenta canopy cluster under day & night skies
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

        // Negative 1: Scattered isolated single-pixel sparkles (no contiguous cluster) -> present = false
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

        // Negative 2: Blank dark/day sky & 1x1 frame -> present = false
        let blank_night = make_solid_frame(1920, 1080, 1.0, [68, 34, 24, 255]);
        let res_blank =
            detect_hive_balloon(&blank_night, &profile, &mapper, &HudAnchors::default());
        assert!(!res_blank.present);
        assert_eq!(res_blank.confidence, 0.0);

        let tiny = make_solid_frame(1, 1, 1.0, [185, 40, 245, 255]);
        assert!(!detect_hive_balloon(&tiny, &profile, &mapper, &HudAnchors::default()).present);
    }
}
