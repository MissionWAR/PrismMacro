//! Sub-5 ms non-OCR HUD detectors and stateless [`DefaultVisionPipeline`] (`D-07`, `D-11`).

pub mod anchors;

pub use anchors::{AnchorDetectionResult, detect_hud_anchors_and_hygiene};
