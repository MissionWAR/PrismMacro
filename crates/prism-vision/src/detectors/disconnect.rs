//! Sub-1 ms Roblox disconnect modal geometry gate, UTF-8-safe case-insensitive text classifier,
//! and on-demand [`TextRecognizer`] orchestrator (`D-06`, `D-07`, `D-10`, `D-12`, `PROHIB-02`,
//! `T-02-14`).

use prism_ports::FrameBuffer;

use crate::ocr::{RecognizedLine, TextRecognizer};
use crate::profile::VisionProfile;
use crate::viewport::ViewportMapper;
use crate::{DisconnectReason, HudAnchors, VisionError};

/// Output of the modal-gated Roblox disconnect detector.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct DisconnectDetectionResult {
    pub is_disconnected: bool,
    pub reason: Option<DisconnectReason>,
    pub confidence: f32,
    pub modal_geometry_detected: bool,
    pub ocr_invoked: bool,
}

/// Fast sub-1 ms geometry pre-gate checking for Roblox's centered charcoal disconnect card,
/// bright bottom button bar, and dimmed exterior backdrop with zero OCR (`D-07`, `T-02-14`).
pub fn detect_disconnect_modal_geometry(
    _frame: &FrameBuffer,
    _profile: &VisionProfile,
    _mapper: &ViewportMapper<'_>,
    _anchors: &HudAnchors,
) -> (bool, f32) {
    (false, 0.0)
}

/// Classifies recognized modal lines into a typed [`DisconnectReason`] using UTF-8 scalar-safe
/// normalization and digit-boundary matching without regexes (`D-10`, `VISN-02` encoding edge).
pub fn classify_disconnect_text(_lines: &[RecognizedLine]) -> DisconnectReason {
    DisconnectReason::Unknown
}

/// Detects Roblox disconnect modals, invoking [`TextRecognizer::recognize_lines`] strictly once
/// on the tight modal text crop ONLY when [`detect_disconnect_modal_geometry`] fires (`PROHIB-02`).
pub fn detect_disconnect_modal<R: TextRecognizer>(
    _frame: &FrameBuffer,
    _profile: &VisionProfile,
    _mapper: &ViewportMapper<'_>,
    _anchors: &HudAnchors,
    _recognizer: &R,
) -> Result<DisconnectDetectionResult, VisionError> {
    Ok(DisconnectDetectionResult::default())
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
        // Dimmed backdrop (luma ~ 48 <= 110)
        let mut frame = make_solid_frame(width, height, dpi_scale, [52, 48, 44, 255]);
        let modal = mapper.resolve_proportional_roi(width, height, dpi_scale, RoiId::DisconnectModal);

        // Centered Roblox charcoal card (#393B3D -> BGRA [61, 59, 57, 255], luma ~ 59)
        fill_rect(&mut frame, modal, [61, 59, 57, 255]);

        // Light interior text strokes in upper/middle body band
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

        // Bright white/light-gray bottom Reconnect / Leave button bar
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

        // Normal day & night frames, dark cave, uniform black/charcoal/white screens, 1x1
        let mut frames = vec![
            make_solid_frame(1920, 1080, 1.0, [235, 195, 130, 255]),
            make_solid_frame(1920, 1080, 1.0, [68, 34, 24, 255]),
            make_solid_frame(1920, 1080, 1.0, [22, 20, 24, 255]),
            make_solid_frame(1920, 1080, 1.0, [0, 0, 0, 255]),
            make_solid_frame(1920, 1080, 1.0, [58, 58, 60, 255]),
            make_solid_frame(1920, 1080, 1.0, [255, 255, 255, 255]),
            make_solid_frame(1, 1, 1.0, [58, 58, 60, 255]),
        ];

        // Frame with open chat + leaderboard overlays (non-modal)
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
                vec![line("You were kicked from this experience (Error Code: 267)")],
                DisconnectReason::Error267,
            ),
            (
                2560,
                1440,
                1.5,
                vec![line("Please check your internet connection (Error Code: 277)")],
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

        // IdleKick takes strict priority over generic "kicked"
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

        // Digit boundary prevents false match inside longer numbers
        assert_eq!(
            classify_disconnect_text(&[line("Session ID 12678 ended")]),
            DisconnectReason::Unknown
        );

        // Empty, whitespace-only, and multi-byte UTF-8 inputs never panic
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

        // Tampered model weights MUST fail closed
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

        // Transient OCR / missing-model failures degrade safely to Unknown with reduced confidence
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
