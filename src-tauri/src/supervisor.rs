//! Background macro supervision, `<= 10 Hz` snapshot throttling, `--dry-run` / `Win32AdapterStub`
//! engine orchestration, and `ConfigStore` profile CRUD (`D-09`, `D-13`, `D-14`, `D-15`).

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use prism_core::{ConfigStore, EngineError, EngineRunner, EngineTickReport, SafeInputController};
use prism_platform_win32::Win32AdapterStub;
use prism_plugins_api::StubGatherStrategy;
use prism_ports::{RunSignal, SignalState};
use prism_protocol::{
    AppConfig, DEFAULT_PROFILE_NAME, EngineSnapshot, IpcError, IpcErrorCode, LifecycleState,
    LogEvent, LogLevel, MacroCommand, RunMode, SNAPSHOT_MIN_INTERVAL_MS,
};
#[cfg(test)]
use prism_sim_harness::{FaultKind, RecorderHandle, VirtualClock};
use prism_sim_harness::{DryRunBundle, build_dry_run_runner_with_retention};
use prism_vision::StubVisionPipeline;

/// Default wall-clock pacing interval for the dry-run worker loop (`100ms` = `10 Hz`).
pub const DRY_RUN_TICK_PACE_MS: u64 = SNAPSHOT_MIN_INTERVAL_MS;

const LOG_TARGET_SUPERVISOR: &str = "prism_app::supervisor";

type LiveStubEngine = EngineRunner<
    Win32AdapterStub,
    Win32AdapterStub,
    Win32AdapterStub,
    Win32AdapterStub,
    StubVisionPipeline,
    StubGatherStrategy,
>;

/// Sink abstraction decoupling [`MacroSupervisor`] broadcasts from `tauri::AppHandle`
/// so throttling, lifecycle emissions, and shutdown verify headlessly in `cargo test`.
pub trait TelemetrySink: Send + Sync {
    /// Broadcasts an immutable [`EngineSnapshot`] to subscribers (`prism://snapshot`).
    fn emit_snapshot(&self, snapshot: &EngineSnapshot);

    /// Broadcasts a structured [`LogEvent`] to subscribers (`prism://log`).
    fn emit_log(&self, event: &LogEvent);
}

/// Rate limiter enforcing `<= 10 Hz` steady-state snapshot emission while passing lifecycle
/// transitions through immediately.
#[derive(Debug, Clone)]
pub struct SnapshotThrottle {
    min_interval: Duration,
    last_emitted_at: Option<Instant>,
    last_lifecycle: Option<LifecycleState>,
}

impl SnapshotThrottle {
    /// Creates a new [`SnapshotThrottle`] enforcing at least `min_interval_ms` between
    /// same-lifecycle snapshot broadcasts.
    pub fn new(min_interval_ms: u64) -> Self {
        Self {
            min_interval: Duration::from_millis(min_interval_ms),
            last_emitted_at: None,
            last_lifecycle: None,
        }
    }

    /// Returns `true` when `snapshot` should be emitted at `now`, updating the watermark.
    ///
    /// Lifecycle transitions always pass immediately regardless of elapsed time.
    pub fn should_emit_at(&mut self, snapshot: &EngineSnapshot, now: Instant) -> bool {
        let lifecycle_changed = self.last_lifecycle != Some(snapshot.lifecycle);
        let interval_elapsed = match self.last_emitted_at {
            None => true,
            Some(prev) => now.saturating_duration_since(prev) >= self.min_interval,
        };

        if lifecycle_changed || interval_elapsed {
            self.last_emitted_at = Some(now);
            self.last_lifecycle = Some(snapshot.lifecycle);
            true
        } else {
            false
        }
    }

    /// Records an explicit command or profile update emission at `now`.
    pub fn force_emit_at(&mut self, snapshot: &EngineSnapshot, now: Instant) {
        self.last_emitted_at = Some(now);
        self.last_lifecycle = Some(snapshot.lifecycle);
    }
}

enum SupervisorEngine {
    DryRun(Box<DryRunBundle>),
    Live(Box<LiveStubEngine>),
}

impl SupervisorEngine {
    fn new(run_mode: RunMode, config: AppConfig) -> Result<Self, EngineError> {
        match run_mode {
            RunMode::DryRun => {
                // Streaming zero-retention mode prevents unbounded RAM growth during long
                // interactive dry-run sessions (T-01-20).
                let bundle = build_dry_run_runner_with_retention(config, false)?;
                Ok(Self::DryRun(Box::new(bundle)))
            }
            RunMode::Live => {
                let clock = Arc::new(Win32AdapterStub::new());
                let input = SafeInputController::new(Win32AdapterStub::new(), clock);
                let runner = EngineRunner::new(
                    input,
                    Win32AdapterStub::new(),
                    Win32AdapterStub::new(),
                    StubVisionPipeline::new(),
                    StubGatherStrategy::new(),
                    config,
                    RunMode::Live,
                )?;
                Ok(Self::Live(Box::new(runner)))
            }
        }
    }

    fn snapshot(&self) -> EngineSnapshot {
        match self {
            Self::DryRun(bundle) => bundle.runner.snapshot(),
            Self::Live(runner) => runner.snapshot(),
        }
    }

    fn signal(&self) -> Arc<RunSignal> {
        match self {
            Self::DryRun(bundle) => bundle.runner.signal(),
            Self::Live(runner) => runner.signal(),
        }
    }

    fn apply_command(&mut self, cmd: MacroCommand) -> Result<EngineSnapshot, EngineError> {
        match self {
            Self::DryRun(bundle) => bundle.runner.apply_command(cmd),
            Self::Live(runner) => runner.apply_command(cmd),
        }
    }

    fn tick(&mut self) -> Result<EngineTickReport, EngineError> {
        match self {
            Self::DryRun(bundle) => bundle.runner.tick(),
            Self::Live(runner) => runner.tick(),
        }
    }

    fn lifecycle(&self) -> LifecycleState {
        match self {
            Self::DryRun(bundle) => bundle.runner.lifecycle(),
            Self::Live(runner) => runner.lifecycle(),
        }
    }

    #[cfg(test)]
    fn dry_run_recorder(&self) -> Option<RecorderHandle> {
        match self {
            Self::DryRun(bundle) => Some(bundle.recorder.clone()),
            Self::Live(_) => None,
        }
    }

    #[cfg(test)]
    fn dry_run_clock(&self) -> Option<Arc<VirtualClock>> {
        match self {
            Self::DryRun(bundle) => Some(Arc::clone(&bundle.clock)),
            Self::Live(_) => None,
        }
    }
}

struct TelemetryBatch {
    logs: Vec<LogEvent>,
    snapshot: Option<EngineSnapshot>,
}

struct SupervisorState {
    engine: SupervisorEngine,
    config_store: ConfigStore,
    throttle: SnapshotThrottle,
}

struct SupervisorShared {
    state: Mutex<SupervisorState>,
    telemetry_queue: Mutex<VecDeque<TelemetryBatch>>,
    telemetry_drain_lock: Mutex<()>,
    wakeup: Condvar,
    shutdown: AtomicBool,
    is_running: AtomicBool,
    signal: Arc<RunSignal>,
    sink: Arc<dyn TelemetrySink>,
}

impl SupervisorShared {
    /// Enqueues a telemetry batch while the caller holds `self.state` so delivery order
    /// strictly matches the state mutation order across worker and command threads.
    fn enqueue_telemetry(&self, logs: Vec<LogEvent>, snapshot: Option<EngineSnapshot>) {
        if logs.is_empty() && snapshot.is_none() {
            return;
        }
        let mut queue = lock_unpoisoned(&self.telemetry_queue);
        queue.push_back(TelemetryBatch { logs, snapshot });
    }

    /// Drains queued telemetry batches in strict FIFO order without holding `self.state`.
    fn drain_telemetry(&self) {
        let _drain_guard = lock_unpoisoned(&self.telemetry_drain_lock);
        loop {
            let next_batch = {
                let mut queue = lock_unpoisoned(&self.telemetry_queue);
                queue.pop_front()
            };
            let Some(batch) = next_batch else {
                break;
            };
            for log in &batch.logs {
                self.sink.emit_log(log);
            }
            if let Some(snapshot) = &batch.snapshot {
                self.sink.emit_snapshot(snapshot);
            }
        }
    }
}

fn lock_unpoisoned<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn worker_loop(shared: Arc<SupervisorShared>) {
    let pace = Duration::from_millis(DRY_RUN_TICK_PACE_MS);

    loop {
        if shared.shutdown.load(Ordering::Acquire) {
            break;
        }

        // Wait without busy-spinning while Idle or Paused.
        {
            let mut guard = lock_unpoisoned(&shared.state);
            while !shared.shutdown.load(Ordering::Acquire)
                && guard.engine.lifecycle() != LifecycleState::Running
            {
                guard = shared
                    .wakeup
                    .wait(guard)
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
            }
            if shared.shutdown.load(Ordering::Acquire) {
                break;
            }
        }

        // Execute one engine tick under lock, enqueue telemetry while holding state to preserve
        // strict FIFO ordering, then drop lock before draining telemetry to subscribers.
        {
            let mut guard = lock_unpoisoned(&shared.state);
            if shared.shutdown.load(Ordering::Acquire) {
                break;
            }
            let mut emit_snapshot: Option<EngineSnapshot> = None;
            let mut emit_logs: Vec<LogEvent> = Vec::new();
            if guard.engine.lifecycle() == LifecycleState::Running {
                let tick_result =
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| guard.engine.tick()));
                match tick_result {
                    Ok(Ok(report)) => {
                        if report.snapshot.lifecycle != LifecycleState::Running {
                            shared.is_running.store(false, Ordering::Release);
                        }
                        if guard
                            .throttle
                            .should_emit_at(&report.snapshot, Instant::now())
                        {
                            emit_snapshot = Some(report.snapshot);
                        }
                        emit_logs = report.logs;
                    }
                    Ok(Err(engine_err)) => {
                        let ipc_err = IpcError::from(engine_err);
                        let snapshot = guard
                            .engine
                            .apply_command(MacroCommand::Stop)
                            .unwrap_or_else(|_| guard.engine.snapshot());
                        shared.is_running.store(false, Ordering::Release);
                        guard.throttle.force_emit_at(&snapshot, Instant::now());
                        emit_logs.push(LogEvent::new(
                            snapshot.virtual_ms,
                            LogLevel::Error,
                            LOG_TARGET_SUPERVISOR,
                            ipc_err.message,
                        ));
                        emit_snapshot = Some(snapshot);
                    }
                    Err(_panic_payload) => {
                        let snapshot = guard
                            .engine
                            .apply_command(MacroCommand::Stop)
                            .unwrap_or_else(|_| guard.engine.snapshot());
                        shared.is_running.store(false, Ordering::Release);
                        guard.throttle.force_emit_at(&snapshot, Instant::now());
                        emit_logs.push(LogEvent::new(
                            snapshot.virtual_ms,
                            LogLevel::Error,
                            LOG_TARGET_SUPERVISOR,
                            "Macro worker recovered from an unexpected internal error; all held inputs were released.",
                        ));
                        emit_snapshot = Some(snapshot);
                    }
                }
            }
            shared.enqueue_telemetry(emit_logs, emit_snapshot);
        }

        shared.drain_telemetry();

        // Pace the next tick using Condvar::wait_timeout (zero std::thread::sleep) so Stop,
        // Pause, and Drop wake immediately. Keep pacing during FocusLost when
        // auto_pause_on_focus_loss == false so the worker does not busy-spin at 100% CPU.
        let guard = lock_unpoisoned(&shared.state);
        let signal_state = shared.signal.state();
        if !shared.shutdown.load(Ordering::Acquire)
            && guard.engine.lifecycle() == LifecycleState::Running
            && matches!(signal_state, SignalState::Running | SignalState::FocusLost)
        {
            let _ = shared
                .wakeup
                .wait_timeout(guard, pace)
                .unwrap_or_else(|poisoned| poisoned.into_inner());
        }
    }
}

/// Thread-safe backend supervisor managing engine execution, throttled telemetry, and profiles.
pub struct MacroSupervisor {
    shared: Arc<SupervisorShared>,
    worker: Option<JoinHandle<()>>,
}

impl MacroSupervisor {
    /// Constructs a new [`MacroSupervisor`] backed by `prism-sim-harness` (`RunMode::DryRun`)
    /// or `Win32AdapterStub` (`RunMode::Live`).
    pub fn new(
        run_mode: RunMode,
        config_store: ConfigStore,
        sink: Arc<dyn TelemetrySink>,
    ) -> Result<Self, IpcError> {
        let initial_config = config_store
            .load_or_default(DEFAULT_PROFILE_NAME)
            .unwrap_or_default();

        let engine = SupervisorEngine::new(run_mode, initial_config)?;
        let signal = engine.signal();
        let shared = Arc::new(SupervisorShared {
            state: Mutex::new(SupervisorState {
                engine,
                config_store,
                throttle: SnapshotThrottle::new(SNAPSHOT_MIN_INTERVAL_MS),
            }),
            telemetry_queue: Mutex::new(VecDeque::new()),
            telemetry_drain_lock: Mutex::new(()),
            wakeup: Condvar::new(),
            shutdown: AtomicBool::new(false),
            is_running: AtomicBool::new(false),
            signal,
            sink,
        });

        let worker_shared = Arc::clone(&shared);
        let worker = thread::Builder::new()
            .name("prism-macro-worker".to_owned())
            .spawn(move || worker_loop(worker_shared))
            .map_err(|err| {
                IpcError::new(
                    IpcErrorCode::InternalError,
                    "Unable to start the background macro worker thread.",
                )
                .with_details(err.kind().to_string())
            })?;

        Ok(Self {
            shared,
            worker: Some(worker),
        })
    }

    /// Returns the latest immutable [`EngineSnapshot`].
    pub fn get_snapshot(&self) -> Result<EngineSnapshot, IpcError> {
        let guard = lock_unpoisoned(&self.shared.state);
        Ok(guard.engine.snapshot())
    }

    /// Transitions `Idle -> Running` and wakes the background worker.
    pub fn start_macro(&self) -> Result<EngineSnapshot, IpcError> {
        let snapshot = {
            let mut guard = lock_unpoisoned(&self.shared.state);
            let snapshot = guard.engine.apply_command(MacroCommand::Start)?;
            self.shared.is_running.store(true, Ordering::Release);
            guard.throttle.force_emit_at(&snapshot, Instant::now());
            self.shared.enqueue_telemetry(
                vec![LogEvent::new(
                    snapshot.virtual_ms,
                    LogLevel::Info,
                    LOG_TARGET_SUPERVISOR,
                    "Macro started.",
                )],
                Some(snapshot.clone()),
            );
            self.shared.wakeup.notify_all();
            snapshot
        };

        self.shared.drain_telemetry();
        Ok(snapshot)
    }

    /// Transitions `Running -> Paused`, interrupts `RunSignal`, and releases all held inputs.
    pub fn pause_macro(&self) -> Result<EngineSnapshot, IpcError> {
        if self
            .shared
            .is_running
            .compare_exchange(true, false, Ordering::AcqRel, Ordering::Acquire)
            .is_err()
        {
            return Err(IpcError::new(
                IpcErrorCode::InvalidState,
                "Cannot pause macro unless it is currently running.",
            ));
        }

        // Atomically interrupt Running -> Paused before taking the state mutex without
        // ever overwriting a concurrent SignalState::Stopped transition.
        let _ = self.shared.signal.request_pause_if_running();
        self.shared.wakeup.notify_all();

        let snapshot = {
            let mut guard = lock_unpoisoned(&self.shared.state);
            let snapshot = match guard.engine.lifecycle() {
                LifecycleState::Running => guard.engine.apply_command(MacroCommand::Pause)?,
                LifecycleState::Paused => {
                    // Worker already observed SignalState::Paused inside tick() and released
                    // all held keys cleanly.
                    guard.engine.snapshot()
                }
                LifecycleState::Idle | LifecycleState::Starting | LifecycleState::Stopping => {
                    return Err(IpcError::new(
                        IpcErrorCode::InvalidState,
                        "Cannot pause macro because it is no longer running.",
                    ));
                }
            };
            self.shared.is_running.store(false, Ordering::Release);
            guard.throttle.force_emit_at(&snapshot, Instant::now());
            self.shared.enqueue_telemetry(
                vec![LogEvent::new(
                    snapshot.virtual_ms,
                    LogLevel::Info,
                    LOG_TARGET_SUPERVISOR,
                    "Macro paused.",
                )],
                Some(snapshot.clone()),
            );
            snapshot
        };

        self.shared.drain_telemetry();
        Ok(snapshot)
    }

    /// Transitions `Paused -> Running` and wakes the background worker.
    pub fn resume_macro(&self) -> Result<EngineSnapshot, IpcError> {
        let snapshot = {
            let mut guard = lock_unpoisoned(&self.shared.state);
            let snapshot = guard.engine.apply_command(MacroCommand::Resume)?;
            self.shared.is_running.store(true, Ordering::Release);
            guard.throttle.force_emit_at(&snapshot, Instant::now());
            self.shared.enqueue_telemetry(
                vec![LogEvent::new(
                    snapshot.virtual_ms,
                    LogLevel::Info,
                    LOG_TARGET_SUPERVISOR,
                    "Macro resumed.",
                )],
                Some(snapshot.clone()),
            );
            self.shared.wakeup.notify_all();
            snapshot
        };

        self.shared.drain_telemetry();
        Ok(snapshot)
    }

    /// Emergency or normal stop: interrupts `RunSignal`, releases all held inputs, returns `Idle`.
    pub fn stop_macro(&self) -> Result<EngineSnapshot, IpcError> {
        self.shared.is_running.store(false, Ordering::Release);
        self.shared.signal.request_stop();
        self.shared.wakeup.notify_all();

        let snapshot = {
            let mut guard = lock_unpoisoned(&self.shared.state);
            let snapshot = guard.engine.apply_command(MacroCommand::Stop)?;
            self.shared.is_running.store(false, Ordering::Release);
            guard.throttle.force_emit_at(&snapshot, Instant::now());
            self.shared.enqueue_telemetry(
                vec![LogEvent::new(
                    snapshot.virtual_ms,
                    LogLevel::Info,
                    LOG_TARGET_SUPERVISOR,
                    "Macro stopped.",
                )],
                Some(snapshot.clone()),
            );
            snapshot
        };

        self.shared.drain_telemetry();
        Ok(snapshot)
    }

    /// Lists all persisted profile names from [`ConfigStore`].
    pub fn list_profiles(&self) -> Result<Vec<String>, IpcError> {
        let guard = lock_unpoisoned(&self.shared.state);
        Ok(guard.config_store.list_profiles()?)
    }

    /// Loads a validated profile from [`ConfigStore`], applies it to the engine, and emits a snapshot.
    pub fn load_profile(&self, name: &str) -> Result<AppConfig, IpcError> {
        let config = {
            let mut guard = lock_unpoisoned(&self.shared.state);
            let config = guard.config_store.load_profile(name)?;
            let snapshot = guard
                .engine
                .apply_command(MacroCommand::UpdateConfig(config.clone()))?;
            guard.throttle.force_emit_at(&snapshot, Instant::now());
            self.shared.enqueue_telemetry(
                vec![LogEvent::new(
                    snapshot.virtual_ms,
                    LogLevel::Info,
                    LOG_TARGET_SUPERVISOR,
                    format!("Loaded profile '{}'.", config.profile_name),
                )],
                Some(snapshot),
            );
            config
        };

        self.shared.drain_telemetry();
        Ok(config)
    }

    /// Atomically persists a validated profile via [`ConfigStore`] without returning host paths.
    pub fn save_profile(&self, name: &str, config: &AppConfig) -> Result<(), IpcError> {
        let guard = lock_unpoisoned(&self.shared.state);
        let _saved_path = guard.config_store.save_profile(name, config)?;
        Ok(())
    }

    #[cfg(test)]
    pub(crate) fn signal_state(&self) -> SignalState {
        self.shared.signal.state()
    }

    #[cfg(test)]
    pub(crate) fn dry_run_recorder(&self) -> Option<RecorderHandle> {
        let guard = lock_unpoisoned(&self.shared.state);
        guard.engine.dry_run_recorder()
    }

    #[cfg(test)]
    pub(crate) fn dry_run_clock(&self) -> Option<Arc<VirtualClock>> {
        let guard = lock_unpoisoned(&self.shared.state);
        guard.engine.dry_run_clock()
    }
}

impl Drop for MacroSupervisor {
    fn drop(&mut self) {
        self.shared.shutdown.store(true, Ordering::Release);
        self.shared.is_running.store(false, Ordering::Release);
        self.shared.signal.request_stop();
        self.shared.wakeup.notify_all();

        if let Some(handle) = self.worker.take() {
            let _ = handle.join();
        }

        let mut guard = lock_unpoisoned(&self.shared.state);
        let _ = guard.engine.apply_command(MacroCommand::Stop);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Condvar, Mutex};

    use prism_plugins_api::GatherStrategy;
    use prism_protocol::{LifecycleState, LogLevel};
    use tempfile::TempDir;

    use super::*;

    #[derive(Default)]
    struct RecordedTelemetry {
        snapshots: Vec<(Instant, EngineSnapshot)>,
        logs: Vec<LogEvent>,
    }

    #[derive(Default)]
    struct RecordingTelemetrySink {
        inner: Mutex<RecordedTelemetry>,
        updated: Condvar,
    }

    impl RecordingTelemetrySink {
        fn new() -> Arc<Self> {
            Arc::new(Self::default())
        }

        fn snapshots(&self) -> Vec<(Instant, EngineSnapshot)> {
            self.inner
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .snapshots
                .clone()
        }

        fn logs(&self) -> Vec<LogEvent> {
            self.inner
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .logs
                .clone()
        }

        fn wait_until<F>(&self, timeout: Duration, mut predicate: F) -> bool
        where
            F: FnMut(&RecordedTelemetry) -> bool,
        {
            let deadline = Instant::now() + timeout;
            let mut guard = self.inner.lock().unwrap_or_else(|p| p.into_inner());
            while !predicate(&guard) {
                let Some(remaining) = deadline.checked_duration_since(Instant::now()) else {
                    return false;
                };
                if remaining.is_zero() {
                    return false;
                }
                let (next_guard, wait_res) = self
                    .updated
                    .wait_timeout(guard, remaining)
                    .unwrap_or_else(|p| p.into_inner());
                guard = next_guard;
                if wait_res.timed_out() {
                    return predicate(&guard);
                }
            }
            true
        }
    }

    impl TelemetrySink for RecordingTelemetrySink {
        fn emit_snapshot(&self, snapshot: &EngineSnapshot) {
            let mut guard = self.inner.lock().unwrap_or_else(|p| p.into_inner());
            guard.snapshots.push((Instant::now(), snapshot.clone()));
            self.updated.notify_all();
        }

        fn emit_log(&self, event: &LogEvent) {
            let mut guard = self.inner.lock().unwrap_or_else(|p| p.into_inner());
            guard.logs.push(event.clone());
            self.updated.notify_all();
        }
    }

    fn snapshot_with_lifecycle(lifecycle: LifecycleState, tick_count: u64) -> EngineSnapshot {
        let mut snap = EngineSnapshot::idle(RunMode::DryRun, "default");
        snap.lifecycle = lifecycle;
        snap.tick_count = tick_count;
        snap
    }

    #[test]
    fn snapshot_throttle_enforces_10hz_and_emits_lifecycle_transitions_immediately() {
        let mut throttle = SnapshotThrottle::new(SNAPSHOT_MIN_INTERVAL_MS);
        let t0 = Instant::now();

        let running_0 = snapshot_with_lifecycle(LifecycleState::Running, 0);
        let running_1 = snapshot_with_lifecycle(LifecycleState::Running, 1);
        let running_2 = snapshot_with_lifecycle(LifecycleState::Running, 2);
        let running_3 = snapshot_with_lifecycle(LifecycleState::Running, 3);
        let running_4 = snapshot_with_lifecycle(LifecycleState::Running, 4);

        assert!(throttle.should_emit_at(&running_0, t0));
        assert!(!throttle.should_emit_at(&running_1, t0 + Duration::from_millis(30)));
        assert!(!throttle.should_emit_at(&running_2, t0 + Duration::from_millis(99)));
        assert!(throttle.should_emit_at(&running_3, t0 + Duration::from_millis(100)));
        assert!(!throttle.should_emit_at(&running_4, t0 + Duration::from_millis(150)));

        // Lifecycle transitions emit immediately even when < 100ms elapsed since last emit.
        let paused = snapshot_with_lifecycle(LifecycleState::Paused, 4);
        assert!(throttle.should_emit_at(&paused, t0 + Duration::from_millis(120)));

        let idle = snapshot_with_lifecycle(LifecycleState::Idle, 4);
        assert!(throttle.should_emit_at(&idle, t0 + Duration::from_millis(125)));

        // Watermark reset cleanly at t = 125ms.
        assert!(!throttle.should_emit_at(&idle, t0 + Duration::from_millis(200)));
        assert!(throttle.should_emit_at(&idle, t0 + Duration::from_millis(225)));
    }

    #[test]
    fn supervisor_dry_run_streams_snapshots_and_logs_with_zero_stuck_keys() {
        let temp = TempDir::new().unwrap();
        let store = ConfigStore::with_dir(temp.path().to_path_buf());
        let sink = RecordingTelemetrySink::new();
        let supervisor = MacroSupervisor::new(RunMode::DryRun, store, sink.clone()).unwrap();

        // Pausing while Idle must fail with InvalidState without mutating RunSignal.
        let err = supervisor.pause_macro().unwrap_err();
        assert_eq!(err.code, IpcErrorCode::InvalidState);
        assert_eq!(supervisor.signal_state(), SignalState::Stopped);

        // Start emits an immediate Running snapshot + Info log.
        let started = supervisor.start_macro().unwrap();
        assert_eq!(started.lifecycle, LifecycleState::Running);
        assert!(started.dry_run);
        assert_eq!(started.active_strategy_id, StubGatherStrategy::new().id());

        let reached_ticks = sink.wait_until(Duration::from_secs(3), |rec| {
            rec.snapshots
                .iter()
                .any(|(_, s)| s.tick_count >= 2 && s.virtual_ms > 0)
        });
        assert!(
            reached_ticks,
            "expected dry-run worker to reach tick_count >= 2 and virtual_ms > 0"
        );

        // Verify steady-state Running snapshots respect <= 10 Hz throttling (>= 90ms jitter margin).
        let running_snaps: Vec<(Instant, EngineSnapshot)> = sink
            .snapshots()
            .into_iter()
            .filter(|(_, s)| s.lifecycle == LifecycleState::Running && s.tick_count > 0)
            .collect();
        for pair in running_snaps.windows(2) {
            let delta = pair[1].0.saturating_duration_since(pair[0].0);
            assert!(
                delta >= Duration::from_millis(90),
                "expected periodic snapshot interval >= 90ms, observed {delta:?}"
            );
        }

        // Pause deterministically succeeds and releases all held keys.
        let paused = supervisor.pause_macro().unwrap();
        assert_eq!(paused.lifecycle, LifecycleState::Paused);
        assert_eq!(paused.held_key_count, 0);

        // Second pause while already Paused returns InvalidState.
        let err_second_pause = supervisor.pause_macro().unwrap_err();
        assert_eq!(err_second_pause.code, IpcErrorCode::InvalidState);

        // Resume -> Pause -> Stop transitions remain deterministic with zero stuck keys.
        let resumed = supervisor.resume_macro().unwrap();
        assert_eq!(resumed.lifecycle, LifecycleState::Running);

        let paused_again = supervisor.pause_macro().unwrap();
        assert_eq!(paused_again.lifecycle, LifecycleState::Paused);
        assert_eq!(paused_again.held_key_count, 0);

        let stopped = supervisor.stop_macro().unwrap();
        assert_eq!(stopped.lifecycle, LifecycleState::Idle);
        assert_eq!(stopped.held_key_count, 0);

        let logs = sink.logs();
        assert!(
            logs.iter().any(|log| log.level == LogLevel::Info),
            "expected Info lifecycle log events"
        );
    }

    #[test]
    fn supervisor_live_stub_mode_is_safe_offline_with_zero_real_input() {
        let temp = TempDir::new().unwrap();
        let store = ConfigStore::with_dir(temp.path().to_path_buf());
        let sink = RecordingTelemetrySink::new();
        let supervisor = MacroSupervisor::new(RunMode::Live, store, sink.clone()).unwrap();

        let initial = supervisor.get_snapshot().unwrap();
        assert!(!initial.dry_run);
        assert_eq!(initial.run_mode, RunMode::Live);
        assert_eq!(initial.lifecycle, LifecycleState::Idle);

        let started = supervisor.start_macro().unwrap();
        assert!(!started.dry_run);
        assert_eq!(started.lifecycle, LifecycleState::Running);

        // Win32AdapterStub::find_game_window() returns Ok(None), auto-pausing cleanly with a Warn log.
        let auto_paused = sink.wait_until(Duration::from_secs(2), |rec| {
            rec.snapshots
                .iter()
                .any(|(_, s)| s.lifecycle == LifecycleState::Paused)
                && rec.logs.iter().any(|l| l.level == LogLevel::Warn)
        });
        assert!(
            auto_paused,
            "expected live stub mode to auto-pause safely with Warn log when game window is absent"
        );

        let snap = supervisor.get_snapshot().unwrap();
        assert_eq!(snap.lifecycle, LifecycleState::Paused);
        assert_eq!(snap.held_key_count, 0);

        let stopped = supervisor.stop_macro().unwrap();
        assert_eq!(stopped.lifecycle, LifecycleState::Idle);
        assert_eq!(stopped.held_key_count, 0);
    }

    #[test]
    fn supervisor_profile_crud_validates_names_and_updates_active_profile() {
        let temp = TempDir::new().unwrap();
        let store = ConfigStore::with_dir(temp.path().to_path_buf());
        let sink = RecordingTelemetrySink::new();
        let supervisor = MacroSupervisor::new(RunMode::DryRun, store, sink.clone()).unwrap();

        assert_eq!(supervisor.list_profiles().unwrap(), Vec::<String>::new());

        let cfg = AppConfig {
            base_movespeed: 34.5,
            hive_slot: Some(4),
            ..Default::default()
        };
        supervisor.save_profile("blue_hive", &cfg).unwrap();

        assert_eq!(
            supervisor.list_profiles().unwrap(),
            vec!["blue_hive".to_owned()]
        );

        let before_count = sink.snapshots().len();
        let loaded = supervisor.load_profile("blue_hive").unwrap();
        assert_eq!(loaded.profile_name, "blue_hive");
        assert_eq!(loaded.base_movespeed, 34.5);
        assert_eq!(loaded.hive_slot, Some(4));

        let snap = supervisor.get_snapshot().unwrap();
        assert_eq!(snap.active_profile, "blue_hive");
        assert!(
            sink.snapshots().len() > before_count,
            "loading a profile must emit an immediate snapshot update"
        );

        for bad_name in ["../evil", "CON", ""] {
            let err = supervisor.save_profile(bad_name, &cfg).unwrap_err();
            assert_eq!(err.code, IpcErrorCode::InvalidProfileName);
            let load_err = supervisor.load_profile(bad_name).unwrap_err();
            assert_eq!(load_err.code, IpcErrorCode::InvalidProfileName);
        }
    }

    #[test]
    fn supervisor_drop_stops_worker_and_releases_all_keys_cleanly() {
        let temp = TempDir::new().unwrap();
        let store = ConfigStore::with_dir(temp.path().to_path_buf());
        let sink = RecordingTelemetrySink::new();
        let supervisor = MacroSupervisor::new(RunMode::DryRun, store, sink.clone()).unwrap();
        let recorder = supervisor.dry_run_recorder().unwrap();

        supervisor.start_macro().unwrap();
        let ticked = sink.wait_until(Duration::from_secs(2), |rec| {
            rec.snapshots.iter().any(|(_, s)| s.tick_count >= 1)
        });
        assert!(ticked, "expected dry-run worker to tick before Drop");

        let drop_start = Instant::now();
        drop(supervisor);
        let drop_elapsed = drop_start.elapsed();
        assert!(
            drop_elapsed < Duration::from_secs(1),
            "Drop should join worker promptly, took {drop_elapsed:?}"
        );
        assert_eq!(
            recorder.held_count(),
            0,
            "Drop must guarantee zero held keys"
        );
    }

    #[test]
    fn supervisor_recovers_from_mid_hold_tick_panic_releases_keys_and_keeps_worker_alive() {
        let temp = TempDir::new().unwrap();
        let store = ConfigStore::with_dir(temp.path().to_path_buf());
        let sink = RecordingTelemetrySink::new();
        let supervisor = MacroSupervisor::new(RunMode::DryRun, store, sink.clone()).unwrap();
        let recorder = supervisor.dry_run_recorder().unwrap();
        let clock = supervisor.dry_run_clock().unwrap();

        // Schedule a simulated panic halfway through the first 200ms HoldKey(W) step.
        clock.schedule_fault(100, FaultKind::SimulatedPanic);

        supervisor.start_macro().unwrap();

        let recovered = sink.wait_until(Duration::from_secs(2), |rec| {
            rec.logs.iter().any(|l| {
                l.level == LogLevel::Error && l.message.contains("all held inputs were released")
            }) && rec
                .snapshots
                .last()
                .is_some_and(|(_, s)| s.lifecycle == LifecycleState::Idle)
        });
        assert!(
            recovered,
            "expected worker_loop to catch panic, emit Error log, and transition to Idle"
        );

        assert!(
            recorder.peak_held_count() >= 1,
            "expected at least one key to be actively held when the panic fired"
        );
        assert_eq!(
            recorder.held_count(),
            0,
            "panic recovery must release all held inputs"
        );

        let idle_snap = supervisor.get_snapshot().unwrap();
        assert_eq!(idle_snap.lifecycle, LifecycleState::Idle);
        assert_eq!(idle_snap.held_key_count, 0);

        // Worker thread must still be alive and able to start and tick again cleanly.
        let restarted = supervisor.start_macro().unwrap();
        assert_eq!(restarted.lifecycle, LifecycleState::Running);

        let resumed_ticking = sink.wait_until(Duration::from_secs(2), |rec| {
            rec.snapshots
                .iter()
                .any(|(_, s)| s.lifecycle == LifecycleState::Running && s.tick_count >= 2)
        });
        assert!(
            resumed_ticking,
            "worker thread must remain alive and continue ticking after panic recovery"
        );

        let stopped = supervisor.stop_macro().unwrap();
        assert_eq!(stopped.lifecycle, LifecycleState::Idle);
        assert_eq!(recorder.held_count(), 0);
    }

    #[test]
    fn supervisor_paces_focus_lost_ticks_without_spin_or_log_flood_when_auto_pause_disabled() {
        let temp = TempDir::new().unwrap();
        let store = ConfigStore::with_dir(temp.path().to_path_buf());
        let cfg = AppConfig {
            auto_pause_on_focus_loss: false,
            ..AppConfig::default()
        };
        store.save_profile(DEFAULT_PROFILE_NAME, &cfg).unwrap();

        let sink = RecordingTelemetrySink::new();
        // RunMode::Live uses Win32AdapterStub whose find_game_window() returns Ok(None).
        let supervisor = MacroSupervisor::new(RunMode::Live, store, sink.clone()).unwrap();

        let started = supervisor.start_macro().unwrap();
        assert_eq!(started.lifecycle, LifecycleState::Running);

        // Wait for the initial focus-lost warning log to arrive.
        let saw_warn = sink.wait_until(Duration::from_secs(2), |rec| {
            rec.logs.iter().any(|l| l.level == LogLevel::Warn)
        });
        assert!(saw_warn, "expected initial focus-lost Warn log");

        // Wait ~260ms without busy-spinning and ensure neither Warn logs nor snapshots flood.
        let _ = sink.wait_until(Duration::from_millis(260), |_| false);

        let warn_count = sink
            .logs()
            .iter()
            .filter(|l| l.level == LogLevel::Warn)
            .count();
        assert_eq!(
            warn_count, 1,
            "expected exactly 1 deduplicated focus-lost Warn log, observed {warn_count}"
        );

        let running_snaps = sink
            .snapshots()
            .iter()
            .filter(|(_, s)| s.lifecycle == LifecycleState::Running)
            .count();
        assert!(
            running_snaps <= 6,
            "expected paced Running snapshots (<= 6 in ~260ms), observed {running_snaps}"
        );

        let stopped = supervisor.stop_macro().unwrap();
        assert_eq!(stopped.lifecycle, LifecycleState::Idle);
    }

    #[test]
    fn supervisor_serializes_telemetry_so_stop_idle_snapshot_is_never_overtaken_by_worker() {
        let temp = TempDir::new().unwrap();
        let store = ConfigStore::with_dir(temp.path().to_path_buf());
        let sink = RecordingTelemetrySink::new();
        let supervisor = MacroSupervisor::new(RunMode::DryRun, store, sink.clone()).unwrap();

        for _ in 0..10 {
            supervisor.start_macro().unwrap();
            let _ = sink.wait_until(Duration::from_millis(25), |rec| {
                rec.snapshots
                    .last()
                    .is_some_and(|(_, s)| s.lifecycle == LifecycleState::Running)
            });
            let stopped = supervisor.stop_macro().unwrap();
            assert_eq!(stopped.lifecycle, LifecycleState::Idle);

            // Because stop_macro drains the serialized telemetry queue before returning,
            // the very last emitted snapshot must already be Idle (never overtaken by a stale Running tick).
            let snapshots = sink.snapshots();
            let last_lifecycle = snapshots.last().map(|(_, s)| s.lifecycle);
            assert_eq!(
                last_lifecycle,
                Some(LifecycleState::Idle),
                "final emitted snapshot after stop_macro() must always be Idle"
            );
        }
    }
}
