//! Sub-5 ms non-OCR HUD detectors and stateless [`DefaultVisionPipeline`] (`D-07`, `D-11`).

pub mod anchors;
pub mod death;
pub mod disconnect;
pub mod haste;
pub mod hive;
pub mod pollen;

pub use anchors::{AnchorDetectionResult, detect_hud_anchors_and_hygiene};
pub use death::{DeathDetectionResult, detect_character_death};
pub use disconnect::{
    DisconnectDetectionResult, classify_disconnect_text, detect_disconnect_modal,
    detect_disconnect_modal_geometry,
};
pub use haste::{HasteDetectionResult, detect_haste_stacks};
pub use hive::{
    HiveBalloonDetection, HivePromptDetection, detect_hive_balloon, detect_hive_prompt,
};
pub use pollen::{PollenDetectionResult, detect_pollen_fill};

use prism_ports::FrameBuffer;

use crate::ocr::{StubTextRecognizer, TextRecognizer};
use crate::profile::VisionProfile;
use crate::viewport::ViewportMapper;
use crate::{GameFacts, SignalConfidences, VisionError, VisionPipeline, validate_frame_buffer};

/// Stateless per-frame BSS perception pipeline backed by declarative [`VisionProfile`] geometry
/// and sub-5 ms non-OCR core HUD detectors (`D-07`, `D-11`, `D-12`).
///
/// Holds a generic [`TextRecognizer`] seam for on-demand disconnect modal OCR without ever
/// invoking neural OCR during core per-tick HUD analysis (`PROHIB-02`).
#[derive(Debug)]
pub struct DefaultVisionPipeline<R: TextRecognizer = StubTextRecognizer> {
    profile: VisionProfile,
    recognizer: R,
}

impl DefaultVisionPipeline<StubTextRecognizer> {
    /// Constructs a pipeline using the embedded default [`VisionProfile`] and a no-op stub recognizer.
    pub fn embedded_default() -> Result<Self, VisionError> {
        Ok(Self::with_profile(VisionProfile::embedded_default()?))
    }

    /// Constructs a pipeline using a custom [`VisionProfile`] and a no-op stub recognizer.
    pub fn with_profile(profile: VisionProfile) -> Self {
        Self {
            profile,
            recognizer: StubTextRecognizer::new(),
        }
    }
}

impl<R: TextRecognizer> DefaultVisionPipeline<R> {
    /// Constructs a pipeline using the embedded default [`VisionProfile`] and `recognizer`.
    pub fn with_recognizer(recognizer: R) -> Result<Self, VisionError> {
        Ok(Self::with_profile_and_recognizer(
            VisionProfile::embedded_default()?,
            recognizer,
        ))
    }

    /// Constructs a pipeline using a custom [`VisionProfile`] and `recognizer`.
    pub fn with_profile_and_recognizer(profile: VisionProfile, recognizer: R) -> Self {
        Self {
            profile,
            recognizer,
        }
    }

    /// Returns a reference to the active declarative [`VisionProfile`].
    pub fn profile(&self) -> &VisionProfile {
        &self.profile
    }

    /// Returns a reference to the configured [`TextRecognizer`] seam.
    pub fn recognizer(&self) -> &R {
        &self.recognizer
    }
}

impl<R: TextRecognizer> VisionPipeline for DefaultVisionPipeline<R> {
    fn analyze(&mut self, frame: &FrameBuffer) -> Result<GameFacts, VisionError> {
        validate_frame_buffer(frame)?;

        let mapper = ViewportMapper::new(&self.profile);

        // Strictly non-OCR core HUD perception path (zero TextRecognizer calls, D-07, PROHIB-02).
        let anchor_res = anchors::detect_hud_anchors_and_hygiene(frame, &self.profile, &mapper);
        let pollen_res =
            pollen::detect_pollen_fill(frame, &self.profile, &mapper, &anchor_res.anchors);
        let prompt_res =
            hive::detect_hive_prompt(frame, &self.profile, &mapper, &anchor_res.anchors);
        let balloon_res =
            hive::detect_hive_balloon(frame, &self.profile, &mapper, &anchor_res.anchors);
        let haste_res =
            haste::detect_haste_stacks(frame, &self.profile, &mapper, &anchor_res.anchors);
        let death_res =
            death::detect_character_death(frame, &self.profile, &mapper, &anchor_res.anchors);
        // Modal-gated disconnect detector: invokes TextRecognizer strictly once ONLY when the
        // sub-1 ms centered charcoal modal geometry gate fires (D-06, D-07, PROHIB-02, T-02-14).
        let disconnect_res = disconnect::detect_disconnect_modal(
            frame,
            &self.profile,
            &mapper,
            &anchor_res.anchors,
            &self.recognizer,
        )?;

        let mut confidences = SignalConfidences {
            hud_anchors: anchor_res.confidence,
            bag_fill: pollen_res.confidence,
            hive_prompt: prompt_res.confidence,
            hive_balloon: balloon_res.confidence,
            haste_stacks: haste_res.confidence,
            is_dead: death_res.confidence,
            disconnect: disconnect_res.confidence,
        }
        .clamped();

        // Enforce anchor-loss confidence ceiling across anchor-dependent HUD signals when primary
        // anchors are absent or occluded (D-12). Disconnect modals intentionally dim the backdrop
        // behind a centered dialog so their modal confidence is preserved when geometry fires.
        if !anchor_res.hud_anchors_detected {
            let ceiling = self.profile.anchor_loss_confidence_scale.clamp(0.0, 1.0);
            confidences.hud_anchors = confidences.hud_anchors.min(ceiling);
            confidences.bag_fill = confidences.bag_fill.min(ceiling);
            confidences.hive_prompt = confidences.hive_prompt.min(ceiling);
            confidences.hive_balloon = confidences.hive_balloon.min(ceiling);
            confidences.haste_stacks = confidences.haste_stacks.min(ceiling);
            confidences.is_dead = confidences.is_dead.min(ceiling);
            if !disconnect_res.is_disconnected {
                confidences.disconnect = confidences.disconnect.min(ceiling);
            }
        }

        Ok(GameFacts {
            bag_fill_pct: pollen_res.bag_fill_pct,
            is_converting: false,
            hive_slot: None,
            is_disconnected: disconnect_res.is_disconnected,
            is_dead: death_res.is_dead,
            haste_stacks: haste_res.haste_stacks,
            frame_timestamp_ms: frame.captured_at_ms,
            disconnect_reason: disconnect_res.reason,
            hive_prompt: prompt_res.prompt,
            hive_balloon_present: balloon_res.present,
            hud_anchors_detected: anchor_res.hud_anchors_detected,
            hud_anchors: anchor_res.anchors,
            chat_open: anchor_res.chat_open,
            leaderboard_open: anchor_res.leaderboard_open,
            confidences,
        })
    }
}
