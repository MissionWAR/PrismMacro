//! Pure OS-agnostic Prism Macro core domain: single-writer RAII input safety
//! and hierarchical Lifecycle/Gameplay engine orchestration.

pub mod input;

pub use input::{DEFAULT_TAP_DURATION, SafeInputController, StepOutcome};
