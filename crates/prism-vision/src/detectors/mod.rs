//! Sub-5 ms non-OCR HUD detectors and stateless [`DefaultVisionPipeline`] (`D-07`, `D-11`).

pub mod anchors;
pub mod hive;
pub mod pollen;

pub use anchors::{AnchorDetectionResult, detect_hud_anchors_and_hygiene};
pub use hive::{
    HiveBalloonDetection, HivePromptDetection, detect_hive_balloon, detect_hive_prompt,
};
pub use pollen::{PollenDetectionResult, detect_pollen_fill};
