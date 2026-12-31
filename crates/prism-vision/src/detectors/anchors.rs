//! Non-OCR Roblox topbar, pollen bar, and quest panel anchor locator plus chat/leaderboard
//! HUD hygiene detectors with uniform loading-screen rejection (`D-07`, `D-09`, `D-10`, `D-12`).

use prism_ports::FrameBuffer;

use crate::profile::VisionProfile;
use crate::viewport::ViewportMapper;
use crate::HudAnchors;

/// Output of the HUD anchor and overlay hygiene pass for a single frame.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct AnchorDetectionResult {
    pub hud_anchors_detected: bool,
    pub anchors: HudAnchors,
    pub chat_open: bool,
    pub leaderboard_open: bool,
    pub confidence: f32,
}

/// Locates primary BSS/Roblox HUD anchors (`topbar`, `pollen_bar`, `quest_panel`) and detects
/// open `chat_open` / `leaderboard_open` overlays without invoking OCR or cloning the frame.
pub fn detect_hud_anchors_and_hygiene(
    _frame: &FrameBuffer,
    _profile: &VisionProfile,
    _mapper: &ViewportMapper<'_>,
) -> AnchorDetectionResult {
    AnchorDetectionResult::default()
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
            assert!(!res.chat_open, "solid screen {bgra:?} must not trigger chat_open");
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
