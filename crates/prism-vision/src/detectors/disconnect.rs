//! Sub-1 ms Roblox disconnect modal geometry gate, UTF-8-safe case-insensitive text classifier,
//! and on-demand [`TextRecognizer`] orchestrator (`D-06`, `D-07`, `D-10`, `D-12`, `PROHIB-02`,
//! `T-02-14`).

use prism_ports::FrameBuffer;

use crate::color::{bgr_to_hsv, bgr_to_luma, crop_roi_to_rgb};
use crate::ocr::{RecognizedLine, TextRecognizer};
use crate::profile::{RoiId, VisionProfile};
use crate::viewport::ViewportMapper;
use crate::{DisconnectReason, HudAnchors, PixelRect, VisionError};

/// Output of the modal-gated Roblox disconnect detector.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct DisconnectDetectionResult {
    pub is_disconnected: bool,
    pub reason: Option<DisconnectReason>,
    pub confidence: f32,
    pub modal_geometry_detected: bool,
    pub ocr_invoked: bool,
}

fn sample_strip_luma(
    frame: &FrameBuffer,
    rect: PixelRect,
    step_x: u32,
    step_y: u32,
) -> (u64, u32) {
    let clamped = rect.clamp_to(frame.width, frame.height);
    if clamped.is_empty() {
        return (0, 0);
    }

    let stride = (frame.width as usize).saturating_mul(4);
    let pixels = &frame.bgra_pixels;

    let mut luma_sum = 0u64;
    let mut count = 0u32;
    let mut y = clamped.y;
    while y < clamped.bottom() {
        let row_base = (y as usize).saturating_mul(stride);
        let mut x = clamped.x;
        while x < clamped.right() {
            let idx = row_base.saturating_add((x as usize).saturating_mul(4));
            if let Some(px) = pixels.get(idx..idx + 4) {
                luma_sum = luma_sum.saturating_add(u64::from(bgr_to_luma(px[0], px[1], px[2])));
                count = count.saturating_add(1);
            }
            x = x.saturating_add(step_x);
        }
        y = y.saturating_add(step_y);
    }

    (luma_sum, count)
}

/// Fast sub-1 ms geometry pre-gate checking for Roblox's centered charcoal disconnect card,
/// bright bottom button bar, and dimmed exterior backdrop with zero OCR (`D-07`, `T-02-14`).
pub fn detect_disconnect_modal_geometry(
    frame: &FrameBuffer,
    profile: &VisionProfile,
    mapper: &ViewportMapper<'_>,
    anchors: &HudAnchors,
) -> (bool, f32) {
    let modal_roi = mapper
        .resolve_roi(frame, anchors, RoiId::DisconnectModal)
        .clamp_to(frame.width, frame.height);
    if modal_roi.width < 24 || modal_roi.height < 20 {
        return (false, 0.0);
    }

    let dt = &profile.thresholds.disconnect;
    let stride = (frame.width as usize).saturating_mul(4);
    let pixels = &frame.bgra_pixels;

    let step_x = (modal_roi.width / 32).clamp(1, 16);
    let step_y = (modal_roi.height / 24).clamp(1, 12);

    // Split modal vertically: upper 70% charcoal card body, lower 30% bright button bar.
    let body_h = (modal_roi.height.saturating_mul(70)) / 100;
    let body_rect = PixelRect {
        x: modal_roi.x,
        y: modal_roi.y,
        width: modal_roi.width,
        height: body_h.max(1),
    };

    let btn_inset_x = modal_roi.width / 10;
    let btn_rect = PixelRect {
        x: modal_roi.x.saturating_add(btn_inset_x),
        y: modal_roi.y.saturating_add(body_h),
        width: modal_roi
            .width
            .saturating_sub(btn_inset_x.saturating_mul(2))
            .max(1),
        height: modal_roi.height.saturating_sub(body_h).max(1),
    };

    // 1. Sample upper/middle charcoal body band
    let mut body_total = 0u32;
    let mut charcoal_hits = 0u32;
    let mut body_luma_sum = 0u64;
    let mut body_min_luma = u8::MAX;
    let mut body_max_luma = u8::MIN;

    let mut y = body_rect.y;
    while y < body_rect.bottom() {
        let row_base = (y as usize).saturating_mul(stride);
        let mut x = body_rect.x;
        while x < body_rect.right() {
            let idx = row_base.saturating_add((x as usize).saturating_mul(4));
            if let Some(px) = pixels.get(idx..idx + 4) {
                let (b, g, r) = (px[0], px[1], px[2]);
                let luma = bgr_to_luma(b, g, r);
                body_total = body_total.saturating_add(1);
                body_luma_sum = body_luma_sum.saturating_add(u64::from(luma));
                body_min_luma = body_min_luma.min(luma);
                body_max_luma = body_max_luma.max(luma);

                if luma >= dt.modal_dark_luma_min && luma <= dt.modal_dark_luma_max {
                    let hsv = bgr_to_hsv(b, g, r);
                    if hsv.s <= dt.modal_max_saturation {
                        charcoal_hits = charcoal_hits.saturating_add(1);
                    }
                }
            }
            x = x.saturating_add(step_x);
        }
        y = y.saturating_add(step_y);
    }

    if body_total == 0 {
        return (false, 0.0);
    }

    let charcoal_coverage = charcoal_hits as f32 / body_total as f32;
    if charcoal_coverage < dt.modal_min_uniform_coverage {
        return (false, 0.0);
    }
    let body_mean_luma = body_luma_sum as f32 / body_total as f32;

    // 2. Sample lower button band (bright neutral Reconnect/Leave bar contrasting against body)
    let mut btn_total = 0u32;
    let mut btn_hits = 0u32;
    let mut btn_luma_sum = 0u64;

    let mut by = btn_rect.y;
    while by < btn_rect.bottom() {
        let row_base = (by as usize).saturating_mul(stride);
        let mut bx = btn_rect.x;
        while bx < btn_rect.right() {
            let idx = row_base.saturating_add((bx as usize).saturating_mul(4));
            if let Some(px) = pixels.get(idx..idx + 4) {
                let (b, g, r) = (px[0], px[1], px[2]);
                let luma = bgr_to_luma(b, g, r);
                btn_total = btn_total.saturating_add(1);
                btn_luma_sum = btn_luma_sum.saturating_add(u64::from(luma));

                if luma >= dt.button_min_luma {
                    let hsv = bgr_to_hsv(b, g, r);
                    if hsv.s <= 0.25 {
                        btn_hits = btn_hits.saturating_add(1);
                    }
                }
            }
            bx = bx.saturating_add(step_x);
        }
        by = by.saturating_add(step_y.min(4));
    }

    if btn_total == 0 {
        return (false, 0.0);
    }

    let button_coverage = btn_hits as f32 / btn_total as f32;
    let button_mean_luma = btn_luma_sum as f32 / btn_total as f32;
    let button_separation = button_mean_luma - body_mean_luma;

    if button_coverage < 0.12 || button_separation < 45.0 {
        return (false, 0.0);
    }
    if body_max_luma == body_min_luma && button_separation < 45.0 {
        return (false, 0.0);
    }

    // 3. Verify dimmed backdrop ring immediately outside the four edges of `modal_roi`
    let gap = 4u32;
    let margin_x = (modal_roi.width / 12).clamp(4, 32);
    let margin_y = (modal_roi.height / 12).clamp(4, 32);

    let ring_rects = [
        // Top exterior strip
        PixelRect {
            x: modal_roi.x,
            y: modal_roi.y.saturating_sub(gap.saturating_add(margin_y)),
            width: modal_roi.width,
            height: margin_y.min(modal_roi.y.saturating_sub(gap)),
        },
        // Bottom exterior strip
        PixelRect {
            x: modal_roi.x,
            y: modal_roi.bottom().saturating_add(gap),
            width: modal_roi.width,
            height: margin_y,
        },
        // Left exterior strip
        PixelRect {
            x: modal_roi.x.saturating_sub(gap.saturating_add(margin_x)),
            y: modal_roi.y,
            width: margin_x.min(modal_roi.x.saturating_sub(gap)),
            height: modal_roi.height,
        },
        // Right exterior strip
        PixelRect {
            x: modal_roi.right().saturating_add(gap),
            y: modal_roi.y,
            width: margin_x,
            height: modal_roi.height,
        },
    ];

    let mut backdrop_sum = 0u64;
    let mut backdrop_count = 0u32;
    for rect in ring_rects {
        let (sum, cnt) = sample_strip_luma(frame, rect, step_x, step_y);
        backdrop_sum = backdrop_sum.saturating_add(sum);
        backdrop_count = backdrop_count.saturating_add(cnt);
    }

    if backdrop_count == 0 {
        return (false, 0.0);
    }

    let backdrop_mean_luma = backdrop_sum as f32 / backdrop_count as f32;
    if backdrop_mean_luma > f32::from(dt.backdrop_max_mean_luma) {
        return (false, 0.0);
    }

    let charcoal_norm = ((charcoal_coverage - dt.modal_min_uniform_coverage)
        / (1.0 - dt.modal_min_uniform_coverage).max(0.05))
    .clamp(0.0, 1.0);
    let button_norm = ((button_coverage - 0.12) / 0.45).clamp(0.0, 1.0);
    let score = (0.82 + 0.09 * charcoal_norm + 0.05 * button_norm).clamp(0.78, 0.96);

    (true, score)
}

fn contains_numeric_code(haystack: &str, code: &str) -> bool {
    if code.is_empty() {
        return false;
    }

    let mut offset = 0usize;
    while let Some(rel_idx) = haystack[offset..].find(code) {
        let match_start = offset + rel_idx;
        let match_end = match_start + code.len();

        let prev_is_digit = haystack[..match_start]
            .chars()
            .next_back()
            .is_some_and(|ch| ch.is_ascii_digit());
        let next_is_digit = haystack[match_end..]
            .chars()
            .next()
            .is_some_and(|ch| ch.is_ascii_digit());

        if !prev_is_digit && !next_is_digit {
            return true;
        }
        offset = match_end;
    }

    false
}

/// Classifies recognized modal lines into a typed [`DisconnectReason`] using UTF-8 scalar-safe
/// normalization and digit-boundary matching without regexes (`D-10`, `VISN-02` encoding edge).
pub fn classify_disconnect_text(lines: &[RecognizedLine]) -> DisconnectReason {
    if lines.is_empty() {
        return DisconnectReason::Unknown;
    }

    let mut norm = String::new();
    for line in lines {
        for ch in line.text.chars() {
            if ch.is_whitespace() {
                if !norm.is_empty() && !norm.ends_with(' ') {
                    norm.push(' ');
                }
            } else {
                norm.push(ch.to_ascii_lowercase());
            }
        }
        if !norm.is_empty() && !norm.ends_with(' ') {
            norm.push(' ');
        }
    }

    let norm = norm.trim();
    if norm.is_empty() {
        return DisconnectReason::Unknown;
    }

    // Strict priority order: IdleKick ahead of generic "kicked" because Roblox's idle-kick
    // dialog reads "You were kicked ... idle for 20 minutes (Error Code: 278)".
    if contains_numeric_code(norm, "278")
        || norm.contains("idle")
        || norm.contains("20 minutes")
        || norm.contains("20 min")
    {
        return DisconnectReason::IdleKick;
    }

    if contains_numeric_code(norm, "267") {
        return DisconnectReason::Error267;
    }

    if contains_numeric_code(norm, "277")
        || norm.contains("check your internet")
        || norm.contains("lost connection")
    {
        return DisconnectReason::Error277;
    }

    if contains_numeric_code(norm, "279") || norm.contains("failed to connect") {
        return DisconnectReason::Error279;
    }

    if norm.contains("kicked") {
        return DisconnectReason::Error267;
    }

    DisconnectReason::Unknown
}

/// Detects Roblox disconnect modals, invoking [`TextRecognizer::recognize_lines`] strictly once
/// on the tight modal text crop ONLY when [`detect_disconnect_modal_geometry`] fires (`PROHIB-02`).
pub fn detect_disconnect_modal<R: TextRecognizer>(
    frame: &FrameBuffer,
    profile: &VisionProfile,
    mapper: &ViewportMapper<'_>,
    anchors: &HudAnchors,
    recognizer: &R,
) -> Result<DisconnectDetectionResult, VisionError> {
    let (detected, geom_score) = detect_disconnect_modal_geometry(frame, profile, mapper, anchors);
    if !detected {
        return Ok(DisconnectDetectionResult::default());
    }

    let text_roi = mapper
        .resolve_roi(frame, anchors, RoiId::DisconnectModalText)
        .clamp_to(frame.width, frame.height);
    let crop = crop_roi_to_rgb(frame, text_roi);

    match recognizer.recognize_lines(&crop) {
        Ok(lines) => {
            let reason = classify_disconnect_text(&lines);
            let confidence = if reason != DisconnectReason::Unknown {
                (geom_score + 0.08).clamp(0.0, 1.0)
            } else {
                geom_score.clamp(0.0, 1.0)
            };
            Ok(DisconnectDetectionResult {
                is_disconnected: true,
                reason: Some(reason),
                confidence,
                modal_geometry_detected: true,
                ocr_invoked: true,
            })
        }
        Err(VisionError::ModelIntegrityMismatch) => Err(VisionError::ModelIntegrityMismatch),
        Err(_) => Ok(DisconnectDetectionResult {
            is_disconnected: true,
            reason: Some(DisconnectReason::Unknown),
            confidence: (geom_score * 0.75).clamp(0.0, 1.0),
            modal_geometry_detected: true,
            ocr_invoked: true,
        }),
    }
}

#[cfg(test)]
mod tests {
    use prism_ports::FrameBuffer;

    use super::*;
    use crate::PixelRect;
    use crate::ocr::StubTextRecognizer;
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
            captured_at_ms: 6_000,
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

    fn make_disconnect_modal_frame(
        profile: &VisionProfile,
        width: u32,
        height: u32,
        dpi_scale: f32,
    ) -> FrameBuffer {
        let mapper = ViewportMapper::new(profile);
        let mut frame = make_solid_frame(width, height, dpi_scale, [52, 48, 44, 255]);
        let modal =
            mapper.resolve_proportional_roi(width, height, dpi_scale, RoiId::DisconnectModal);

        fill_rect(&mut frame, modal, [61, 59, 57, 255]);

        let body_h = (modal.height * 70) / 100;
        let line_h = (modal.height / 24).max(3);
        for idx in 0..3u32 {
            fill_rect(
                &mut frame,
                PixelRect {
                    x: modal.x + modal.width / 8,
                    y: modal.y + (body_h * (idx + 1)) / 4,
                    width: (modal.width * 3) / 4,
                    height: line_h,
                },
                [230, 230, 232, 255],
            );
        }

        let btn_y = modal.y + body_h + (modal.height - body_h) / 5;
        let btn_h = ((modal.height - body_h) * 3) / 5;
        let btn_w = (modal.width * 34) / 100;
        fill_rect(
            &mut frame,
            PixelRect {
                x: modal.x + (modal.width * 12) / 100,
                y: btn_y,
                width: btn_w,
                height: btn_h,
            },
            [236, 236, 238, 255],
        );
        fill_rect(
            &mut frame,
            PixelRect {
                x: modal.x + (modal.width * 54) / 100,
                y: btn_y,
                width: btn_w,
                height: btn_h,
            },
            [212, 212, 216, 255],
        );

        frame
    }

    fn line(text: &str) -> RecognizedLine {
        RecognizedLine {
            text: text.to_owned(),
            rect: PixelRect {
                x: 4,
                y: 4,
                width: 120,
                height: 18,
            },
            confidence: 0.94,
        }
    }

    #[test]
    fn non_modal_frames_overlays_dark_scenes_blanks_and_1x1_invoke_zero_ocr() {
        let profile = VisionProfile::embedded_default().unwrap();
        let mapper = ViewportMapper::new(&profile);
        let recognizer = StubTextRecognizer::with_lines(vec![line("Error Code: 277")]);

        let mut frames = vec![
            make_solid_frame(1920, 1080, 1.0, [235, 195, 130, 255]),
            make_solid_frame(1920, 1080, 1.0, [68, 34, 24, 255]),
            make_solid_frame(1920, 1080, 1.0, [22, 20, 24, 255]),
            make_solid_frame(1920, 1080, 1.0, [0, 0, 0, 255]),
            make_solid_frame(1920, 1080, 1.0, [58, 58, 60, 255]),
            make_solid_frame(1920, 1080, 1.0, [255, 255, 255, 255]),
            make_solid_frame(1, 1, 1.0, [58, 58, 60, 255]),
        ];

        let mut overlays = make_solid_frame(1920, 1080, 1.0, [235, 195, 130, 255]);
        let chat = mapper.resolve_proportional_roi(1920, 1080, 1.0, RoiId::ChatOverlay);
        let lb = mapper.resolve_proportional_roi(1920, 1080, 1.0, RoiId::LeaderboardOverlay);
        fill_rect(&mut overlays, chat, [34, 34, 38, 255]);
        fill_rect(&mut overlays, lb, [34, 34, 38, 255]);
        frames.push(overlays);

        for frame in &frames {
            let res = detect_disconnect_modal(
                frame,
                &profile,
                &mapper,
                &HudAnchors::default(),
                &recognizer,
            )
            .unwrap();
            assert!(!res.is_disconnected);
            assert_eq!(res.reason, None);
            assert!(!res.modal_geometry_detected);
            assert!(!res.ocr_invoked);
            assert_eq!(
                recognizer.call_count(),
                0,
                "non-modal frame must NEVER invoke TextRecognizer (PROHIB-02, T-02-14)"
            );
        }
    }

    #[test]
    fn disconnect_modal_triggers_single_ocr_call_across_dpi_and_maps_reason() {
        let profile = VisionProfile::embedded_default().unwrap();
        let mapper = ViewportMapper::new(&profile);

        let cases = [
            (
                1920u32,
                1080u32,
                1.0f32,
                vec![line(
                    "You were kicked from this experience (Error Code: 267)",
                )],
                DisconnectReason::Error267,
            ),
            (
                2560,
                1440,
                1.5,
                vec![line(
                    "Please check your internet connection (Error Code: 277)",
                )],
                DisconnectReason::Error277,
            ),
            (
                3840,
                2160,
                1.5,
                vec![line("Failed to connect to the Game (Error Code: 279)")],
                DisconnectReason::Error279,
            ),
            (
                1280,
                720,
                1.0,
                vec![line(
                    "You were kicked from this experience: You have been idle for 20 minutes (Error Code: 278)",
                )],
                DisconnectReason::IdleKick,
            ),
            (
                1920,
                1080,
                1.0,
                vec![line("Server restarting for update")],
                DisconnectReason::Unknown,
            ),
        ];

        for (w, h, dpi, ocr_lines, expected_reason) in cases {
            let frame = make_disconnect_modal_frame(&profile, w, h, dpi);
            let recognizer = StubTextRecognizer::with_lines(ocr_lines);

            let res = detect_disconnect_modal(
                &frame,
                &profile,
                &mapper,
                &HudAnchors::default(),
                &recognizer,
            )
            .unwrap();

            assert!(
                res.is_disconnected,
                "expected disconnect detected at {w}x{h}@{dpi}, got {res:?}"
            );
            assert!(res.modal_geometry_detected);
            assert!(res.ocr_invoked);
            assert_eq!(res.reason, Some(expected_reason));
            assert!(
                res.confidence >= 0.85,
                "expected confidence >= 0.85 at {w}x{h}@{dpi}, got {res:?}"
            );
            assert_eq!(
                recognizer.call_count(),
                1,
                "modal frame must invoke TextRecognizer EXACTLY ONCE (PROHIB-02, T-02-14)"
            );
        }
    }

    #[test]
    fn classify_disconnect_text_handles_codes_keywords_priority_utf8_and_empty() {
        assert_eq!(
            classify_disconnect_text(&[line(
                "You were kicked from this experience (Error Code: 267)"
            )]),
            DisconnectReason::Error267
        );
        assert_eq!(
            classify_disconnect_text(&[line("ERROR CODE: 267")]),
            DisconnectReason::Error267
        );
        assert_eq!(
            classify_disconnect_text(&[line("You were kicked by moderator")]),
            DisconnectReason::Error267
        );

        assert_eq!(
            classify_disconnect_text(&[line(
                "Please check your internet connection (Error Code: 277)"
            )]),
            DisconnectReason::Error277
        );
        assert_eq!(
            classify_disconnect_text(&[line("  LOST   CONNECTION ")]),
            DisconnectReason::Error277
        );

        assert_eq!(
            classify_disconnect_text(&[line(
                "Failed to connect to the Game (Error Code: 279)"
            )]),
            DisconnectReason::Error279
        );
        assert_eq!(
            classify_disconnect_text(&[line("failed to connect")]),
            DisconnectReason::Error279
        );

        assert_eq!(
            classify_disconnect_text(&[line(
                "You were kicked from this experience: You have been idle for 20 minutes (Error Code: 278)"
            )]),
            DisconnectReason::IdleKick
        );
        assert_eq!(
            classify_disconnect_text(&[line("IDLE FOR 20 MINUTES")]),
            DisconnectReason::IdleKick
        );
        assert_eq!(
            classify_disconnect_text(&[line("code 278")]),
            DisconnectReason::IdleKick
        );

        assert_eq!(
            classify_disconnect_text(&[line("Session ID 12678 ended")]),
            DisconnectReason::Unknown
        );

        assert_eq!(classify_disconnect_text(&[]), DisconnectReason::Unknown);
        assert_eq!(
            classify_disconnect_text(&[line("   \t\u{00A0}\n  ")]),
            DisconnectReason::Unknown
        );
        assert_eq!(
            classify_disconnect_text(&[line("Déconnecté — ⚠️ maintenance")]),
            DisconnectReason::Unknown
        );
    }

    #[test]
    fn disconnect_ocr_integrity_mismatch_fails_closed_while_transient_errors_degrade_safely() {
        let profile = VisionProfile::embedded_default().unwrap();
        let mapper = ViewportMapper::new(&profile);
        let modal_frame = make_disconnect_modal_frame(&profile, 1920, 1080, 1.0);

        let tampered = StubTextRecognizer::failing(VisionError::ModelIntegrityMismatch);
        let err = detect_disconnect_modal(
            &modal_frame,
            &profile,
            &mapper,
            &HudAnchors::default(),
            &tampered,
        );
        assert_eq!(err, Err(VisionError::ModelIntegrityMismatch));
        assert_eq!(tampered.call_count(), 1);

        let baseline = StubTextRecognizer::with_lines(vec![line("Error Code: 277")]);
        let baseline_res = detect_disconnect_modal(
            &modal_frame,
            &profile,
            &mapper,
            &HudAnchors::default(),
            &baseline,
        )
        .unwrap();

        for transient_err in [
            VisionError::OcrFailed("stub"),
            VisionError::ModelLoadFailed("not_found"),
        ] {
            let failing = StubTextRecognizer::failing(transient_err);
            let res = detect_disconnect_modal(
                &modal_frame,
                &profile,
                &mapper,
                &HudAnchors::default(),
                &failing,
            )
            .unwrap();
            assert!(res.is_disconnected);
            assert_eq!(res.reason, Some(DisconnectReason::Unknown));
            assert!(res.modal_geometry_detected);
            assert!(res.ocr_invoked);
            assert_eq!(failing.call_count(), 1);
            assert!(res.confidence > 0.0 && res.confidence < baseline_res.confidence);
        }
    }
}
