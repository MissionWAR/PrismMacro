//! Pure OS-agnostic perception types, frame validation, and vision pipeline traits.

pub mod color;
pub mod debounce;
pub mod detectors;
pub mod ocr;
pub mod perturb;
pub mod profile;
pub mod quest_log;
pub mod scrub;
pub mod viewport;

pub use color::Hsv;
pub use debounce::{DEFAULT_BAG_FULL_THRESHOLD_PCT, DebounceConfig, DebouncedVisionPipeline};
pub use detectors::{
    AnchorDetectionResult, DeathDetectionResult, DefaultVisionPipeline, DisconnectDetectionResult,
    HasteDetectionResult, HiveBalloonDetection, HivePromptDetection, PollenDetectionResult,
    classify_disconnect_text,
};
pub use ocr::{
    NormalizedObjective, OcrModelPaths, OcrsRecognizer, PreprocessConfig, ProgressCounts,
    QuestBearId, QuestDictionary, RecognizedLine, StubTextRecognizer, TextRecognizer, V1Bear,
};
pub use perturb::{
    BrightnessContrastParams, DEFAULT_PERTURB_SEED, JitterParams, MAX_JITTER_PX, NightTintParams,
    OcclusionKind, PerturbationPresetConfig, PerturbationSpec, apply_brightness_contrast,
    apply_hud_occlusion, apply_night_tint, apply_perturbation, apply_positional_jitter,
    generate_seeded_perturbations,
};
pub use profile::{
    AnchorKind, HueRange, MAX_VISION_TOML_BYTES, NormalizedRoi, RoiId,
    VISION_PROFILE_SCHEMA_VERSION, VisionProfile,
};
pub use quest_log::{
    DEFAULT_MAX_QUEST_SCAN_FRAMES, DEFAULT_MIN_OVERLAP_ROWS, MAX_STITCHED_STRIP_HEIGHT_PX,
    ParsedObjective, ParsedQuest, ParsedQuestLog, QuestLogStitcher, QuestStitchConfig, SeamMatch,
    StitchResult, StitchedStripSegment, compute_row_signature, crop_quest_panel_excluding_scrollbar,
    find_vertical_seam_ncc, is_panel_crop_plateau, measure_visual_progress_bar, panel_crop_mad,
    stitch_panel_crops,
};
pub use scrub::{
    DEFAULT_PII_MASK_BGRA, DEFAULT_PII_MASK_RGBA, DEFAULT_SCRUB_PADDING_PX,
    MAX_SCRUB_IMAGE_DIMENSION, MAX_SCRUB_PNG_BYTES, ScrubConfig, ScrubError, ScrubReport,
    reject_if_symlink_flag, resolve_pii_zones, scrub_frame_buffer, scrub_png_file,
    scrub_rgba_image, validate_scrub_path, verify_frame_pii_zones_masked,
    verify_rgba_pii_zones_masked,
};
pub use viewport::ViewportMapper;

use prism_ports::FrameBuffer;
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Axis-aligned pixel rectangle within a captured frame (`x`, `y` at top-left).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PixelRect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

impl PixelRect {
    /// Exclusive right edge (`x + width`), saturating at `u32::MAX`.
    pub const fn right(&self) -> u32 {
        self.x.saturating_add(self.width)
    }

    /// Exclusive bottom edge (`y + height`), saturating at `u32::MAX`.
    pub const fn bottom(&self) -> u32 {
        self.y.saturating_add(self.height)
    }

    /// Returns `true` when either width or height is zero.
    pub const fn is_empty(&self) -> bool {
        self.width == 0 || self.height == 0
    }

    /// Area in pixels without 32-bit overflow.
    pub const fn area(&self) -> u64 {
        (self.width as u64) * (self.height as u64)
    }

    /// Clamps this rectangle safely within `[0, frame_width) x [0, frame_height)`.
    pub fn clamp_to(&self, frame_width: u32, frame_height: u32) -> Self {
        if frame_width == 0 || frame_height == 0 {
            return Self::default();
        }
        let x = self.x.min(frame_width);
        let y = self.y.min(frame_height);
        let right = self.right().min(frame_width);
        let bottom = self.bottom().min(frame_height);
        Self {
            x,
            y,
            width: right.saturating_sub(x),
            height: bottom.saturating_sub(y),
        }
    }
}

/// Typed Roblox disconnect modal classification extracted from frame analysis (`D-10`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DisconnectReason {
    Error267,
    Error277,
    Error279,
    IdleKick,
    Unknown,
}

/// Typed `[E]` hive interaction prompt state (`D-10`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum HivePromptKind {
    #[default]
    None,
    ClaimHive,
    MakeHoney,
}

/// Detected client-relative HUD anchor bounding boxes (`D-10`, `D-12`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct HudAnchors {
    pub topbar: Option<PixelRect>,
    pub pollen_bar: Option<PixelRect>,
    pub quest_panel: Option<PixelRect>,
}

/// Per-signal confidence scores in `0.0..=1.0` (`D-10`, `D-12`).
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct SignalConfidences {
    pub hud_anchors: f32,
    pub bag_fill: f32,
    pub hive_prompt: f32,
    pub hive_balloon: f32,
    pub haste_stacks: f32,
    pub is_dead: f32,
    pub disconnect: f32,
}

fn clamp_unit_confidence(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

impl SignalConfidences {
    /// Returns a copy with every confidence sanitized to finite `0.0..=1.0`.
    pub fn clamped(self) -> Self {
        Self {
            hud_anchors: clamp_unit_confidence(self.hud_anchors),
            bag_fill: clamp_unit_confidence(self.bag_fill),
            hive_prompt: clamp_unit_confidence(self.hive_prompt),
            hive_balloon: clamp_unit_confidence(self.hive_balloon),
            haste_stacks: clamp_unit_confidence(self.haste_stacks),
            is_dead: clamp_unit_confidence(self.is_dead),
            disconnect: clamp_unit_confidence(self.disconnect),
        }
    }

    /// Scales all signal confidences by `factor` (sanitized to `0.0..=1.0`) for graceful
    /// anchor-loss fallback (`D-12`).
    pub fn scale_by(self, factor: f32) -> Self {
        let f = clamp_unit_confidence(factor);
        let base = self.clamped();
        Self {
            hud_anchors: clamp_unit_confidence(base.hud_anchors * f),
            bag_fill: clamp_unit_confidence(base.bag_fill * f),
            hive_prompt: clamp_unit_confidence(base.hive_prompt * f),
            hive_balloon: clamp_unit_confidence(base.hive_balloon * f),
            haste_stacks: clamp_unit_confidence(base.haste_stacks * f),
            is_dead: clamp_unit_confidence(base.is_dead * f),
            disconnect: clamp_unit_confidence(base.disconnect * f),
        }
    }
}

/// Structured perception snapshot extracted from a single `FrameBuffer` (`D-10`, `D-12`).
///
/// Preserves all 7 Phase 1 fields backwards-compatibly while exposing Phase 2 HUD anchors,
/// overlay hygiene flags, typed disconnect/hive prompts, hive balloon presence, and per-signal
/// confidence scores.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct GameFacts {
    pub bag_fill_pct: f32,
    pub is_converting: bool,
    pub hive_slot: Option<u8>,
    pub is_disconnected: bool,
    pub is_dead: bool,
    pub haste_stacks: u8,
    pub frame_timestamp_ms: u64,
    pub disconnect_reason: Option<DisconnectReason>,
    pub hive_prompt: HivePromptKind,
    pub hive_balloon_present: bool,
    pub hud_anchors_detected: bool,
    pub hud_anchors: HudAnchors,
    pub chat_open: bool,
    pub leaderboard_open: bool,
    pub confidences: SignalConfidences,
}

/// Errors produced while validating frames, loading declarative vision assets, or running OCR.
///
/// Deliberately omits raw filesystem paths or OS error strings so upstream IPC mappings never
/// leak host usernames or local directories (`T-02-03`).
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum VisionError {
    #[error("invalid frame dimensions: {width}x{height} (both dimensions must be non-zero)")]
    InvalidFrameDimensions { width: u32, height: u32 },
    #[error("invalid BGRA pixel buffer length: expected {expected} bytes, got {actual}")]
    InvalidPixelBufferLen { expected: usize, actual: usize },
    #[error("invalid DPI scale: {reason}")]
    InvalidDpiScale { reason: &'static str },
    #[error("invalid vision profile: {0}")]
    InvalidProfile(&'static str),
    #[error("invalid quest dictionary: {0}")]
    InvalidDictionary(&'static str),
    #[error("OCR model SHA-256 integrity verification failed")]
    ModelIntegrityMismatch,
    #[error("OCR model load failed: {0}")]
    ModelLoadFailed(&'static str),
    #[error("OCR inference failed: {0}")]
    OcrFailed(&'static str),
}

/// Validates BGRA8 `FrameBuffer` dimensions, `dpi_scale`, and exact `4 * W * H` byte length
/// using overflow-safe arithmetic (`T-02-01`).
pub fn validate_frame_buffer(frame: &FrameBuffer) -> Result<(), VisionError> {
    if frame.width == 0 || frame.height == 0 {
        return Err(VisionError::InvalidFrameDimensions {
            width: frame.width,
            height: frame.height,
        });
    }

    if !frame.dpi_scale.is_finite() {
        return Err(VisionError::InvalidDpiScale {
            reason: "non_finite",
        });
    }

    if frame.dpi_scale <= 0.0 {
        return Err(VisionError::InvalidDpiScale {
            reason: "non_positive",
        });
    }

    let expected = (frame.width as usize)
        .checked_mul(frame.height as usize)
        .and_then(|pixels| pixels.checked_mul(4))
        .ok_or(VisionError::InvalidFrameDimensions {
            width: frame.width,
            height: frame.height,
        })?;

    if frame.bgra_pixels.len() != expected {
        return Err(VisionError::InvalidPixelBufferLen {
            expected,
            actual: frame.bgra_pixels.len(),
        });
    }

    Ok(())
}

/// Pure OS-agnostic perception pipeline converting a `FrameBuffer` into `GameFacts`.
pub trait VisionPipeline: Send {
    fn analyze(&mut self, frame: &FrameBuffer) -> Result<GameFacts, VisionError>;
}

/// Deterministic vision boundary stub validating BGRA frame invariants offline.
#[derive(Debug, Clone, Default)]
pub struct StubVisionPipeline;

impl StubVisionPipeline {
    pub fn new() -> Self {
        Self
    }
}

impl VisionPipeline for StubVisionPipeline {
    fn analyze(&mut self, frame: &FrameBuffer) -> Result<GameFacts, VisionError> {
        validate_frame_buffer(frame)?;

        Ok(GameFacts {
            frame_timestamp_ms: frame.captured_at_ms,
            ..GameFacts::default()
        })
    }
}

#[cfg(test)]
mod tests {
    use prism_ports::FrameBuffer;

    use super::*;

    #[test]
    fn stub_vision_pipeline_analyzes_valid_bgra_frame_end_to_end() {
        let mut pipeline = StubVisionPipeline::new();
        let frame = FrameBuffer {
            width: 16,
            height: 8,
            dpi_scale: 1.25,
            captured_at_ms: 42_500,
            bgra_pixels: vec![0u8; 16 * 8 * 4],
        };

        let facts = pipeline.analyze(&frame).unwrap();
        assert_eq!(facts.frame_timestamp_ms, 42_500);
        assert_eq!(facts.bag_fill_pct, 0.0);
        assert!(!facts.is_converting);
        assert_eq!(facts.hive_slot, None);
        assert!(!facts.is_disconnected);
        assert!(!facts.is_dead);
        assert_eq!(facts.haste_stacks, 0);
        assert_eq!(facts.disconnect_reason, None);
        assert_eq!(facts.hive_prompt, HivePromptKind::None);
        assert!(!facts.hive_balloon_present);
        assert!(!facts.hud_anchors_detected);
        assert_eq!(facts.hud_anchors, HudAnchors::default());
        assert!(!facts.chat_open);
        assert!(!facts.leaderboard_open);
        assert_eq!(facts.confidences, SignalConfidences::default());
    }

    #[test]
    fn validate_frame_buffer_rejects_zero_dims_overflow_wrong_len_and_bad_dpi() {
        let zero_dim = FrameBuffer {
            width: 0,
            height: 10,
            dpi_scale: 1.0,
            captured_at_ms: 100,
            bgra_pixels: Vec::new(),
        };
        assert_eq!(
            validate_frame_buffer(&zero_dim),
            Err(VisionError::InvalidFrameDimensions {
                width: 0,
                height: 10,
            })
        );

        let zero_both = FrameBuffer {
            width: 0,
            height: 0,
            dpi_scale: 1.0,
            captured_at_ms: 100,
            bgra_pixels: Vec::new(),
        };
        assert_eq!(
            validate_frame_buffer(&zero_both),
            Err(VisionError::InvalidFrameDimensions {
                width: 0,
                height: 0,
            })
        );

        let overflow = FrameBuffer {
            width: u32::MAX,
            height: u32::MAX,
            dpi_scale: 1.0,
            captured_at_ms: 100,
            bgra_pixels: Vec::new(),
        };
        assert_eq!(
            validate_frame_buffer(&overflow),
            Err(VisionError::InvalidFrameDimensions {
                width: u32::MAX,
                height: u32::MAX,
            })
        );

        let wrong_len = FrameBuffer {
            width: 4,
            height: 4,
            dpi_scale: 1.0,
            captured_at_ms: 200,
            bgra_pixels: vec![0u8; 10],
        };
        assert_eq!(
            validate_frame_buffer(&wrong_len),
            Err(VisionError::InvalidPixelBufferLen {
                expected: 64,
                actual: 10,
            })
        );

        for (dpi_scale, expected_reason) in [
            (f32::NAN, "non_finite"),
            (f32::INFINITY, "non_finite"),
            (f32::NEG_INFINITY, "non_finite"),
            (0.0, "non_positive"),
            (-1.25, "non_positive"),
        ] {
            let bad_dpi = FrameBuffer {
                width: 1,
                height: 1,
                dpi_scale,
                captured_at_ms: 300,
                bgra_pixels: vec![0u8; 4],
            };
            assert_eq!(
                validate_frame_buffer(&bad_dpi),
                Err(VisionError::InvalidDpiScale {
                    reason: expected_reason,
                })
            );
        }

        // Valid tiny 1x1 frame passes cleanly
        let tiny = FrameBuffer {
            width: 1,
            height: 1,
            dpi_scale: 1.0,
            captured_at_ms: 400,
            bgra_pixels: vec![10, 20, 30, 255],
        };
        assert_eq!(validate_frame_buffer(&tiny), Ok(()));
    }

    #[test]
    fn pixel_rect_clamp_to_handles_bounds_overflow_and_1x1_frames() {
        let oversized = PixelRect {
            x: 0,
            y: 0,
            width: 200,
            height: 100,
        };
        assert_eq!(
            oversized.clamp_to(1, 1),
            PixelRect {
                x: 0,
                y: 0,
                width: 1,
                height: 1,
            }
        );

        let saturating = PixelRect {
            x: u32::MAX - 2,
            y: 5,
            width: u32::MAX,
            height: 100,
        };
        assert_eq!(saturating.right(), u32::MAX);
        assert_eq!(
            saturating.clamp_to(1920, 1080),
            PixelRect {
                x: 1920,
                y: 5,
                width: 0,
                height: 100,
            }
        );
        assert!(saturating.clamp_to(1920, 1080).is_empty());

        let partial = PixelRect {
            x: 90,
            y: 80,
            width: 50,
            height: 40,
        };
        let clamped = partial.clamp_to(100, 100);
        assert_eq!(
            clamped,
            PixelRect {
                x: 90,
                y: 80,
                width: 10,
                height: 20,
            }
        );
        assert_eq!(clamped.area(), 200);
        assert_eq!(clamped.right(), 100);
        assert_eq!(clamped.bottom(), 100);
        assert_eq!(partial.clamp_to(0, 100), PixelRect::default());
    }

    #[test]
    fn signal_confidences_clamped_and_scale_by_sanitize_non_finite_values() {
        let raw = SignalConfidences {
            hud_anchors: 1.5,
            bag_fill: -0.25,
            hive_prompt: f32::NAN,
            hive_balloon: f32::INFINITY,
            haste_stacks: 0.8,
            is_dead: f32::NEG_INFINITY,
            disconnect: 0.5,
        };

        let clamped = raw.clamped();
        assert_eq!(clamped.hud_anchors, 1.0);
        assert_eq!(clamped.bag_fill, 0.0);
        assert_eq!(clamped.hive_prompt, 0.0);
        assert_eq!(clamped.hive_balloon, 0.0);
        assert_eq!(clamped.haste_stacks, 0.8);
        assert_eq!(clamped.is_dead, 0.0);
        assert_eq!(clamped.disconnect, 0.5);

        let scaled = clamped.scale_by(0.5);
        assert_eq!(scaled.hud_anchors, 0.5);
        assert_eq!(scaled.haste_stacks, 0.4);
        assert_eq!(scaled.disconnect, 0.25);

        let nan_scaled = clamped.scale_by(f32::NAN);
        assert_eq!(nan_scaled, SignalConfidences::default());
    }
}
