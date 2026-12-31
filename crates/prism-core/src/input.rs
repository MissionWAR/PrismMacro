//! Single-writer RAII input controller with deduplicated LIFO held-input ledgers.

use std::sync::Arc;
use std::time::Duration;

use prism_plugins_api::{MAX_STRATEGY_STEP_MS, StrategyAction};
use prism_ports::{
    Clock, InputDriver, InputError, LogicalKey, MouseButton, RunSignal, SignalState, WaitOutcome,
};

/// Default key hold duration for tap actions (`40ms`).
pub const DEFAULT_TAP_DURATION: Duration = Duration::from_millis(40);

/// Outcome of executing an interruptible input or wait step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepOutcome {
    /// The hold or wait completed for its full requested duration.
    Completed,
    /// Execution was interrupted by a [`SignalState`] transition (`Paused`, `Stopped`, or `FocusLost`).
    Interrupted(SignalState),
}

/// Sole owner of an [`InputDriver`] enforcing LIFO cleanup, interruptible holds,
/// strategy duration clamping, and unconditional release on [`Drop`].
pub struct SafeInputController<I: InputDriver, C: Clock> {
    driver: I,
    clock: Arc<C>,
    held_keys: Vec<LogicalKey>,
    held_buttons: Vec<MouseButton>,
}

impl<I: InputDriver, C: Clock> SafeInputController<I, C> {
    /// Creates a new `SafeInputController` taking exclusive ownership of `driver`
    /// and sharing a handle to `clock`.
    pub fn new(driver: I, clock: Arc<C>) -> Self {
        Self {
            driver,
            clock,
            held_keys: Vec::new(),
            held_buttons: Vec::new(),
        }
    }

    /// Returns a shared reference to the underlying [`Clock`] handle.
    pub fn clock(&self) -> &Arc<C> {
        &self.clock
    }

    /// Returns the current clock timestamp in milliseconds.
    pub fn now_ms(&self) -> u64 {
        self.clock.now_ms()
    }

    /// Returns the currently held logical keys in acquisition order.
    pub fn held_keys(&self) -> &[LogicalKey] {
        &self.held_keys
    }

    /// Returns the currently held mouse buttons in acquisition order.
    pub fn held_buttons(&self) -> &[MouseButton] {
        &self.held_buttons
    }

    /// Returns the total number of currently held keys and mouse buttons.
    pub fn held_count(&self) -> usize {
        self.held_keys.len() + self.held_buttons.len()
    }

    /// Presses `key` and records it in the LIFO ledger (no-op if already held).
    pub fn key_down_tracked(&mut self, key: LogicalKey) -> Result<(), InputError> {
        if self.held_keys.contains(&key) {
            return Ok(());
        }
        self.driver.key_down(key)?;
        self.held_keys.push(key);
        Ok(())
    }

    /// Releases `key` and removes it from the LIFO ledger only after driver release succeeds.
    pub fn key_up_tracked(&mut self, key: LogicalKey) -> Result<(), InputError> {
        if let Some(pos) = self.held_keys.iter().rposition(|held| *held == key) {
            self.driver.key_up(key)?;
            self.held_keys.remove(pos);
        }
        Ok(())
    }

    /// Presses `button` and records it in the LIFO ledger (no-op if already held).
    pub fn mouse_down_tracked(&mut self, button: MouseButton) -> Result<(), InputError> {
        if self.held_buttons.contains(&button) {
            return Ok(());
        }
        self.driver.mouse_down(button)?;
        self.held_buttons.push(button);
        Ok(())
    }

    /// Releases `button` and removes it from the LIFO ledger only after driver release succeeds.
    pub fn mouse_up_tracked(&mut self, button: MouseButton) -> Result<(), InputError> {
        if let Some(pos) = self.held_buttons.iter().rposition(|held| *held == button) {
            self.driver.mouse_up(button)?;
            self.held_buttons.remove(pos);
        }
        Ok(())
    }

    /// Releases every tracked key and mouse button in strict reverse (LIFO) order.
    ///
    /// Continues draining all remaining inputs even if an individual driver release fails.
    pub fn release_all_held(&mut self) {
        while let Some(key) = self.held_keys.pop() {
            if let Err(err) = self.driver.key_up(key) {
                tracing::warn!(?key, %err, "failed to release held key during cleanup");
            }
        }
        while let Some(button) = self.held_buttons.pop() {
            if let Err(err) = self.driver.mouse_up(button) {
                tracing::warn!(?button, %err, "failed to release held mouse button during cleanup");
            }
        }
    }

    /// Holds `key` for up to `duration`, waking immediately on `signal` interruption
    /// and releasing all held inputs in LIFO order whenever interrupted.
    pub fn hold_key(
        &mut self,
        key: LogicalKey,
        duration: Duration,
        signal: &RunSignal,
    ) -> Result<StepOutcome, InputError> {
        if let Some(state) = signal.interrupted_state() {
            self.release_all_held();
            return Ok(StepOutcome::Interrupted(state));
        }

        self.key_down_tracked(key)?;
        let wait = self.clock.sleep_interruptible(duration, signal);
        let release_res = self.key_up_tracked(key);

        self.finish_interruptible_step(wait, release_res)
    }

    /// Holds `button` for up to `duration`, waking immediately on `signal` interruption
    /// and releasing all held inputs in LIFO order whenever interrupted.
    pub fn hold_mouse_button(
        &mut self,
        button: MouseButton,
        duration: Duration,
        signal: &RunSignal,
    ) -> Result<StepOutcome, InputError> {
        if let Some(state) = signal.interrupted_state() {
            self.release_all_held();
            return Ok(StepOutcome::Interrupted(state));
        }

        self.mouse_down_tracked(button)?;
        let wait = self.clock.sleep_interruptible(duration, signal);
        let release_res = self.mouse_up_tracked(button);

        self.finish_interruptible_step(wait, release_res)
    }

    /// Moves the pointer to a normalized client coordinate (`0.0..=1.0`), checking `signal`
    /// first and releasing all held inputs in LIFO order when interrupted (`D-13`, `T-02-11`).
    pub fn move_mouse_normalized(
        &mut self,
        x_norm: f32,
        y_norm: f32,
        signal: &RunSignal,
    ) -> Result<StepOutcome, InputError> {
        if let Some(state) = signal.interrupted_state() {
            self.release_all_held();
            return Ok(StepOutcome::Interrupted(state));
        }

        if !x_norm.is_finite()
            || !y_norm.is_finite()
            || !(0.0..=1.0).contains(&x_norm)
            || !(0.0..=1.0).contains(&y_norm)
        {
            return Err(InputError::InvalidCoordinate(format!(
                "normalized coordinate out of 0.0..=1.0: ({x_norm}, {y_norm})"
            )));
        }

        let x = if x_norm == 0.0 { 0.0 } else { x_norm };
        let y = if y_norm == 0.0 { 0.0 } else { y_norm };
        self.driver.mouse_move_normalized(x, y)?;
        Ok(StepOutcome::Completed)
    }

    /// Scrolls the mouse wheel by `delta_notches`, checking `signal` first and releasing all
    /// held inputs in LIFO order when interrupted (`D-13`, `T-02-11`).
    pub fn scroll_mouse(
        &mut self,
        delta_notches: i32,
        signal: &RunSignal,
    ) -> Result<StepOutcome, InputError> {
        if let Some(state) = signal.interrupted_state() {
            self.release_all_held();
            return Ok(StepOutcome::Interrupted(state));
        }

        if delta_notches == 0 {
            return Ok(StepOutcome::Completed);
        }

        self.driver.mouse_scroll(delta_notches)?;
        Ok(StepOutcome::Completed)
    }

    /// Taps `key` for [`DEFAULT_TAP_DURATION`] (`40ms`) with full interruption protection.
    pub fn tap_key(
        &mut self,
        key: LogicalKey,
        signal: &RunSignal,
    ) -> Result<StepOutcome, InputError> {
        self.hold_key(key, DEFAULT_TAP_DURATION, signal)
    }

    /// Waits for up to `duration` via [`Clock::sleep_interruptible`], releasing all held
    /// inputs in LIFO order if `signal` is already or becomes interrupted.
    pub fn wait(&mut self, duration: Duration, signal: &RunSignal) -> StepOutcome {
        if let Some(state) = signal.interrupted_state() {
            self.release_all_held();
            return StepOutcome::Interrupted(state);
        }

        match self.clock.sleep_interruptible(duration, signal) {
            WaitOutcome::Completed => StepOutcome::Completed,
            WaitOutcome::Paused => {
                self.release_all_held();
                StepOutcome::Interrupted(SignalState::Paused)
            }
            WaitOutcome::Stopped => {
                self.release_all_held();
                StepOutcome::Interrupted(SignalState::Stopped)
            }
            WaitOutcome::FocusLost => {
                self.release_all_held();
                StepOutcome::Interrupted(SignalState::FocusLost)
            }
        }
    }

    /// Interprets a [`StrategyAction`] intent, clamping all durations to [`MAX_STRATEGY_STEP_MS`]
    /// (`500ms`) so misbehaving strategies cannot cause runaway or uninterruptible holds.
    pub fn execute_strategy_action(
        &mut self,
        action: StrategyAction,
        signal: &RunSignal,
    ) -> Result<StepOutcome, InputError> {
        match action {
            StrategyAction::HoldKey { key, duration_ms } => {
                let clamped = duration_ms.min(MAX_STRATEGY_STEP_MS);
                self.hold_key(key, Duration::from_millis(clamped), signal)
            }
            StrategyAction::TapKey(key) => self.tap_key(key, signal),
            StrategyAction::Wait { duration_ms } => {
                let clamped = duration_ms.min(MAX_STRATEGY_STEP_MS);
                Ok(self.wait(Duration::from_millis(clamped), signal))
            }
            StrategyAction::Yield => Ok(self.wait(Duration::ZERO, signal)),
        }
    }

    fn finish_interruptible_step(
        &mut self,
        wait: WaitOutcome,
        release_res: Result<(), InputError>,
    ) -> Result<StepOutcome, InputError> {
        match wait {
            WaitOutcome::Completed => {
                release_res?;
                Ok(StepOutcome::Completed)
            }
            WaitOutcome::Paused => {
                self.release_all_held();
                release_res?;
                Ok(StepOutcome::Interrupted(SignalState::Paused))
            }
            WaitOutcome::Stopped => {
                self.release_all_held();
                release_res?;
                Ok(StepOutcome::Interrupted(SignalState::Stopped))
            }
            WaitOutcome::FocusLost => {
                self.release_all_held();
                release_res?;
                Ok(StepOutcome::Interrupted(SignalState::FocusLost))
            }
        }
    }
}

impl<I: InputDriver, C: Clock> Drop for SafeInputController<I, C> {
    fn drop(&mut self) {
        self.release_all_held();
    }
}
