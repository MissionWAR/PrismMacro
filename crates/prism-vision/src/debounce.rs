//! Composable N-frame temporal stabilization decorator ([`DebouncedVisionPipeline`]) with
//! explicit [`DebouncedVisionPipeline::reset`] support for pause, resume, and focus-loss
//! transitions (`D-11`, `T-02-15`).

use prism_ports::FrameBuffer;
use serde::{Deserialize, Serialize};

use crate::{DisconnectReason, GameFacts, HivePromptKind, VisionError, VisionPipeline};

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

#[derive(Debug, Clone, Copy, Default)]
struct BoolHysteresis {
    latched: bool,
    streak: usize,
}

impl BoolHysteresis {
    fn update(&mut self, raw: bool, required_frames: usize) -> bool {
        let required = required_frames.max(1);
        if raw == self.latched {
            self.streak = 0;
        } else {
            self.streak = self.streak.saturating_add(1);
            if self.streak >= required {
                self.latched = raw;
                self.streak = 0;
            }
        }
        self.latched
    }

    fn reset(&mut self) {
        self.latched = false;
        self.streak = 0;
    }
}

/// Composable [`VisionPipeline`] decorator stabilizing noisy single-frame HUD spikes across
/// `N` consecutive frames (`D-11`, `T-02-15`).
#[derive(Debug)]
pub struct DebouncedVisionPipeline<P: VisionPipeline> {
    inner: P,
    config: DebounceConfig,
    bag_full: BoolHysteresis,
    last_non_full_bag_pct: f32,
    death: BoolHysteresis,
    disconnect: BoolHysteresis,
    latched_disconnect_reason: Option<DisconnectReason>,
    hive_prompt_latched: HivePromptKind,
    hive_prompt_candidate: Option<HivePromptKind>,
    hive_prompt_streak: usize,
}

impl<P: VisionPipeline> DebouncedVisionPipeline<P> {
    /// Wraps `inner` using `config.sanitized()`.
    pub fn new(inner: P, config: DebounceConfig) -> Self {
        Self {
            inner,
            config: config.sanitized(),
            bag_full: BoolHysteresis::default(),
            last_non_full_bag_pct: 0.0,
            death: BoolHysteresis::default(),
            disconnect: BoolHysteresis::default(),
            latched_disconnect_reason: None,
            hive_prompt_latched: HivePromptKind::None,
            hive_prompt_candidate: None,
            hive_prompt_streak: 0,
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
    pub fn reset(&mut self) {
        self.bag_full.reset();
        self.last_non_full_bag_pct = 0.0;
        self.death.reset();
        self.disconnect.reset();
        self.latched_disconnect_reason = None;
        self.hive_prompt_latched = HivePromptKind::None;
        self.hive_prompt_candidate = None;
        self.hive_prompt_streak = 0;
    }

    fn apply_bag_full_hysteresis(&mut self, facts: &mut GameFacts) {
        let threshold = self.config.bag_full_threshold_pct;
        let non_full_cap = (threshold - 0.1).max(0.0);
        let raw_full = facts.bag_fill_pct.is_finite() && facts.bag_fill_pct >= threshold;

        if !raw_full && facts.bag_fill_pct.is_finite() {
            self.last_non_full_bag_pct = facts.bag_fill_pct.clamp(0.0, non_full_cap);
        }

        let latched = self.bag_full.update(raw_full, self.config.bag_full_frames);
        if latched {
            facts.bag_fill_pct = if facts.bag_fill_pct.is_finite() {
                facts.bag_fill_pct.max(threshold)
            } else {
                threshold
            };
        } else if raw_full {
            facts.bag_fill_pct = self.last_non_full_bag_pct.min(non_full_cap);
        }
    }

    fn apply_disconnect_hysteresis(&mut self, facts: &mut GameFacts) {
        let raw_disc = facts.is_disconnected;
        let raw_reason = facts.disconnect_reason;
        let latched = self
            .disconnect
            .update(raw_disc, self.config.disconnect_frames);

        if latched {
            if raw_disc
                && let Some(reason) = raw_reason
                && (self.latched_disconnect_reason.is_none()
                    || self.latched_disconnect_reason == Some(DisconnectReason::Unknown)
                    || reason != DisconnectReason::Unknown)
            {
                self.latched_disconnect_reason = Some(reason);
            }
            facts.is_disconnected = true;
            facts.disconnect_reason = self.latched_disconnect_reason.or(raw_reason);
        } else {
            self.latched_disconnect_reason = None;
            facts.is_disconnected = false;
            facts.disconnect_reason = None;
        }
    }

    fn apply_hive_prompt_hysteresis(&mut self, facts: &mut GameFacts) {
        let raw_prompt = facts.hive_prompt;
        let required = self.config.hive_prompt_frames.max(1);

        if raw_prompt == self.hive_prompt_latched {
            self.hive_prompt_candidate = None;
            self.hive_prompt_streak = 0;
        } else {
            if self.hive_prompt_candidate == Some(raw_prompt) {
                self.hive_prompt_streak = self.hive_prompt_streak.saturating_add(1);
            } else {
                self.hive_prompt_candidate = Some(raw_prompt);
                self.hive_prompt_streak = 1;
            }
            if self.hive_prompt_streak >= required {
                self.hive_prompt_latched = raw_prompt;
                self.hive_prompt_candidate = None;
                self.hive_prompt_streak = 0;
            }
        }

        facts.hive_prompt = self.hive_prompt_latched;
    }
}

impl<P: VisionPipeline> VisionPipeline for DebouncedVisionPipeline<P> {
    fn analyze(&mut self, frame: &FrameBuffer) -> Result<GameFacts, VisionError> {
        // Propagate inner errors BEFORE mutating any debounce streaks (T-02-15).
        let mut facts = self.inner.analyze(frame)?;

        facts.is_dead = self.death.update(facts.is_dead, self.config.death_frames);
        self.apply_disconnect_hysteresis(&mut facts);
        self.apply_bag_full_hysteresis(&mut facts);
        self.apply_hive_prompt_hysteresis(&mut facts);

        Ok(facts)
    }
}
