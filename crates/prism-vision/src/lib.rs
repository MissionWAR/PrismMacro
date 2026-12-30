use prism_ports::FrameBuffer;
use thiserror::Error;

/// Structured perception snapshot extracted from a single `FrameBuffer`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GameFacts {
    pub bag_fill_pct: f32,
    pub is_converting: bool,
    pub hive_slot: Option<u8>,
    pub is_disconnected: bool,
    pub is_dead: bool,
    pub haste_stacks: u8,
    pub frame_timestamp_ms: u64,
}

/// Errors produced while validating or analyzing a `FrameBuffer`.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum VisionError {
    #[error("invalid frame dimensions: {width}x{height} (both dimensions must be non-zero)")]
    InvalidFrameDimensions { width: u32, height: u32 },
    #[error("invalid BGRA pixel buffer length: expected {expected} bytes, got {actual}")]
    InvalidPixelBufferLen { expected: usize, actual: usize },
}

/// Pure OS-agnostic perception pipeline converting a `FrameBuffer` into `GameFacts`.
pub trait VisionPipeline: Send {
    fn analyze(&mut self, frame: &FrameBuffer) -> Result<GameFacts, VisionError>;
}

/// Deterministic Phase 1 vision boundary stub validating BGRA frame invariants offline.
#[derive(Debug, Clone, Default)]
pub struct StubVisionPipeline;

impl StubVisionPipeline {
    pub fn new() -> Self {
        Self
    }
}

impl VisionPipeline for StubVisionPipeline {
    fn analyze(&mut self, frame: &FrameBuffer) -> Result<GameFacts, VisionError> {
        if frame.width == 0 || frame.height == 0 {
            return Err(VisionError::InvalidFrameDimensions {
                width: frame.width,
                height: frame.height,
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
    }

    #[test]
    fn stub_vision_pipeline_rejects_malformed_frames() {
        let mut pipeline = StubVisionPipeline::new();

        let zero_dim_frame = FrameBuffer {
            width: 0,
            height: 10,
            dpi_scale: 1.0,
            captured_at_ms: 100,
            bgra_pixels: Vec::new(),
        };
        assert_eq!(
            pipeline.analyze(&zero_dim_frame),
            Err(VisionError::InvalidFrameDimensions {
                width: 0,
                height: 10,
            })
        );

        let wrong_len_frame = FrameBuffer {
            width: 4,
            height: 4,
            dpi_scale: 1.0,
            captured_at_ms: 200,
            bgra_pixels: vec![0u8; 10],
        };
        assert_eq!(
            pipeline.analyze(&wrong_len_frame),
            Err(VisionError::InvalidPixelBufferLen {
                expected: 64,
                actual: 10,
            })
        );
    }
}
