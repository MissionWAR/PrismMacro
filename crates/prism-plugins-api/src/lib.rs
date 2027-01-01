use prism_ports::{FrameBuffer, LogicalKey};
use prism_vision::GameFacts;

/// Version of the Prism Macro v1 plugin contract.
pub const PLUGIN_API_VERSION: u32 = 1;

/// Maximum duration (in milliseconds) permitted for a single plugin action step
/// so emergency stop, pause, and focus guards remain responsive.
pub const MAX_STRATEGY_STEP_MS: u64 = 500;

/// Pure data intent emitted by a `GatherStrategy` for execution by the core controller.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StrategyAction {
    HoldKey { key: LogicalKey, duration_ms: u64 },
    TapKey(LogicalKey),
    Wait { duration_ms: u64 },
    Yield,
}

impl StrategyAction {
    /// Returns the step duration in milliseconds (`0` for instantaneous taps or yields).
    pub fn duration_ms(&self) -> u64 {
        match *self {
            Self::HoldKey { duration_ms, .. } | Self::Wait { duration_ms } => duration_ms,
            Self::TapKey(_) | Self::Yield => 0,
        }
    }

    /// Returns `true` if the action duration respects `MAX_STRATEGY_STEP_MS`.
    pub fn is_bounded(&self) -> bool {
        self.duration_ms() <= MAX_STRATEGY_STEP_MS
    }
}

/// Optional perception signal produced by a `VisionExtension`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExtensionSignal {
    pub kind: &'static str,
    pub confidence: f32,
}

/// Versioned field-gathering strategy seam.
///
/// Implementations receive read-only perception inputs and emit bounded `StrategyAction`
/// data intents only; they never acquire direct OS or input device handles.
pub trait GatherStrategy: Send {
    fn id(&self) -> &'static str;

    fn api_version(&self) -> u32 {
        PLUGIN_API_VERSION
    }

    fn on_enter_field(&mut self, field_id: &str);

    fn next_step(&mut self, frame: Option<&FrameBuffer>, facts: &GameFacts) -> StrategyAction;
}

/// Versioned optional perception extension seam for v2+ modular detectors.
pub trait VisionExtension: Send {
    fn id(&self) -> &'static str;

    fn api_version(&self) -> u32 {
        PLUGIN_API_VERSION
    }

    fn analyze_extension(&mut self, frame: &FrameBuffer) -> Vec<ExtensionSignal>;
}

/// Lightweight, zero-allocation Phase 1 strategy cycling bounded movement intents.
#[derive(Debug, Clone, Default)]
pub struct StubGatherStrategy {
    step_index: u8,
    active_field_present: bool,
}

impl StubGatherStrategy {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn has_active_field(&self) -> bool {
        self.active_field_present
    }
}

impl GatherStrategy for StubGatherStrategy {
    fn id(&self) -> &'static str {
        "stub.gather.v1"
    }

    fn on_enter_field(&mut self, field_id: &str) {
        self.active_field_present = !field_id.is_empty();
        self.step_index = 0;
    }

    fn next_step(&mut self, _frame: Option<&FrameBuffer>, facts: &GameFacts) -> StrategyAction {
        if facts.is_disconnected || facts.is_dead {
            return StrategyAction::Yield;
        }

        let action = match self.step_index {
            0 => StrategyAction::HoldKey {
                key: LogicalKey::W,
                duration_ms: 200,
            },
            1 => StrategyAction::HoldKey {
                key: LogicalKey::D,
                duration_ms: 200,
            },
            2 => StrategyAction::HoldKey {
                key: LogicalKey::S,
                duration_ms: 200,
            },
            3 => StrategyAction::HoldKey {
                key: LogicalKey::A,
                duration_ms: 200,
            },
            _ => StrategyAction::Wait { duration_ms: 100 },
        };

        self.step_index = (self.step_index + 1) % 5;
        action
    }
}

#[cfg(test)]
mod tests {
    use prism_ports::{FrameBuffer, LogicalKey};
    use prism_vision::{GameFacts, StubVisionPipeline, VisionPipeline};

    use super::*;

    struct StubVisionExt;

    impl VisionExtension for StubVisionExt {
        fn id(&self) -> &'static str {
            "stub.vision_ext.v1"
        }

        fn analyze_extension(&mut self, _frame: &FrameBuffer) -> Vec<ExtensionSignal> {
            vec![ExtensionSignal {
                kind: "noop",
                confidence: 1.0,
            }]
        }
    }

    #[test]
    fn perception_to_intent_chain_emits_bounded_deterministic_steps() {
        assert_eq!(PLUGIN_API_VERSION, 1);
        assert_eq!(MAX_STRATEGY_STEP_MS, 500);

        let mut vision = StubVisionPipeline::new();
        let mut strategy = StubGatherStrategy::new();
        assert_eq!(strategy.id(), "stub.gather.v1");
        assert_eq!(strategy.api_version(), PLUGIN_API_VERSION);
        assert!(!strategy.has_active_field());

        strategy.on_enter_field("pine_tree");
        assert!(strategy.has_active_field());

        let frame = FrameBuffer {
            width: 8,
            height: 4,
            dpi_scale: 1.0,
            captured_at_ms: 1_000,
            bgra_pixels: vec![0u8; 8 * 4 * 4],
        };
        let facts = vision.analyze(&frame).unwrap();

        let expected = [
            StrategyAction::HoldKey {
                key: LogicalKey::W,
                duration_ms: 200,
            },
            StrategyAction::HoldKey {
                key: LogicalKey::D,
                duration_ms: 200,
            },
            StrategyAction::HoldKey {
                key: LogicalKey::S,
                duration_ms: 200,
            },
            StrategyAction::HoldKey {
                key: LogicalKey::A,
                duration_ms: 200,
            },
            StrategyAction::Wait { duration_ms: 100 },
        ];

        for expected_action in expected {
            let actual = strategy.next_step(Some(&frame), &facts);
            assert_eq!(actual, expected_action);
            assert!(actual.is_bounded());
        }

        // Cycles cleanly back to W after 5 steps
        let wrap_action = strategy.next_step(Some(&frame), &facts);
        assert_eq!(wrap_action, expected[0]);
        assert!(wrap_action.is_bounded());

        // Re-entering a field resets the step sequence
        strategy.on_enter_field("sunflower");
        assert_eq!(strategy.next_step(None, &facts), expected[0]);

        strategy.on_enter_field("");
        assert!(!strategy.has_active_field());
    }

    #[test]
    fn disconnected_or_dead_facts_yield_and_bounds_check_flags_excess_duration() {
        let mut strategy = StubGatherStrategy::new();

        let disconnected = GameFacts {
            is_disconnected: true,
            ..GameFacts::default()
        };
        assert_eq!(
            strategy.next_step(None, &disconnected),
            StrategyAction::Yield
        );
        assert_eq!(StrategyAction::Yield.duration_ms(), 0);
        assert!(StrategyAction::Yield.is_bounded());

        let dead = GameFacts {
            is_dead: true,
            ..GameFacts::default()
        };
        assert_eq!(strategy.next_step(None, &dead), StrategyAction::Yield);

        let tap = StrategyAction::TapKey(LogicalKey::E);
        assert_eq!(tap.duration_ms(), 0);
        assert!(tap.is_bounded());

        let unbounded_hold = StrategyAction::HoldKey {
            key: LogicalKey::W,
            duration_ms: MAX_STRATEGY_STEP_MS + 1,
        };
        assert!(!unbounded_hold.is_bounded());
    }

    #[test]
    fn vision_extension_trait_defaults_to_plugin_api_v1() {
        let mut ext = StubVisionExt;
        assert_eq!(ext.id(), "stub.vision_ext.v1");
        assert_eq!(ext.api_version(), PLUGIN_API_VERSION);

        let frame = FrameBuffer {
            width: 2,
            height: 2,
            dpi_scale: 1.0,
            captured_at_ms: 50,
            bgra_pixels: vec![0u8; 16],
        };
        let signals = ext.analyze_extension(&frame);
        assert_eq!(signals.len(), 1);
        assert_eq!(signals[0].kind, "noop");
    }
}
