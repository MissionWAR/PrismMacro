use std::collections::{BTreeSet, VecDeque};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use prism_core::{
    BAG_FULL_THRESHOLD_PCT, EngineError, EngineRunner, IDLE_PHASE_WAIT_MS, SafeInputController,
    StepOutcome, select_gameplay_phase,
};
use prism_plugins_api::{GatherStrategy, PLUGIN_API_VERSION, StrategyAction, StubGatherStrategy};
use prism_ports::{
    CaptureError, Clock, FrameBuffer, InputDriver, InputError, LogicalKey, MouseButton, RunSignal,
    ScreenCapture, SignalState, WaitOutcome, WindowError, WindowId, WindowInfo, WindowManager,
};
use prism_protocol::{
    AppConfig, GameplayPhase, IpcError, IpcErrorCode, LifecycleState, LogLevel, MacroCommand,
    RunMode,
};
use prism_vision::{GameFacts, StubVisionPipeline, VisionError, VisionPipeline};

#[derive(Debug, Clone, PartialEq, Eq)]
enum DriverEvent {
    KeyDown(LogicalKey),
    KeyUp(LogicalKey),
}

#[derive(Debug, Default)]
struct TestDriverState {
    events: Vec<(u64, DriverEvent)>,
    held_keys: BTreeSet<u8>,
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

#[derive(Clone)]
struct TestDriverHandle {
    state: Arc<Mutex<TestDriverState>>,
}

impl TestDriverHandle {
    fn events(&self) -> Vec<(u64, DriverEvent)> {
        self.state
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .events
            .clone()
    }

    fn key_down_count(&self) -> usize {
        self.state
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .events
            .iter()
            .filter(|(_, ev)| matches!(ev, DriverEvent::KeyDown(_)))
            .count()
    }

    fn held_keys_is_empty(&self) -> bool {
        self.state
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .held_keys
            .is_empty()
    }
}

struct TestInputDriver {
    clock: Arc<TestClock>,
    state: Arc<Mutex<TestDriverState>>,
}

impl TestInputDriver {
    fn new(clock: Arc<TestClock>) -> (Self, TestDriverHandle) {
        let state = Arc::new(Mutex::new(TestDriverState::default()));
        let handle = TestDriverHandle {
            state: Arc::clone(&state),
        };
        (Self { clock, state }, handle)
    }
}

impl InputDriver for TestInputDriver {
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
        guard.held_keys.remove(&key_tag(key));
        Ok(())
    }

    fn mouse_move_normalized(&mut self, _x_norm: f32, _y_norm: f32) -> Result<(), InputError> {
        Ok(())
    }

    fn mouse_move_relative(&mut self, _dx: i32, _dy: i32) -> Result<(), InputError> {
        Ok(())
    }

    fn mouse_down(&mut self, _button: MouseButton) -> Result<(), InputError> {
        Ok(())
    }

    fn mouse_up(&mut self, _button: MouseButton) -> Result<(), InputError> {
        Ok(())
    }

    fn mouse_scroll(&mut self, _delta_notches: i32) -> Result<(), InputError> {
        Ok(())
    }
}

#[derive(Debug, Clone, Copy)]
enum ClockFault {
    Stop,
    Pause,
    Panic,
}

struct TestClock {
    now_ms: AtomicU64,
    faults: Mutex<VecDeque<(u64, ClockFault)>>,
}

impl TestClock {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            now_ms: AtomicU64::new(0),
            faults: Mutex::new(VecDeque::new()),
        })
    }

    fn schedule_fault(&self, at_ms: u64, fault: ClockFault) {
        let mut guard = self.faults.lock().unwrap_or_else(|p| p.into_inner());
        guard.push_back((at_ms, fault));
        let mut items: Vec<_> = guard.drain(..).collect();
        items.sort_by_key(|(ms, _)| *ms);
        guard.extend(items);
    }
}

impl Clock for TestClock {
    fn now_ms(&self) -> u64 {
        self.now_ms.load(Ordering::Acquire)
    }

    fn sleep_interruptible(&self, duration: Duration, signal: &RunSignal) -> WaitOutcome {
        if let Some(state) = signal.interrupted_state() {
            return WaitOutcome::from(state);
        }

        let start = self.now_ms();
        let delta = u64::try_from(duration.as_millis()).unwrap_or(u64::MAX);
        let end = start.saturating_add(delta);

        let triggered = {
            let mut guard = self.faults.lock().unwrap_or_else(|p| p.into_inner());
            match guard.front().copied() {
                Some((at_ms, fault)) if at_ms >= start && at_ms <= end => {
                    guard.pop_front();
                    Some((at_ms, fault))
                }
                _ => None,
            }
        };

        if let Some((at_ms, fault)) = triggered {
            self.now_ms.store(at_ms, Ordering::Release);
            return match fault {
                ClockFault::Stop => {
                    signal.request_stop();
                    WaitOutcome::Stopped
                }
                ClockFault::Pause => {
                    signal.request_pause();
                    WaitOutcome::Paused
                }
                ClockFault::Panic => {
                    panic!("injected mid-tick runner panic");
                }
            };
        }

        self.now_ms.store(end, Ordering::Release);
        WaitOutcome::Completed
    }
}

#[derive(Clone)]
struct TestWindowManager {
    window_present: Arc<AtomicBool>,
    foreground: Arc<AtomicBool>,
}

impl TestWindowManager {
    fn new(present: bool, foreground: bool) -> Self {
        Self {
            window_present: Arc::new(AtomicBool::new(present)),
            foreground: Arc::new(AtomicBool::new(foreground)),
        }
    }

    fn set_present(&self, present: bool) {
        self.window_present.store(present, Ordering::Release);
    }

    fn set_foreground(&self, foreground: bool) {
        self.foreground.store(foreground, Ordering::Release);
    }
}

impl WindowManager for TestWindowManager {
    fn find_game_window(&self) -> Result<Option<WindowInfo>, WindowError> {
        if !self.window_present.load(Ordering::Acquire) {
            return Ok(None);
        }
        Ok(Some(WindowInfo {
            id: WindowId(1),
            title: "Roblox".to_owned(),
            width: 1280,
            height: 720,
            dpi_scale: 1.0,
        }))
    }

    fn focus_window(&self, _id: WindowId) -> Result<(), WindowError> {
        self.foreground.store(true, Ordering::Release);
        Ok(())
    }

    fn is_foreground(&self, _id: WindowId) -> Result<bool, WindowError> {
        Ok(self.foreground.load(Ordering::Acquire))
    }
}

#[derive(Clone)]
struct TestScreenCapture {
    clock: Arc<TestClock>,
    capture_count: Arc<AtomicU64>,
}

impl TestScreenCapture {
    fn new(clock: Arc<TestClock>) -> Self {
        Self {
            clock,
            capture_count: Arc::new(AtomicU64::new(0)),
        }
    }

    fn capture_count(&self) -> u64 {
        self.capture_count.load(Ordering::Acquire)
    }
}

impl ScreenCapture for TestScreenCapture {
    fn capture_client_frame(&self, _window: WindowId) -> Result<FrameBuffer, CaptureError> {
        self.capture_count.fetch_add(1, Ordering::AcqRel);
        Ok(FrameBuffer {
            width: 4,
            height: 4,
            dpi_scale: 1.0,
            captured_at_ms: self.clock.now_ms(),
            bgra_pixels: vec![0u8; 4 * 4 * 4],
        })
    }
}

struct MismatchedVersionStrategy;

impl GatherStrategy for MismatchedVersionStrategy {
    fn id(&self) -> &'static str {
        "incompatible.gather.v99"
    }

    fn api_version(&self) -> u32 {
        99
    }

    fn on_enter_field(&mut self, _field_id: &str) {}

    fn next_step(&mut self, _frame: Option<&FrameBuffer>, _facts: &GameFacts) -> StrategyAction {
        StrategyAction::Yield
    }
}

type StubRunner = EngineRunner<
    TestInputDriver,
    TestClock,
    TestScreenCapture,
    TestWindowManager,
    StubVisionPipeline,
    StubGatherStrategy,
>;

fn build_stub_runner(
    config: AppConfig,
) -> (
    StubRunner,
    Arc<TestClock>,
    TestDriverHandle,
    TestWindowManager,
    TestScreenCapture,
) {
    let clock = TestClock::new();
    let (driver, handle) = TestInputDriver::new(Arc::clone(&clock));
    let controller = SafeInputController::new(driver, Arc::clone(&clock));
    let capture = TestScreenCapture::new(Arc::clone(&clock));
    let window_manager = TestWindowManager::new(true, true);

    let runner = match EngineRunner::new(
        controller,
        capture.clone(),
        window_manager.clone(),
        StubVisionPipeline::new(),
        StubGatherStrategy::new(),
        config,
        RunMode::DryRun,
    ) {
        Ok(runner) => runner,
        Err(err) => panic!("StubGatherStrategy must match PLUGIN_API_VERSION: {err}"),
    };

    (runner, clock, handle, window_manager, capture)
}

#[test]
fn engine_runner_lifecycle_transitions_and_invalid_guards() {
    let (mut runner, _, _, _, _) = build_stub_runner(AppConfig::default());

    assert_eq!(runner.lifecycle(), LifecycleState::Idle);
    assert_eq!(runner.phase(), GameplayPhase::Idle);

    // Invalid guards from Idle
    assert!(matches!(
        runner.pause(),
        Err(EngineError::InvalidTransition {
            from: LifecycleState::Idle,
            action: "pause",
        })
    ));
    assert!(matches!(
        runner.resume(),
        Err(EngineError::InvalidTransition {
            from: LifecycleState::Idle,
            action: "resume",
        })
    ));

    // Idempotent stop on Idle
    let stopped_idle = runner.stop();
    assert_eq!(stopped_idle.lifecycle, LifecycleState::Idle);
    assert_eq!(stopped_idle.phase, GameplayPhase::Idle);

    // Idle -> Running
    let started = runner.start().unwrap();
    assert_eq!(started.lifecycle, LifecycleState::Running);
    assert_eq!(started.phase, GameplayPhase::Gathering);

    // Invalid guards from Running
    assert!(matches!(
        runner.start(),
        Err(EngineError::InvalidTransition {
            from: LifecycleState::Running,
            action: "start",
        })
    ));
    assert!(matches!(
        runner.resume(),
        Err(EngineError::InvalidTransition {
            from: LifecycleState::Running,
            action: "resume",
        })
    ));

    // Running -> Paused -> Running -> Idle
    let paused = runner.pause().unwrap();
    assert_eq!(paused.lifecycle, LifecycleState::Paused);
    assert!(matches!(
        runner.pause(),
        Err(EngineError::InvalidTransition {
            from: LifecycleState::Paused,
            action: "pause",
        })
    ));

    let resumed = runner.resume().unwrap();
    assert_eq!(resumed.lifecycle, LifecycleState::Running);

    let stopped = runner.stop();
    assert_eq!(stopped.lifecycle, LifecycleState::Idle);
    assert_eq!(stopped.phase, GameplayPhase::Idle);
}

#[test]
fn engine_runner_rejects_mismatched_plugin_api_version() {
    let clock = TestClock::new();
    let (driver, _) = TestInputDriver::new(Arc::clone(&clock));
    let controller = SafeInputController::new(driver, Arc::clone(&clock));

    let result = EngineRunner::new(
        controller,
        TestScreenCapture::new(Arc::clone(&clock)),
        TestWindowManager::new(true, true),
        StubVisionPipeline::new(),
        MismatchedVersionStrategy,
        AppConfig::default(),
        RunMode::DryRun,
    );

    assert!(matches!(
        result,
        Err(EngineError::UnsupportedStrategyVersion {
            ref strategy_id,
            found: 99,
            expected,
        }) if strategy_id == "incompatible.gather.v99" && expected == PLUGIN_API_VERSION
    ));
}

#[test]
fn engine_runner_priority_ladder_select_gameplay_phase() {
    // 1. Disconnected preempts everything
    let all_active = GameFacts {
        is_disconnected: true,
        is_dead: true,
        hive_slot: None,
        is_converting: true,
        bag_fill_pct: 100.0,
        ..GameFacts::default()
    };
    assert_eq!(
        select_gameplay_phase(&all_active, true),
        GameplayPhase::Reconnecting
    );

    // 2. Dead preempts ClaimingHive, Converting, ReturningToHive
    let dead_facts = GameFacts {
        is_dead: true,
        hive_slot: None,
        is_converting: true,
        bag_fill_pct: 99.0,
        ..GameFacts::default()
    };
    assert_eq!(
        select_gameplay_phase(&dead_facts, true),
        GameplayPhase::Recovering
    );

    // 3. ClaimingHive when required and hive_slot is None
    let claim_facts = GameFacts {
        hive_slot: None,
        is_converting: true,
        bag_fill_pct: 98.0,
        ..GameFacts::default()
    };
    assert_eq!(
        select_gameplay_phase(&claim_facts, true),
        GameplayPhase::ClaimingHive
    );
    // When hive claim is not required (Phase 1 default), fall through to Converting
    assert_eq!(
        select_gameplay_phase(&claim_facts, false),
        GameplayPhase::Converting
    );

    // 4. Converting preempts ReturningToHive
    let converting_facts = GameFacts {
        hive_slot: Some(1),
        is_converting: true,
        bag_fill_pct: 99.0,
        ..GameFacts::default()
    };
    assert_eq!(
        select_gameplay_phase(&converting_facts, true),
        GameplayPhase::Converting
    );

    // 5. Bag full threshold -> ReturningToHive
    let full_bag_facts = GameFacts {
        hive_slot: Some(1),
        bag_fill_pct: BAG_FULL_THRESHOLD_PCT,
        ..GameFacts::default()
    };
    assert_eq!(
        select_gameplay_phase(&full_bag_facts, true),
        GameplayPhase::ReturningToHive
    );

    // 6. Below threshold -> Gathering
    let gathering_facts = GameFacts {
        hive_slot: Some(1),
        bag_fill_pct: BAG_FULL_THRESHOLD_PCT - 0.1,
        ..GameFacts::default()
    };
    assert_eq!(
        select_gameplay_phase(&gathering_facts, true),
        GameplayPhase::Gathering
    );
}

#[test]
fn engine_runner_drives_stub_vision_and_stub_gather_strategy() {
    let (mut runner, _, handle, _, _) = build_stub_runner(AppConfig::default());
    runner.start().unwrap();

    let expected_actions = [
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

    for (idx, expected_action) in expected_actions.into_iter().enumerate() {
        let report = runner.tick().unwrap();
        assert_eq!(report.step_outcome, StepOutcome::Completed);
        assert_eq!(report.action_executed, Some(expected_action));
        assert_eq!(report.snapshot.lifecycle, LifecycleState::Running);
        assert_eq!(report.snapshot.phase, GameplayPhase::Gathering);
        assert_eq!(report.snapshot.tick_count, (idx + 1) as u64);
        assert_eq!(report.snapshot.held_key_count, 0);
        assert_eq!(
            report.snapshot.active_strategy_id,
            prism_protocol::DEFAULT_GATHER_STRATEGY_ID
        );
        assert_eq!(
            StubGatherStrategy::new().id(),
            prism_protocol::DEFAULT_GATHER_STRATEGY_ID
        );
        assert!(report.snapshot.dry_run);
        assert!(handle.held_keys_is_empty());
    }

    let final_snap = runner.snapshot();
    assert_eq!(final_snap.tick_count, 5);
    assert_eq!(final_snap.virtual_ms, 900);
    assert_eq!(final_snap.held_key_count, 0);
    assert_eq!(
        handle.events(),
        vec![
            (0, DriverEvent::KeyDown(LogicalKey::W)),
            (200, DriverEvent::KeyUp(LogicalKey::W)),
            (200, DriverEvent::KeyDown(LogicalKey::D)),
            (400, DriverEvent::KeyUp(LogicalKey::D)),
            (400, DriverEvent::KeyDown(LogicalKey::S)),
            (600, DriverEvent::KeyUp(LogicalKey::S)),
            (600, DriverEvent::KeyDown(LogicalKey::A)),
            (800, DriverEvent::KeyUp(LogicalKey::A)),
        ]
    );
}

#[test]
fn engine_runner_focus_loss_and_missing_window_auto_pause_zero_input() {
    let (mut runner, _, handle, window_manager, capture) = build_stub_runner(AppConfig::default());
    runner.start().unwrap();

    // Case 1: Window not foreground -> auto-pause, warn log, zero input
    window_manager.set_foreground(false);
    let report = runner.tick().unwrap();
    assert_eq!(
        report.step_outcome,
        StepOutcome::Interrupted(SignalState::FocusLost)
    );
    assert_eq!(report.action_executed, None);
    assert_eq!(report.snapshot.lifecycle, LifecycleState::Paused);
    assert_eq!(report.snapshot.held_key_count, 0);
    assert_eq!(handle.key_down_count(), 0);
    assert_eq!(capture.capture_count(), 0);
    assert!(report.logs.iter().any(|l| l.level == LogLevel::Warn));

    // Restore focus, resume, verify fresh capture + gathering resumes
    window_manager.set_foreground(true);
    runner.resume().unwrap();
    let resumed_report = runner.tick().unwrap();
    assert_eq!(resumed_report.step_outcome, StepOutcome::Completed);
    assert_eq!(resumed_report.snapshot.lifecycle, LifecycleState::Running);
    assert_eq!(capture.capture_count(), 1);
    assert_eq!(handle.key_down_count(), 1);
    assert_eq!(resumed_report.snapshot.held_key_count, 0);

    // Case 2: Missing game window -> auto-pause, warn log, zero new input
    window_manager.set_present(false);
    let missing_report = runner.tick().unwrap();
    assert_eq!(
        missing_report.step_outcome,
        StepOutcome::Interrupted(SignalState::FocusLost)
    );
    assert_eq!(missing_report.action_executed, None);
    assert_eq!(missing_report.snapshot.lifecycle, LifecycleState::Paused);
    assert_eq!(missing_report.snapshot.held_key_count, 0);
    assert_eq!(handle.key_down_count(), 1);
    assert_eq!(capture.capture_count(), 1);
    assert!(
        missing_report
            .logs
            .iter()
            .any(|l| l.level == LogLevel::Warn)
    );
}

#[test]
fn engine_runner_mid_tick_stop_and_pause_signals_release_keys_and_sync_lifecycle() {
    // Subcase A: Mid-hold Stop -> releases held keys and transitions to Idle/Idle
    {
        let (mut runner, clock, handle, _, _) = build_stub_runner(AppConfig::default());
        runner.start().unwrap();
        let signal = runner.signal();
        assert_eq!(signal.state(), SignalState::Running);

        clock.schedule_fault(75, ClockFault::Stop);
        let report = runner.tick().unwrap();

        assert_eq!(
            report.step_outcome,
            StepOutcome::Interrupted(SignalState::Stopped)
        );
        assert_eq!(report.snapshot.lifecycle, LifecycleState::Idle);
        assert_eq!(report.snapshot.phase, GameplayPhase::Idle);
        assert_eq!(report.snapshot.held_key_count, 0);
        assert!(handle.held_keys_is_empty());
        assert_eq!(
            handle.events(),
            vec![
                (0, DriverEvent::KeyDown(LogicalKey::W)),
                (75, DriverEvent::KeyUp(LogicalKey::W)),
            ]
        );
    }

    // Subcase B: Mid-hold Pause -> releases held keys and transitions to Paused
    {
        let (mut runner, clock, handle, _, _) = build_stub_runner(AppConfig::default());
        runner.start().unwrap();

        clock.schedule_fault(90, ClockFault::Pause);
        let report = runner.tick().unwrap();

        assert_eq!(
            report.step_outcome,
            StepOutcome::Interrupted(SignalState::Paused)
        );
        assert_eq!(report.snapshot.lifecycle, LifecycleState::Paused);
        assert_eq!(report.snapshot.held_key_count, 0);
        assert!(handle.held_keys_is_empty());
        assert_eq!(
            handle.events(),
            vec![
                (0, DriverEvent::KeyDown(LogicalKey::W)),
                (90, DriverEvent::KeyUp(LogicalKey::W)),
            ]
        );
    }
}

#[test]
fn engine_runner_apply_command_and_update_config() {
    let (mut runner, _, _, window_manager, _) = build_stub_runner(AppConfig::default());

    let started = runner.apply_command(MacroCommand::Start).unwrap();
    assert_eq!(started.lifecycle, LifecycleState::Running);

    let paused = runner.apply_command(MacroCommand::Pause).unwrap();
    assert_eq!(paused.lifecycle, LifecycleState::Paused);

    let resumed = runner.apply_command(MacroCommand::Resume).unwrap();
    assert_eq!(resumed.lifecycle, LifecycleState::Running);

    let updated_cfg = AppConfig {
        profile_name: "pine-overnight".to_owned(),
        auto_pause_on_focus_loss: false,
        ..AppConfig::default()
    };
    let updated_snap = runner
        .apply_command(MacroCommand::UpdateConfig(updated_cfg))
        .unwrap();
    assert_eq!(updated_snap.active_profile, "pine-overnight");
    assert!(!runner.config().auto_pause_on_focus_loss);

    // Focus loss with auto_pause_on_focus_loss = false still emits zero input without pausing lifecycle
    window_manager.set_foreground(false);
    let report = runner.tick().unwrap();
    assert_eq!(
        report.step_outcome,
        StepOutcome::Interrupted(SignalState::FocusLost)
    );
    assert_eq!(report.snapshot.lifecycle, LifecycleState::Running);

    let stopped = runner.apply_command(MacroCommand::Stop).unwrap();
    assert_eq!(stopped.lifecycle, LifecycleState::Idle);
    assert_eq!(stopped.phase, GameplayPhase::Idle);
}

struct ScriptedVisionPipeline {
    facts: VecDeque<GameFacts>,
}

impl ScriptedVisionPipeline {
    fn new(facts: impl IntoIterator<Item = GameFacts>) -> Self {
        Self {
            facts: facts.into_iter().collect(),
        }
    }
}

impl VisionPipeline for ScriptedVisionPipeline {
    fn analyze(&mut self, _frame: &FrameBuffer) -> Result<GameFacts, VisionError> {
        Ok(self.facts.pop_front().unwrap_or_default())
    }
}

#[test]
fn engine_runner_drop_releases_held_keys_on_mid_tick_panic() {
    let (mut runner, clock, handle, _, _) = build_stub_runner(AppConfig::default());
    runner.start().unwrap();
    clock.schedule_fault(80, ClockFault::Panic);

    let unwind = catch_unwind(AssertUnwindSafe(move || {
        let _ = runner.tick();
    }));

    assert!(unwind.is_err(), "mid-tick panic must unwind");
    assert!(
        handle.held_keys_is_empty(),
        "Dropping EngineRunner on panic unwind must release all held keys"
    );
    assert_eq!(
        handle.events(),
        vec![
            (0, DriverEvent::KeyDown(LogicalKey::W)),
            (80, DriverEvent::KeyUp(LogicalKey::W)),
        ]
    );
}

#[test]
fn engine_runner_non_gathering_phases_emit_zero_movement_keys() {
    let clock = TestClock::new();
    let (driver, handle) = TestInputDriver::new(Arc::clone(&clock));
    let controller = SafeInputController::new(driver, Arc::clone(&clock));

    let scripted_facts = [
        (
            GameFacts {
                is_disconnected: true,
                ..GameFacts::default()
            },
            GameplayPhase::Reconnecting,
        ),
        (
            GameFacts {
                is_dead: true,
                ..GameFacts::default()
            },
            GameplayPhase::Recovering,
        ),
        (
            GameFacts {
                is_converting: true,
                ..GameFacts::default()
            },
            GameplayPhase::Converting,
        ),
        (
            GameFacts {
                bag_fill_pct: 98.0,
                ..GameFacts::default()
            },
            GameplayPhase::ReturningToHive,
        ),
    ];

    let vision = ScriptedVisionPipeline::new(scripted_facts.iter().map(|(f, _)| f.clone()));
    let mut runner = EngineRunner::new(
        controller,
        TestScreenCapture::new(Arc::clone(&clock)),
        TestWindowManager::new(true, true),
        vision,
        StubGatherStrategy::new(),
        AppConfig::default(),
        RunMode::DryRun,
    )
    .unwrap();

    runner.start().unwrap();

    for (_, expected_phase) in scripted_facts {
        let report = runner.tick().unwrap();
        assert_eq!(report.step_outcome, StepOutcome::Completed);
        assert_eq!(report.snapshot.phase, expected_phase);
        assert_eq!(
            report.action_executed,
            Some(StrategyAction::Wait {
                duration_ms: IDLE_PHASE_WAIT_MS,
            })
        );
        assert_eq!(report.snapshot.held_key_count, 0);
        assert_eq!(handle.key_down_count(), 0);
    }

    assert_eq!(runner.snapshot().virtual_ms, IDLE_PHASE_WAIT_MS * 4);
    assert!(handle.held_keys_is_empty());
}

#[test]
fn engine_runner_ipc_error_conversion_is_sanitized() {
    let cases = [
        (
            EngineError::InvalidTransition {
                from: LifecycleState::Idle,
                action: "pause",
            },
            IpcErrorCode::InvalidState,
            None,
        ),
        (
            EngineError::UnsupportedStrategyVersion {
                strategy_id: "plugin.v99".to_owned(),
                found: 99,
                expected: PLUGIN_API_VERSION,
            },
            IpcErrorCode::InternalError,
            Some("strategy=plugin.v99 found_api_version=99 expected_api_version=1"),
        ),
        (
            EngineError::UnsupportedStrategyVersion {
                strategy_id: "C:\\Users\\alice\\plugin".to_owned(),
                found: 2,
                expected: PLUGIN_API_VERSION,
            },
            IpcErrorCode::InternalError,
            Some("strategy=unknown found_api_version=2 expected_api_version=1"),
        ),
        (
            EngineError::Capture(CaptureError::WindowNotFound),
            IpcErrorCode::BackendUnavailable,
            Some("reason=window_not_found"),
        ),
        (
            EngineError::Capture(CaptureError::CaptureFailed(
                "C:\\internal\\driver\\panic_trace".to_owned(),
            )),
            IpcErrorCode::BackendUnavailable,
            Some("reason=capture_failed"),
        ),
        (
            EngineError::Capture(CaptureError::Unsupported(
                "/home/alice/dxgi_panic".to_owned(),
            )),
            IpcErrorCode::BackendUnavailable,
            Some("reason=unsupported"),
        ),
        (
            EngineError::Window(WindowError::WindowNotFound),
            IpcErrorCode::BackendUnavailable,
            Some("reason=window_not_found"),
        ),
        (
            EngineError::Window(WindowError::FocusFailed(
                "C:\\Windows\\System32\\user32.dll".to_owned(),
            )),
            IpcErrorCode::BackendUnavailable,
            Some("reason=focus_failed"),
        ),
        (
            EngineError::Window(WindowError::Unsupported(
                "C:\\Users\\bob\\win32.rs:12 panic".to_owned(),
            )),
            IpcErrorCode::BackendUnavailable,
            Some("reason=unsupported"),
        ),
        (
            EngineError::Vision(VisionError::InvalidFrameDimensions {
                width: 0,
                height: 0,
            }),
            IpcErrorCode::InternalError,
            Some("reason=invalid_frame_dimensions width=0 height=0"),
        ),
        (
            EngineError::Vision(VisionError::InvalidPixelBufferLen {
                expected: 16,
                actual: 4,
            }),
            IpcErrorCode::InternalError,
            Some("reason=invalid_pixel_buffer_len expected=16 actual=4"),
        ),
        (
            EngineError::Input(InputError::DeviceBusy),
            IpcErrorCode::InternalError,
            Some("reason=device_busy"),
        ),
        (
            EngineError::Input(InputError::InvalidCoordinate(
                "C:\\Users\\secret\\coords.txt".to_owned(),
            )),
            IpcErrorCode::InternalError,
            Some("reason=invalid_coordinate"),
        ),
        (
            EngineError::Input(InputError::SynthesisFailed(
                "panic at crates/prism-core/src/input.rs:42".to_owned(),
            )),
            IpcErrorCode::InternalError,
            Some("reason=synthesis_failed"),
        ),
        (
            EngineError::Input(InputError::Unsupported("/tmp/sendinput_panic".to_owned())),
            IpcErrorCode::InternalError,
            Some("reason=unsupported"),
        ),
    ];

    for (err, expected_code, expected_details) in cases {
        let ipc: IpcError = err.into();
        assert_eq!(ipc.code, expected_code);
        assert_eq!(ipc.details.as_deref(), expected_details);
        assert!(
            !ipc.message.trim().is_empty(),
            "user-facing IPC message must be non-empty"
        );
        for (field, value) in [
            ("message", ipc.message.as_str()),
            ("details", ipc.details.as_deref().unwrap_or("")),
        ] {
            assert!(
                !value.contains("C:\\")
                    && !value.contains("/src/")
                    && !value.contains("/home/")
                    && !value.contains("/tmp/")
                    && !value.contains("user32.dll")
                    && !value.contains("panic"),
                "IPC {field} must not expose raw paths, DLL names, or panic traces: {value}"
            );
        }
    }
}

#[test]
fn engine_runner_deduplicates_consecutive_focus_lost_warnings_when_auto_pause_disabled() {
    let cfg = AppConfig {
        auto_pause_on_focus_loss: false,
        ..AppConfig::default()
    };
    let (mut runner, _, handle, window_manager, _) = build_stub_runner(cfg);
    runner.start().unwrap();

    // First unfocused tick emits exactly one Warn log and keeps lifecycle Running.
    window_manager.set_foreground(false);
    let first = runner.tick().unwrap();
    assert_eq!(first.snapshot.lifecycle, LifecycleState::Running);
    assert_eq!(
        first
            .logs
            .iter()
            .filter(|l| l.level == LogLevel::Warn)
            .count(),
        1
    );

    // Subsequent consecutive unfocused ticks emit zero duplicate Warn logs and zero input.
    for _ in 0..5 {
        let next = runner.tick().unwrap();
        assert_eq!(next.snapshot.lifecycle, LifecycleState::Running);
        assert!(
            next.logs.is_empty(),
            "consecutive unfocused ticks must not flood duplicate Warn logs"
        );
    }
    assert_eq!(handle.key_down_count(), 0);

    // Regaining focus resumes ticking and resets deduplication.
    window_manager.set_foreground(true);
    let recovered = runner.tick().unwrap();
    assert_eq!(recovered.step_outcome, StepOutcome::Completed);
    assert_eq!(handle.key_down_count(), 1);

    // Losing focus again emits one fresh Warn log.
    window_manager.set_foreground(false);
    let second_loss = runner.tick().unwrap();
    assert_eq!(
        second_loss
            .logs
            .iter()
            .filter(|l| l.level == LogLevel::Warn)
            .count(),
        1
    );
}
