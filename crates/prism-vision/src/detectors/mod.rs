//! Sub-5 ms non-OCR HUD detectors and stateless [`DefaultVisionPipeline`] (`D-07`, `D-11`).

pub mod anchors;
pub mod hive;
pub mod pollen;

pub use anchors::{AnchorDetectionResult, detect_hud_anchors_and_hygiene};
pub use hive::{
    HiveBalloonDetection, HivePromptDetection, detect_hive_balloon, detect_hive_prompt,
};
pub use pollen::{PollenDetectionResult, detect_pollen_fill};

use prism_ports::FrameBuffer;

use crate::ocr::{StubTextRecognizer, TextRecognizer};
use crate::profile::VisionProfile;
use crate::{GameFacts, VisionError, VisionPipeline};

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
    fn analyze(&mut self, _frame: &FrameBuffer) -> Result<GameFacts, VisionError> {
        Ok(GameFacts::default())
    }
}
