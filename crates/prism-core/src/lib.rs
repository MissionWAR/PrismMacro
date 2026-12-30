//! Pure OS-agnostic Prism Macro core domain: single-writer RAII input safety
//! and hierarchical Lifecycle/Gameplay engine orchestration.

pub mod engine;
pub mod input;

pub use engine::{
    BAG_FULL_THRESHOLD_PCT, DEFAULT_ACTIVE_FIELD, EngineError, EngineRunner, EngineTickReport,
    IDLE_PHASE_WAIT_MS, select_gameplay_phase,
};
pub use input::{DEFAULT_TAP_DURATION, SafeInputController, StepOutcome};
