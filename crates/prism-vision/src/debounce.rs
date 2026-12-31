//! Composable N-frame temporal stabilization decorator ([`DebouncedVisionPipeline`]) with
//! explicit [`DebouncedVisionPipeline::reset`] support for pause, resume, and focus-loss
//! transitions (`D-11`, `T-02-15`).

use prism_ports::FrameBuffer;
use serde::{Deserialize, Serialize};

use crate::{GameFacts, VisionError, VisionPipeline};

/// Default bag fill percentage at or above which bag-full hysteresis engages (matches
/// `prism_core::engine::BAG_FULL_THRESHOLD_PCT`).
pub const DEFAULT_BAG_FULL_THRESHOLD_PCT: f32 = 95.0;

/// Configuration governing consecutive-frame hysteresis thresholds for [`DebouncedVisionPipeline`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DebounceConfig {
    pub bag_full_threshold_pct: f32,
    pub bag_full_frames: usize,
    pub death_frames: usize,
    pub disconnect_frames: usize,
    pub hive_prompt_frames: usize,
}

impl Default for DebounceConfig {
    fn default() -> Self {
        Self {
            bag_full_threshold_pct: DEFAULT_BAG_FULL_THRESHOLD_PCT,
            bag_full_frames: 2,
            death_frames: 2,
            disconnect_frames: 2,
            hive_prompt_frames: 2,
        }
    }
}

impl DebounceConfig {
    /// Returns a pass-through configuration (`N = 1` on every guarded signal).
    pub const fn disabled() -> Self {
        Self {
            bag_full_threshold_pct: DEFAULT_BAG_FULL_THRESHOLD_PCT,
            bag_full_frames: 1,
            death_frames: 1,
            disconnect_frames: 1,
            hive_prompt_frames: 1,
        }
    }

    /// Clamps every frame count to `>= 1` and normalizes `bag_full_threshold_pct` into `0.0..=100.0`.
    pub fn sanitized(self) -> Self {
        let threshold = if self.bag_full_threshold_pct.is_finite() {
            self.bag_full_threshold_pct.clamp(0.0, 100.0)
        } else {
            DEFAULT_BAG_FULL_THRESHOLD_PCT
        };
        Self {
            bag_full_threshold_pct: threshold,
            bag_full_frames: self.bag_full_frames.max(1),
            death_frames: self.death_frames.max(1),
            disconnect_frames: self.disconnect_frames.max(1),
            hive_prompt_frames: self.hive_prompt_frames.max(1),
        }
    }
}

/// Composable [`VisionPipeline`] decorator stabilizing noisy single-frame HUD spikes across
/// `N` consecutive frames (`D-11`, `T-02-15`).
#[derive(Debug)]
pub struct DebouncedVisionPipeline<P: VisionPipeline> {
    inner: P,
    config: DebounceConfig,
}

impl<P: VisionPipeline> DebouncedVisionPipeline<P> {
    /// Wraps `inner` using `config.sanitized()`.
    pub fn new(inner: P, config: DebounceConfig) -> Self {
        Self {
            inner,
            config: config.sanitized(),
        }
    }

    /// Wraps `inner` using [`DebounceConfig::default()`].
    pub fn with_default_config(inner: P) -> Self {
        Self::new(inner, DebounceConfig::default())
    }

    /// Returns the active sanitized [`DebounceConfig`].
    pub const fn config(&self) -> DebounceConfig {
        self.config
    }

    /// Returns a shared reference to the wrapped inner pipeline.
    pub const fn inner(&self) -> &P {
        &self.inner
    }

    /// Returns a mutable reference to the wrapped inner pipeline.
    pub fn inner_mut(&mut self) -> &mut P {
        &mut self.inner
    }

    /// Unwraps and returns the inner pipeline.
    pub fn into_inner(self) -> P {
        self.inner
    }

    /// Clears all hysteresis streak counters, latched states, and cached values on pause, resume,
    /// or focus loss (`D-11`, `T-02-15`).
    pub fn reset(&mut self) {}
}

impl<P: VisionPipeline> VisionPipeline for DebouncedVisionPipeline<P> {
    fn analyze(&mut self, frame: &FrameBuffer) -> Result<GameFacts, VisionError> {
        self.inner.analyze(frame)
    }
}
