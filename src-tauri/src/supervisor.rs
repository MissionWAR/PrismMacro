//! Background macro supervision, `<= 10 Hz` snapshot throttling, `--dry-run` / `Win32AdapterStub`
//! engine orchestration, and `ConfigStore` profile CRUD (`D-09`, `D-13`, `D-14`, `D-15`).

use std::sync::Arc;
use std::time::{Duration, Instant};

use prism_core::ConfigStore;
use prism_ports::SignalState;
use prism_protocol::{
    AppConfig, EngineSnapshot, IpcError, IpcErrorCode, LogEvent, RunMode, SNAPSHOT_MIN_INTERVAL_MS,
};
#[cfg(test)]
use prism_sim_harness::RecorderHandle;

/// Default wall-clock pacing interval for the dry-run worker loop (`100ms` = `10 Hz`).
pub const DRY_RUN_TICK_PACE_MS: u64 = SNAPSHOT_MIN_INTERVAL_MS;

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
    _min_interval: Duration,
}

impl SnapshotThrottle {
    /// Creates a new [`SnapshotThrottle`] enforcing at least `min_interval_ms` between
    /// same-lifecycle snapshot broadcasts.
    pub fn new(min_interval_ms: u64) -> Self {
        Self {
            _min_interval: Duration::from_millis(min_interval_ms),
        }
    }

    /// Returns `true` when `snapshot` should be emitted at `now`.
    pub fn should_emit_at(&mut self, _snapshot: &EngineSnapshot, _now: Instant) -> bool {
        false
    }

    /// Marks `snapshot` as emitted at `now` for explicit command or profile updates.
    pub fn force_emit_at(&mut self, _snapshot: &EngineSnapshot, _now: Instant) {}
}

/// Thread-safe backend supervisor managing engine execution, throttled telemetry, and profiles.
pub struct MacroSupervisor {
    _run_mode: RunMode,
    _config_store: ConfigStore,
    _sink: Arc<dyn TelemetrySink>,
}

impl MacroSupervisor {
    /// Constructs a new [`MacroSupervisor`] backed by `prism-sim-harness` (`RunMode::DryRun`)
    /// or `Win32AdapterStub` (`RunMode::Live`).
    pub fn new(
        run_mode: RunMode,
        config_store: ConfigStore,
        sink: Arc<dyn TelemetrySink>,
    ) -> Result<Self, IpcError> {
        Ok(Self {
            _run_mode: run_mode,
            _config_store: config_store,
            _sink: sink,
        })
    }

    /// Returns the latest immutable [`EngineSnapshot`].
    pub fn get_snapshot(&self) -> Result<EngineSnapshot, IpcError> {
        Err(IpcError::new(
            IpcErrorCode::InternalError,
            "supervisor not yet implemented",
        ))
    }

    /// Transitions `Idle -> Running` and wakes the background worker.
    pub fn start_macro(&self) -> Result<EngineSnapshot, IpcError> {
        Err(IpcError::new(
            IpcErrorCode::InternalError,
            "supervisor not yet implemented",
        ))
    }

    /// Transitions `Running -> Paused`, interrupts `RunSignal`, and releases all held inputs.
    pub fn pause_macro(&self) -> Result<EngineSnapshot, IpcError> {
        Err(IpcError::new(
            IpcErrorCode::InternalError,
            "supervisor not yet implemented",
        ))
    }

    /// Transitions `Paused -> Running` and wakes the background worker.
    pub fn resume_macro(&self) -> Result<EngineSnapshot, IpcError> {
        Err(IpcError::new(
            IpcErrorCode::InternalError,
            "supervisor not yet implemented",
        ))
    }

    /// Emergency or normal stop: interrupts `RunSignal`, releases all held inputs, returns `Idle`.
    pub fn stop_macro(&self) -> Result<EngineSnapshot, IpcError> {
        Err(IpcError::new(
            IpcErrorCode::InternalError,
            "supervisor not yet implemented",
        ))
    }

    /// Lists all persisted profile names from [`ConfigStore`].
    pub fn list_profiles(&self) -> Result<Vec<String>, IpcError> {
        Err(IpcError::new(
            IpcErrorCode::InternalError,
            "supervisor not yet implemented",
        ))
    }

    /// Loads a validated profile from [`ConfigStore`], applies it to the engine, and emits a snapshot.
    pub fn load_profile(&self, _name: &str) -> Result<AppConfig, IpcError> {
        Err(IpcError::new(
            IpcErrorCode::InternalError,
            "supervisor not yet implemented",
        ))
    }

    /// Atomically persists a validated profile via [`ConfigStore`] without returning host paths.
    pub fn save_profile(&self, _name: &str, _config: &AppConfig) -> Result<(), IpcError> {
        Err(IpcError::new(
            IpcErrorCode::InternalError,
            "supervisor not yet implemented",
        ))
    }

    #[cfg(test)]
    pub(crate) fn signal_state(&self) -> SignalState {
        SignalState::Running
    }

    #[cfg(test)]
    pub(crate) fn dry_run_recorder(&self) -> Option<RecorderHandle> {
        None
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Condvar, Mutex};

    use prism_protocol::{DEFAULT_GATHER_STRATEGY_ID, LifecycleState, LogLevel};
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
        assert_eq!(started.active_strategy_id, DEFAULT_GATHER_STRATEGY_ID);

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

        let mut cfg = AppConfig::default();
        cfg.base_movespeed = 34.5;
        cfg.hive_slot = Some(4);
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
}
