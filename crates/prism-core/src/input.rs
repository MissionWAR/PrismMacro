//! Single-writer RAII input controller with deduplicated LIFO held-input ledgers.

use std::sync::Arc;
use std::time::Duration;

use prism_plugins_api::StrategyAction;
use prism_ports::{Clock, InputDriver, InputError, LogicalKey, MouseButton, RunSignal, SignalState};

/// Default key hold duration for tap actions.
pub const DEFAULT_TAP_DURATION: Duration = Duration::from_millis(40);

/// Outcome of executing an interruptible input or wait step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepOutcome {
    Completed,
    Interrupted(SignalState),
}

/// Sole owner of an [`InputDriver`] enforcing LIFO cleanup and interruptible holds.
pub struct SafeInputController<I: InputDriver, C: Clock> {
    _driver: I,
    clock: Arc<C>,
    held_keys: Vec<LogicalKey>,
    held_buttons: Vec<MouseButton>,
}

impl<I: InputDriver, C: Clock> SafeInputController<I, C> {
    pub fn new(driver: I, clock: Arc<C>) -> Self {
        Self {
            _driver: driver,
            clock,
            held_keys: Vec::new(),
            held_buttons: Vec::new(),
        }
    }

    pub fn clock(&self) -> &Arc<C> {
        &self.clock
    }

    pub fn now_ms(&self) -> u64 {
        self.clock.now_ms()
    }

    pub fn held_keys(&self) -> &[LogicalKey] {
        &self.held_keys
    }

    pub fn held_buttons(&self) -> &[MouseButton] {
        &self.held_buttons
    }

    pub fn held_count(&self) -> usize {
        self.held_keys.len() + self.held_buttons.len()
    }

    pub fn key_down_tracked(&mut self, _key: LogicalKey) -> Result<(), InputError> {
        Ok(())
    }

    pub fn key_up_tracked(&mut self, _key: LogicalKey) -> Result<(), InputError> {
        Ok(())
    }

    pub fn mouse_down_tracked(&mut self, _button: MouseButton) -> Result<(), InputError> {
        Ok(())
    }

    pub fn mouse_up_tracked(&mut self, _button: MouseButton) -> Result<(), InputError> {
        Ok(())
    }

    pub fn release_all_held(&mut self) {}

    pub fn hold_key(
        &mut self,
        _key: LogicalKey,
        _duration: Duration,
        _signal: &RunSignal,
    ) -> Result<StepOutcome, InputError> {
        Ok(StepOutcome::Interrupted(SignalState::Stopped))
    }

    pub fn hold_mouse_button(
        &mut self,
        _button: MouseButton,
        _duration: Duration,
        _signal: &RunSignal,
    ) -> Result<StepOutcome, InputError> {
        Ok(StepOutcome::Interrupted(SignalState::Stopped))
    }

    pub fn tap_key(
        &mut self,
        _key: LogicalKey,
        _signal: &RunSignal,
    ) -> Result<StepOutcome, InputError> {
        Ok(StepOutcome::Interrupted(SignalState::Stopped))
    }

    pub fn wait(&mut self, _duration: Duration, _signal: &RunSignal) -> StepOutcome {
        StepOutcome::Interrupted(SignalState::Stopped)
    }

    pub fn execute_strategy_action(
        &mut self,
        _action: StrategyAction,
        _signal: &RunSignal,
    ) -> Result<StepOutcome, InputError> {
        Ok(StepOutcome::Interrupted(SignalState::Stopped))
    }
}

impl<I: InputDriver, C: Clock> Drop for SafeInputController<I, C> {
    fn drop(&mut self) {
        self.release_all_held();
    }
}
