use std::collections::{BTreeSet, VecDeque};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use prism_core::{DEFAULT_TAP_DURATION, SafeInputController, StepOutcome};
use prism_plugins_api::{MAX_STRATEGY_STEP_MS, StrategyAction};
use prism_ports::{
    Clock, InputDriver, InputError, LogicalKey, MouseButton, RunSignal, SignalState, WaitOutcome,
};

#[derive(Debug, Clone, PartialEq, Eq)]
enum DriverEvent {
    KeyDown(LogicalKey),
    KeyUp(LogicalKey),
    MouseDown(MouseButton),
    MouseUp(MouseButton),
}

#[derive(Debug, Default)]
struct MockDriverState {
    events: Vec<(u64, DriverEvent)>,
    held_keys: BTreeSet<u8>,
    held_buttons: BTreeSet<u8>,
    fail_next_key_up: bool,
    fail_next_mouse_up: bool,
}

fn key_tag(key: LogicalKey) -> u8 {
    match key {
        LogicalKey::W => 1,
        LogicalKey::A => 2,
        LogicalKey::S => 3,
        LogicalKey::D => 4,
        LogicalKey::Space => 5,
        LogicalKey::E => 6,
        LogicalKey::Q => 7,
        LogicalKey::R => 8,
        LogicalKey::Comma => 9,
        LogicalKey::Period => 10,
        LogicalKey::Slash => 11,
        LogicalKey::Escape => 12,
        LogicalKey::Enter => 13,
        LogicalKey::Digit1 => 14,
        LogicalKey::Digit2 => 15,
        LogicalKey::Digit3 => 16,
        LogicalKey::Digit4 => 17,
        LogicalKey::Digit5 => 18,
        LogicalKey::Digit6 => 19,
        LogicalKey::Digit7 => 20,
        LogicalKey::F1 => 21,
        LogicalKey::F2 => 22,
        LogicalKey::F3 => 23,
    }
}

fn button_tag(button: MouseButton) -> u8 {
    match button {
        MouseButton::Left => 1,
        MouseButton::Right => 2,
        MouseButton::Middle => 3,
    }
}

#[derive(Clone)]
struct MockDriverHandle {
    state: Arc<Mutex<MockDriverState>>,
}

impl MockDriverHandle {
    fn events(&self) -> Vec<(u64, DriverEvent)> {
        self.state
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .events
            .clone()
    }

    fn event_kinds(&self) -> Vec<DriverEvent> {
        self.state
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .events
            .iter()
            .map(|(_, ev)| ev.clone())
            .collect()
    }

    fn held_keys_is_empty(&self) -> bool {
        self.state
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .held_keys
            .is_empty()
    }

    fn held_buttons_is_empty(&self) -> bool {
        self.state
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .held_buttons
            .is_empty()
    }

    fn set_fail_next_key_up(&self, fail: bool) {
        self.state
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .fail_next_key_up = fail;
    }

    fn set_fail_next_mouse_up(&self, fail: bool) {
        self.state
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .fail_next_mouse_up = fail;
    }
}

struct MockInputDriver {
    clock: Arc<FaultClock>,
    state: Arc<Mutex<MockDriverState>>,
}

impl MockInputDriver {
    fn new(clock: Arc<FaultClock>) -> (Self, MockDriverHandle) {
        let state = Arc::new(Mutex::new(MockDriverState::default()));
        let handle = MockDriverHandle {
            state: Arc::clone(&state),
        };
        (Self { clock, state }, handle)
    }
}

impl InputDriver for MockInputDriver {
    fn key_down(&mut self, key: LogicalKey) -> Result<(), InputError> {
        let now = self.clock.now_ms();
        let mut guard = self.state.lock().unwrap_or_else(|p| p.into_inner());
        guard.events.push((now, DriverEvent::KeyDown(key)));
        guard.held_keys.insert(key_tag(key));
        Ok(())
    }

    fn key_up(&mut self, key: LogicalKey) -> Result<(), InputError> {
        let now = self.clock.now_ms();
        let mut guard = self.state.lock().unwrap_or_else(|p| p.into_inner());
        guard.events.push((now, DriverEvent::KeyUp(key)));
        if guard.fail_next_key_up {
            guard.fail_next_key_up = false;
            return Err(InputError::SynthesisFailed(
                "injected transient key_up error".to_owned(),
            ));
        }
        guard.held_keys.remove(&key_tag(key));
        Ok(())
    }

    fn mouse_move_normalized(&mut self, _x_norm: f32, _y_norm: f32) -> Result<(), InputError> {
        Ok(())
    }

    fn mouse_move_relative(&mut self, _dx: i32, _dy: i32) -> Result<(), InputError> {
        Ok(())
    }

    fn mouse_down(&mut self, button: MouseButton) -> Result<(), InputError> {
        let now = self.clock.now_ms();
        let mut guard = self.state.lock().unwrap_or_else(|p| p.into_inner());
        guard.events.push((now, DriverEvent::MouseDown(button)));
        guard.held_buttons.insert(button_tag(button));
        Ok(())
    }

    fn mouse_up(&mut self, button: MouseButton) -> Result<(), InputError> {
        let now = self.clock.now_ms();
        let mut guard = self.state.lock().unwrap_or_else(|p| p.into_inner());
        guard.events.push((now, DriverEvent::MouseUp(button)));
        if guard.fail_next_mouse_up {
            guard.fail_next_mouse_up = false;
            return Err(InputError::DeviceBusy);
        }
        guard.held_buttons.remove(&button_tag(button));
        Ok(())
    }

    fn mouse_scroll(&mut self, _delta_notches: i32) -> Result<(), InputError> {
        Ok(())
    }
}

#[derive(Debug, Clone, Copy)]
enum FaultKind {
    Stop,
    Pause,
    FocusLost,
    Panic,
}

#[derive(Debug, Clone, Copy)]
struct ScheduledFault {
    at_ms: u64,
    kind: FaultKind,
}

struct FaultClock {
    now_ms: AtomicU64,
    faults: Mutex<VecDeque<ScheduledFault>>,
}

impl FaultClock {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            now_ms: AtomicU64::new(0),
            faults: Mutex::new(VecDeque::new()),
        })
    }

    fn schedule_fault(&self, at_ms: u64, kind: FaultKind) {
        let mut faults = self.faults.lock().unwrap_or_else(|p| p.into_inner());
        faults.push_back(ScheduledFault { at_ms, kind });
        let mut sorted: Vec<_> = faults.drain(..).collect();
        sorted.sort_by_key(|f| f.at_ms);
        faults.extend(sorted);
    }
}

impl Clock for FaultClock {
    fn now_ms(&self) -> u64 {
        self.now_ms.load(Ordering::Acquire)
    }

    fn sleep_interruptible(&self, duration: Duration, signal: &RunSignal) -> WaitOutcome {
        if let Some(interrupted) = signal.interrupted_state() {
            return WaitOutcome::from(interrupted);
        }

        let start_ms = self.now_ms();
        let delta_ms = u64::try_from(duration.as_millis()).unwrap_or(u64::MAX);
        let end_ms = start_ms.saturating_add(delta_ms);

        let triggered = {
            let mut faults = self.faults.lock().unwrap_or_else(|p| p.into_inner());
            match faults.front().copied() {
                Some(fault) if fault.at_ms >= start_ms && fault.at_ms <= end_ms => {
                    faults.pop_front()
                }
                _ => None,
            }
        };

        if let Some(fault) = triggered {
            self.now_ms.store(fault.at_ms, Ordering::Release);
            match fault.kind {
                FaultKind::Stop => {
                    signal.request_stop();
                    return WaitOutcome::Stopped;
                }
                FaultKind::Pause => {
                    signal.request_pause();
                    return WaitOutcome::Paused;
                }
                FaultKind::FocusLost => {
                    signal.notify_focus_lost();
                    return WaitOutcome::FocusLost;
                }
                FaultKind::Panic => {
                    panic!("injected mid-hold panic");
                }
            }
        }

        self.now_ms.store(end_ms, Ordering::Release);
        WaitOutcome::Completed
    }
}

#[test]
fn safe_input_hold_key_completes_and_releases() {
    let clock = FaultClock::new();
    let (driver, handle) = MockInputDriver::new(Arc::clone(&clock));
    let mut controller = SafeInputController::new(driver, Arc::clone(&clock));
    let signal = RunSignal::new();

    let outcome = controller
        .hold_key(LogicalKey::W, Duration::from_millis(200), &signal)
        .unwrap();

    assert_eq!(outcome, StepOutcome::Completed);
    assert_eq!(controller.now_ms(), 200);
    assert_eq!(controller.held_count(), 0);
    assert!(handle.held_keys_is_empty());
    assert_eq!(
        handle.events(),
        vec![
            (0, DriverEvent::KeyDown(LogicalKey::W)),
            (200, DriverEvent::KeyUp(LogicalKey::W)),
        ]
    );
}

#[test]
fn safe_input_pre_interrupted_signal_emits_no_key_down() {
    let cases = [
        SignalState::Paused,
        SignalState::Stopped,
        SignalState::FocusLost,
    ];

    for expected_state in cases {
        let clock = FaultClock::new();
        let (driver, handle) = MockInputDriver::new(Arc::clone(&clock));
        let mut controller = SafeInputController::new(driver, Arc::clone(&clock));
        let signal = RunSignal::new();

        // Pre-hold two keys to prove pre-interrupted hold releases prior keys in LIFO order
        controller.key_down_tracked(LogicalKey::W).unwrap();
        controller.key_down_tracked(LogicalKey::D).unwrap();

        match expected_state {
            SignalState::Paused => signal.request_pause(),
            SignalState::Stopped => signal.request_stop(),
            SignalState::FocusLost => signal.notify_focus_lost(),
            SignalState::Running => unreachable!(),
        }

        let key_outcome = controller
            .hold_key(LogicalKey::Space, Duration::from_millis(150), &signal)
            .unwrap();
        assert_eq!(key_outcome, StepOutcome::Interrupted(expected_state));

        let mouse_outcome = controller
            .hold_mouse_button(MouseButton::Left, Duration::from_millis(150), &signal)
            .unwrap();
        assert_eq!(mouse_outcome, StepOutcome::Interrupted(expected_state));

        assert_eq!(controller.held_count(), 0);
        assert!(handle.held_keys_is_empty());
        assert!(handle.held_buttons_is_empty());
        assert_eq!(
            handle.event_kinds(),
            vec![
                DriverEvent::KeyDown(LogicalKey::W),
                DriverEvent::KeyDown(LogicalKey::D),
                DriverEvent::KeyUp(LogicalKey::D),
                DriverEvent::KeyUp(LogicalKey::W),
            ]
        );
    }
}

#[test]
fn safe_input_deduplicates_and_releases_multi_key_lifo() {
    let clock = FaultClock::new();
    let (driver, handle) = MockInputDriver::new(Arc::clone(&clock));
    let mut controller = SafeInputController::new(driver, Arc::clone(&clock));

    controller.key_down_tracked(LogicalKey::W).unwrap();
    controller.key_down_tracked(LogicalKey::D).unwrap();
    controller.key_down_tracked(LogicalKey::W).unwrap(); // duplicate must be ignored
    controller.key_down_tracked(LogicalKey::Space).unwrap();
    controller.mouse_down_tracked(MouseButton::Left).unwrap();
    controller.mouse_down_tracked(MouseButton::Left).unwrap(); // duplicate mouse button

    assert_eq!(
        controller.held_keys(),
        &[LogicalKey::W, LogicalKey::D, LogicalKey::Space]
    );
    assert_eq!(controller.held_buttons(), &[MouseButton::Left]);
    assert_eq!(controller.held_count(), 4);

    controller.release_all_held();

    assert_eq!(controller.held_count(), 0);
    assert!(controller.held_keys().is_empty());
    assert!(controller.held_buttons().is_empty());
    assert!(handle.held_keys_is_empty());
    assert!(handle.held_buttons_is_empty());
    assert_eq!(
        handle.event_kinds(),
        vec![
            DriverEvent::KeyDown(LogicalKey::W),
            DriverEvent::KeyDown(LogicalKey::D),
            DriverEvent::KeyDown(LogicalKey::Space),
            DriverEvent::MouseDown(MouseButton::Left),
            DriverEvent::KeyUp(LogicalKey::Space),
            DriverEvent::KeyUp(LogicalKey::D),
            DriverEvent::KeyUp(LogicalKey::W),
            DriverEvent::MouseUp(MouseButton::Left),
        ]
    );
}

#[test]
fn safe_input_mid_hold_stop_pause_and_focus_lost_release_all_lifo() {
    let faults = [
        (FaultKind::Stop, SignalState::Stopped),
        (FaultKind::Pause, SignalState::Paused),
        (FaultKind::FocusLost, SignalState::FocusLost),
    ];

    for (fault_kind, expected_signal) in faults {
        let clock = FaultClock::new();
        let (driver, handle) = MockInputDriver::new(Arc::clone(&clock));
        let mut controller = SafeInputController::new(driver, Arc::clone(&clock));
        let signal = RunSignal::new();

        controller.key_down_tracked(LogicalKey::W).unwrap();
        controller.mouse_down_tracked(MouseButton::Left).unwrap();
        clock.schedule_fault(120, fault_kind);

        let outcome = controller
            .hold_key(LogicalKey::D, Duration::from_millis(300), &signal)
            .unwrap();

        assert_eq!(outcome, StepOutcome::Interrupted(expected_signal));
        assert_eq!(controller.now_ms(), 120);
        assert_eq!(controller.held_count(), 0);
        assert!(handle.held_keys_is_empty());
        assert!(handle.held_buttons_is_empty());
        assert_eq!(
            handle.events(),
            vec![
                (0, DriverEvent::KeyDown(LogicalKey::W)),
                (0, DriverEvent::MouseDown(MouseButton::Left)),
                (0, DriverEvent::KeyDown(LogicalKey::D)),
                (120, DriverEvent::KeyUp(LogicalKey::D)),
                (120, DriverEvent::KeyUp(LogicalKey::W)),
                (120, DriverEvent::MouseUp(MouseButton::Left)),
            ]
        );
    }
}

#[test]
fn safe_input_drop_releases_held_keys_on_caught_panic_unwind() {
    let clock = FaultClock::new();
    let (driver, handle) = MockInputDriver::new(Arc::clone(&clock));
    clock.schedule_fault(150, FaultKind::Panic);

    let unwind_result = catch_unwind(AssertUnwindSafe(|| {
        let mut controller = SafeInputController::new(driver, Arc::clone(&clock));
        let signal = RunSignal::new();
        controller.key_down_tracked(LogicalKey::W).unwrap();
        let _ = controller.hold_key(LogicalKey::D, Duration::from_millis(300), &signal);
    }));

    assert!(unwind_result.is_err(), "mid-hold panic must unwind");
    assert!(
        handle.held_keys_is_empty(),
        "Drop must release all held keys on panic unwind"
    );
    assert_eq!(
        handle.events(),
        vec![
            (0, DriverEvent::KeyDown(LogicalKey::W)),
            (0, DriverEvent::KeyDown(LogicalKey::D)),
            (150, DriverEvent::KeyUp(LogicalKey::D)),
            (150, DriverEvent::KeyUp(LogicalKey::W)),
        ]
    );
}

#[test]
fn safe_input_execute_strategy_action_clamps_unbounded_duration() {
    let clock = FaultClock::new();
    let (driver, handle) = MockInputDriver::new(Arc::clone(&clock));
    let mut controller = SafeInputController::new(driver, Arc::clone(&clock));
    let signal = RunSignal::new();

    // Unbounded HoldKey clamped to MAX_STRATEGY_STEP_MS (500ms)
    let hold_res = controller
        .execute_strategy_action(
            StrategyAction::HoldKey {
                key: LogicalKey::W,
                duration_ms: 9_999,
            },
            &signal,
        )
        .unwrap();
    assert_eq!(hold_res, StepOutcome::Completed);
    assert_eq!(controller.now_ms(), MAX_STRATEGY_STEP_MS);

    // Unbounded Wait clamped to MAX_STRATEGY_STEP_MS (500ms)
    let wait_res = controller
        .execute_strategy_action(StrategyAction::Wait { duration_ms: 9_999 }, &signal)
        .unwrap();
    assert_eq!(wait_res, StepOutcome::Completed);
    assert_eq!(controller.now_ms(), MAX_STRATEGY_STEP_MS * 2);

    // TapKey(E) holds for DEFAULT_TAP_DURATION (40ms)
    let tap_res = controller
        .execute_strategy_action(StrategyAction::TapKey(LogicalKey::E), &signal)
        .unwrap();
    assert_eq!(tap_res, StepOutcome::Completed);
    let expected_after_tap =
        MAX_STRATEGY_STEP_MS * 2 + u64::try_from(DEFAULT_TAP_DURATION.as_millis()).unwrap();
    assert_eq!(controller.now_ms(), expected_after_tap);

    // Yield advances 0ms while running
    let yield_res = controller
        .execute_strategy_action(StrategyAction::Yield, &signal)
        .unwrap();
    assert_eq!(yield_res, StepOutcome::Completed);
    assert_eq!(controller.now_ms(), expected_after_tap);

    // Yield respects interrupted signals
    signal.request_pause();
    let yield_paused = controller
        .execute_strategy_action(StrategyAction::Yield, &signal)
        .unwrap();
    assert_eq!(yield_paused, StepOutcome::Interrupted(SignalState::Paused));
    assert_eq!(controller.now_ms(), expected_after_tap);

    assert_eq!(controller.held_count(), 0);
    assert!(handle.held_keys_is_empty());
    assert_eq!(
        handle.events(),
        vec![
            (0, DriverEvent::KeyDown(LogicalKey::W)),
            (500, DriverEvent::KeyUp(LogicalKey::W)),
            (1000, DriverEvent::KeyDown(LogicalKey::E)),
            (1040, DriverEvent::KeyUp(LogicalKey::E)),
        ]
    );
}

#[test]
fn safe_input_release_all_continues_after_driver_key_up_error() {
    let clock = FaultClock::new();
    let (driver, handle) = MockInputDriver::new(Arc::clone(&clock));
    let mut controller = SafeInputController::new(driver, Arc::clone(&clock));

    controller.key_down_tracked(LogicalKey::W).unwrap();
    controller.key_down_tracked(LogicalKey::D).unwrap();
    controller.mouse_down_tracked(MouseButton::Left).unwrap();

    // First key_up (LogicalKey::D in LIFO order) will fail with a transient InputError
    handle.set_fail_next_key_up(true);
    controller.release_all_held();

    assert_eq!(controller.held_count(), 0);
    assert!(controller.held_keys().is_empty());
    assert!(controller.held_buttons().is_empty());
    assert!(handle.held_buttons_is_empty());
    assert_eq!(
        handle.event_kinds(),
        vec![
            DriverEvent::KeyDown(LogicalKey::W),
            DriverEvent::KeyDown(LogicalKey::D),
            DriverEvent::MouseDown(MouseButton::Left),
            DriverEvent::KeyUp(LogicalKey::D),
            DriverEvent::KeyUp(LogicalKey::W),
            DriverEvent::MouseUp(MouseButton::Left),
        ]
    );
}

#[test]
fn safe_input_retains_ledger_entry_on_transient_release_error_so_cleanup_retries() {
    let clock = FaultClock::new();
    let (driver, handle) = MockInputDriver::new(Arc::clone(&clock));
    let mut controller = SafeInputController::new(driver, Arc::clone(&clock));

    controller.key_down_tracked(LogicalKey::W).unwrap();
    controller.mouse_down_tracked(MouseButton::Left).unwrap();

    // Transient release failures must leave the key and button tracked in the ledger.
    handle.set_fail_next_key_up(true);
    assert!(controller.key_up_tracked(LogicalKey::W).is_err());
    assert_eq!(controller.held_keys(), &[LogicalKey::W]);
    assert!(!handle.held_keys_is_empty());

    handle.set_fail_next_mouse_up(true);
    assert_eq!(
        controller.mouse_up_tracked(MouseButton::Left),
        Err(InputError::DeviceBusy)
    );
    assert_eq!(controller.held_buttons(), &[MouseButton::Left]);
    assert!(!handle.held_buttons_is_empty());

    // Subsequent release_all_held() / Drop retries and releases both cleanly.
    drop(controller);
    assert!(handle.held_keys_is_empty());
    assert!(handle.held_buttons_is_empty());
}
