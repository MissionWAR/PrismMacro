//! Pure OS-agnostic deterministic offline simulator, fault-injecting `VirtualClock`,
//! shared-handle `RecordingInputDriver`, dry-run runner bundle, and seeded 12-hour chaos soak
//! engine for Prism Macro (`FOUND-02`, `D-09`, `D-10`, `D-11`, `D-12`).

use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use prism_core::{ConfigError, EngineError, EngineRunner, SafeInputController};
use prism_plugins_api::StubGatherStrategy;
use prism_ports::{
    CaptureError, Clock, FrameBuffer, InputDriver, InputError, LogicalKey, MouseButton, RunSignal,
    ScreenCapture, WaitOutcome, WindowError, WindowId, WindowInfo, WindowManager,
};
use prism_protocol::{AppConfig, LifecycleState, RunMode};
use prism_vision::StubVisionPipeline;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;

/// Full 12-hour virtual-clock soak target in milliseconds (`12 * 60 * 60 * 1000`).
pub const SOAK_12H_DURATION_MS: u64 = 43_200_000;

/// Default deterministic seed (`"PRISM_12"` in ASCII) for reproducible chaos soak runs.
pub const DEFAULT_SOAK_SEED: u64 = 0x5052_4953_4D5F_3132;

/// Maximum permitted simulation duration in milliseconds (`24h`) enforced across library & CLI.
pub const MAX_SIM_DURATION_MS: u64 = 86_400_000;

/// Maximum permitted simulation tick count enforced across library & CLI.
pub const MAX_SIM_TICKS: u64 = 1_000_000;

/// Default synthetic frame width in pixels.
pub const DEFAULT_SYNTHETIC_WIDTH: u32 = 4;

/// Default synthetic frame height in pixels.
pub const DEFAULT_SYNTHETIC_HEIGHT: u32 = 4;

/// Concrete `EngineRunner` specialization wired for offline dry-run simulation.
pub type DryRunEngine = EngineRunner<
    RecordingInputDriver,
    VirtualClock,
    SyntheticCapture,
    MockWindowManager,
    StubVisionPipeline,
    StubGatherStrategy,
>;

/// Errors returned by offline simulation scenarios and chaos soak runs.
#[derive(Debug, Error)]
pub enum SimError {
    #[error("engine error: {0}")]
    Engine(#[from] EngineError),

    #[error("configuration error: {0}")]
    Config(#[from] ConfigError),

    #[error("requested simulation duration {requested_ms}ms is outside 1..={max_ms}ms")]
    InvalidDuration { requested_ms: u64, max_ms: u64 },

    #[error("requested max ticks {requested} is outside 1..={max_ticks}")]
    InvalidMaxTicks { requested: u64, max_ticks: u64 },

    #[error("soak invariant violation (seed={seed}, virtual_ms={virtual_ms}): {detail}")]
    SoakInvariantViolation {
        seed: u64,
        virtual_ms: u64,
        detail: String,
    },

    #[error("simulation I/O error: {0}")]
    Io(String),
}

/// Deterministic fault injected by [`VirtualClock`] during an interruptible wait.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FaultKind {
    Stop,
    Pause,
    FocusLost,
    SimulatedPanic,
}

/// Scheduled fault fired when virtual time reaches `trigger_at_ms`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduledFault {
    pub trigger_at_ms: u64,
    pub kind: FaultKind,
}

/// Deterministic virtual clock with sorted mid-hold fault injection.
#[derive(Debug)]
pub struct VirtualClock {
    now_ms: AtomicU64,
    faults: Mutex<VecDeque<ScheduledFault>>,
}

impl VirtualClock {
    pub fn new(start_ms: u64) -> Self {
        Self {
            now_ms: AtomicU64::new(start_ms),
            faults: Mutex::new(VecDeque::new()),
        }
    }

    pub fn advance_ms(&self, _delta_ms: u64) -> u64 {
        self.now_ms.load(Ordering::Acquire)
    }

    pub fn schedule_fault(&self, _trigger_at_ms: u64, _kind: FaultKind) {}

    pub fn schedule_faults<I>(&self, _faults: I)
    where
        I: IntoIterator<Item = ScheduledFault>,
    {
    }

    pub fn clear_faults(&self) {
        let mut queue = self.faults.lock().unwrap_or_else(|p| p.into_inner());
        queue.clear();
    }

    pub fn pending_fault_count(&self) -> usize {
        self.faults.lock().unwrap_or_else(|p| p.into_inner()).len()
    }
}

impl Clock for VirtualClock {
    fn now_ms(&self) -> u64 {
        self.now_ms.load(Ordering::Acquire)
    }

    fn sleep_interruptible(&self, _duration: Duration, _signal: &RunSignal) -> WaitOutcome {
        WaitOutcome::Completed
    }
}

/// Canonical stable identifier for a [`LogicalKey`] used in JSON traces and SHA-256 hashing.
pub const fn logical_key_name(key: LogicalKey) -> &'static str {
    match key {
        LogicalKey::W => "W",
        LogicalKey::A => "A",
        LogicalKey::S => "S",
        LogicalKey::D => "D",
        LogicalKey::Space => "Space",
        LogicalKey::E => "E",
        LogicalKey::Q => "Q",
        LogicalKey::R => "R",
        LogicalKey::Comma => "Comma",
        LogicalKey::Period => "Period",
        LogicalKey::Slash => "Slash",
        LogicalKey::Escape => "Escape",
        LogicalKey::Enter => "Enter",
        LogicalKey::Digit1 => "Digit1",
        LogicalKey::Digit2 => "Digit2",
        LogicalKey::Digit3 => "Digit3",
        LogicalKey::Digit4 => "Digit4",
        LogicalKey::Digit5 => "Digit5",
        LogicalKey::Digit6 => "Digit6",
        LogicalKey::Digit7 => "Digit7",
        LogicalKey::F1 => "F1",
        LogicalKey::F2 => "F2",
        LogicalKey::F3 => "F3",
    }
}

/// Canonical stable identifier for a [`MouseButton`] used in JSON traces and SHA-256 hashing.
pub const fn mouse_button_name(button: MouseButton) -> &'static str {
    match button {
        MouseButton::Left => "Left",
        MouseButton::Right => "Right",
        MouseButton::Middle => "Middle",
    }
}

/// Canonical serializable input event payload recorded by [`RecordingInputDriver`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum RecordedAction {
    KeyDown { key: String },
    KeyUp { key: String },
    MouseDown { button: String },
    MouseUp { button: String },
    MouseMoveNormalized { x_milli: i32, y_milli: i32 },
    MouseMoveRelative { dx: i32, dy: i32 },
    MouseScroll { delta_notches: i32 },
}

/// Single timestamped `(virtualMs, action)` input trace record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordedInputEvent {
    pub virtual_ms: u64,
    pub action: RecordedAction,
}

/// Computes the deterministic lowercase 64-char SHA-256 hex digest over a canonical event slice.
pub fn compute_trace_sha256(_events: &[RecordedInputEvent]) -> String {
    String::new()
}

struct RecorderState {
    retain_events: bool,
    events: Vec<RecordedInputEvent>,
    held_keys: Vec<LogicalKey>,
    held_buttons: Vec<MouseButton>,
    peak_held_count: usize,
    total_events: u64,
    hasher: Sha256,
}

/// Cloneable, panic-safe handle for inspecting [`RecordingInputDriver`] state after unwinds.
#[derive(Clone)]
pub struct RecorderHandle {
    state: Arc<Mutex<RecorderState>>,
}

impl RecorderHandle {
    pub fn events(&self) -> Vec<RecordedInputEvent> {
        let guard = self.state.lock().unwrap_or_else(|p| p.into_inner());
        guard.events.clone()
    }

    pub fn held_keys(&self) -> Vec<LogicalKey> {
        let guard = self.state.lock().unwrap_or_else(|p| p.into_inner());
        guard.held_keys.clone()
    }

    pub fn held_buttons(&self) -> Vec<MouseButton> {
        let guard = self.state.lock().unwrap_or_else(|p| p.into_inner());
        guard.held_buttons.clone()
    }

    pub fn held_count(&self) -> usize {
        let guard = self.state.lock().unwrap_or_else(|p| p.into_inner());
        guard.held_keys.len() + guard.held_buttons.len()
    }

    pub fn peak_held_count(&self) -> usize {
        let guard = self.state.lock().unwrap_or_else(|p| p.into_inner());
        guard.peak_held_count
    }

    pub fn total_events(&self) -> u64 {
        let guard = self.state.lock().unwrap_or_else(|p| p.into_inner());
        guard.total_events
    }

    pub fn trace_sha256(&self) -> String {
        let _guard = self.state.lock().unwrap_or_else(|p| p.into_inner());
        let _ = (&_guard.retain_events, &_guard.hasher);
        String::new()
    }
}

/// Offline [`InputDriver`] recording canonical `(virtualMs, action)` traces and live held sets.
pub struct RecordingInputDriver {
    clock: Arc<VirtualClock>,
    state: Arc<Mutex<RecorderState>>,
}

impl RecordingInputDriver {
    pub fn new(clock: Arc<VirtualClock>) -> Self {
        Self::with_retention(clock, true)
    }

    pub fn new_streaming(clock: Arc<VirtualClock>) -> Self {
        Self::with_retention(clock, false)
    }

    pub fn with_retention(clock: Arc<VirtualClock>, retain_events: bool) -> Self {
        Self {
            clock,
            state: Arc::new(Mutex::new(RecorderState {
                retain_events,
                events: Vec::new(),
                held_keys: Vec::new(),
                held_buttons: Vec::new(),
                peak_held_count: 0,
                total_events: 0,
                hasher: Sha256::new(),
            })),
        }
    }

    pub fn from_handle(clock: Arc<VirtualClock>, handle: RecorderHandle) -> Self {
        Self {
            clock,
            state: handle.state,
        }
    }

    pub fn handle(&self) -> RecorderHandle {
        RecorderHandle {
            state: Arc::clone(&self.state),
        }
    }
}

impl InputDriver for RecordingInputDriver {
    fn key_down(&mut self, _key: LogicalKey) -> Result<(), InputError> {
        let _ = self.clock.now_ms();
        Ok(())
    }

    fn key_up(&mut self, _key: LogicalKey) -> Result<(), InputError> {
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

/// Deterministic offline [`ScreenCapture`] synthesizing BGRA8 frames stamped with virtual time.
pub struct SyntheticCapture {
    clock: Arc<VirtualClock>,
    width: u32,
    height: u32,
    dpi_scale: f32,
}

impl SyntheticCapture {
    pub fn new(clock: Arc<VirtualClock>) -> Self {
        Self::with_dimensions(clock, DEFAULT_SYNTHETIC_WIDTH, DEFAULT_SYNTHETIC_HEIGHT, 1.0)
    }

    pub fn with_dimensions(
        clock: Arc<VirtualClock>,
        width: u32,
        height: u32,
        dpi_scale: f32,
    ) -> Self {
        Self {
            clock,
            width,
            height,
            dpi_scale,
        }
    }
}

impl ScreenCapture for SyntheticCapture {
    fn capture_client_frame(&self, _window: WindowId) -> Result<FrameBuffer, CaptureError> {
        let byte_len = (self.width as usize)
            .checked_mul(self.height as usize)
            .and_then(|pixels| pixels.checked_mul(4))
            .ok_or_else(|| {
                CaptureError::CaptureFailed("synthetic frame dimensions overflow".to_owned())
            })?;
        Ok(FrameBuffer {
            width: self.width,
            height: self.height,
            dpi_scale: self.dpi_scale,
            captured_at_ms: self.clock.now_ms(),
            bgra_pixels: vec![0u8; byte_len],
        })
    }
}

struct MockWindowState {
    window_present: bool,
    foreground: bool,
    window_info: WindowInfo,
}

/// Cloneable handle for toggling simulated Roblox window presence and focus state.
#[derive(Clone)]
pub struct MockWindowHandle {
    state: Arc<Mutex<MockWindowState>>,
}

impl MockWindowHandle {
    pub fn set_window_present(&self, present: bool) {
        let mut guard = self.state.lock().unwrap_or_else(|p| p.into_inner());
        guard.window_present = present;
    }

    pub fn set_foreground(&self, foreground: bool) {
        let mut guard = self.state.lock().unwrap_or_else(|p| p.into_inner());
        guard.foreground = foreground;
    }

    pub fn is_window_present(&self) -> bool {
        self.state
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .window_present
    }

    pub fn is_foreground_flag(&self) -> bool {
        self.state
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .foreground
    }
}

/// Deterministic offline [`WindowManager`] for dry-run and focus-loss testing.
pub struct MockWindowManager {
    state: Arc<Mutex<MockWindowState>>,
}

impl Default for MockWindowManager {
    fn default() -> Self {
        Self::new()
    }
}

impl MockWindowManager {
    pub fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(MockWindowState {
                window_present: true,
                foreground: true,
                window_info: WindowInfo {
                    id: WindowId(1),
                    title: "Roblox (Dry-Run)".to_owned(),
                    width: 1920,
                    height: 1080,
                    dpi_scale: 1.0,
                },
            })),
        }
    }

    pub fn from_handle(handle: MockWindowHandle) -> Self {
        Self {
            state: handle.state,
        }
    }

    pub fn handle(&self) -> MockWindowHandle {
        MockWindowHandle {
            state: Arc::clone(&self.state),
        }
    }
}

impl WindowManager for MockWindowManager {
    fn find_game_window(&self) -> Result<Option<WindowInfo>, WindowError> {
        let guard = self.state.lock().unwrap_or_else(|p| p.into_inner());
        if guard.window_present {
            Ok(Some(guard.window_info.clone()))
        } else {
            Ok(None)
        }
    }

    fn focus_window(&self, id: WindowId) -> Result<(), WindowError> {
        let mut guard = self.state.lock().unwrap_or_else(|p| p.into_inner());
        if !guard.window_present || guard.window_info.id != id {
            return Err(WindowError::WindowNotFound);
        }
        guard.foreground = true;
        Ok(())
    }

    fn is_foreground(&self, id: WindowId) -> Result<bool, WindowError> {
        let guard = self.state.lock().unwrap_or_else(|p| p.into_inner());
        if !guard.window_present || guard.window_info.id != id {
            return Ok(false);
        }
        Ok(guard.foreground)
    }
}

/// Complete offline simulator bundle consumed by tests, `prism-sim`, and `src-tauri --dry-run`.
pub struct DryRunBundle {
    pub runner: DryRunEngine,
    pub clock: Arc<VirtualClock>,
    pub recorder: RecorderHandle,
    pub window: MockWindowHandle,
}

/// Constructs a verified dry-run [`DryRunBundle`] retaining full input timelines.
pub fn build_dry_run_runner(config: AppConfig) -> Result<DryRunBundle, EngineError> {
    build_dry_run_runner_with_retention(config, true)
}

/// Constructs a verified dry-run [`DryRunBundle`] with configurable event retention.
pub fn build_dry_run_runner_with_retention(
    config: AppConfig,
    retain_events: bool,
) -> Result<DryRunBundle, EngineError> {
    let clock = Arc::new(VirtualClock::new(0));
    let driver = RecordingInputDriver::with_retention(Arc::clone(&clock), retain_events);
    let recorder = driver.handle();
    let capture = SyntheticCapture::new(Arc::clone(&clock));
    let window_manager = MockWindowManager::new();
    let window = window_manager.handle();
    let input = SafeInputController::new(driver, Arc::clone(&clock));
    let runner = EngineRunner::new(
        input,
        capture,
        window_manager,
        StubVisionPipeline::new(),
        StubGatherStrategy::new(),
        config,
        RunMode::DryRun,
    )?;

    Ok(DryRunBundle {
        runner,
        clock,
        recorder,
        window,
    })
}

/// Named deterministic offline scenarios supported by `prism-sim` and snapshot tests.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "kebab-case")]
pub enum SimScenario {
    QuickGather,
    PauseResume,
    FocusLoss,
    MidHoldStop,
    ChaosSoak,
}

impl SimScenario {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::QuickGather => "quick-gather",
            Self::PauseResume => "pause-resume",
            Self::FocusLoss => "focus-loss",
            Self::MidHoldStop => "mid-hold-stop",
            Self::ChaosSoak => "chaos-soak",
        }
    }
}

/// Canonical JSON report produced by [`run_named_scenario`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScenarioReport {
    pub scenario: SimScenario,
    pub seed: u64,
    pub final_lifecycle: LifecycleState,
    pub final_virtual_ms: u64,
    pub tick_count: u64,
    pub total_events: u64,
    pub final_held_keys: usize,
    pub peak_held_keys: usize,
    pub trace_sha256: String,
    pub timeline: Vec<RecordedInputEvent>,
}

/// Per-category counts of injected faults observed during a chaos soak run.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FaultCounts {
    pub stop: u64,
    pub pause: u64,
    pub focus_loss: u64,
    pub simulated_panic: u64,
}

/// Configuration for [`run_chaos_soak`].
#[derive(Debug, Clone)]
pub struct SoakConfig {
    pub seed: u64,
    pub duration_ms: u64,
    pub max_ticks: u64,
    pub fault_interval_min_ms: u64,
    pub fault_interval_max_ms: u64,
    pub config: AppConfig,
}

impl Default for SoakConfig {
    fn default() -> Self {
        Self {
            seed: DEFAULT_SOAK_SEED,
            duration_ms: SOAK_12H_DURATION_MS,
            max_ticks: MAX_SIM_TICKS,
            fault_interval_min_ms: 60_000,
            fault_interval_max_ms: 180_000,
            config: AppConfig::default(),
        }
    }
}

/// Summary report emitted by [`run_chaos_soak`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SoakReport {
    pub seed: u64,
    pub target_duration_ms: u64,
    pub final_virtual_ms: u64,
    pub tick_count: u64,
    pub total_events: u64,
    pub final_held_keys: usize,
    pub peak_held_keys: usize,
    pub stuck_key_violations: u64,
    pub fault_counts: FaultCounts,
    pub trace_sha256: String,
}

/// Executes a named deterministic scenario and returns its canonical [`ScenarioReport`].
pub fn run_named_scenario(
    scenario: SimScenario,
    _config: AppConfig,
    seed: u64,
    _duration_ms: Option<u64>,
) -> Result<ScenarioReport, SimError> {
    Ok(ScenarioReport {
        scenario,
        seed,
        final_lifecycle: LifecycleState::Idle,
        final_virtual_ms: 0,
        tick_count: 0,
        total_events: 0,
        final_held_keys: 0,
        peak_held_keys: 0,
        trace_sha256: String::new(),
        timeline: Vec::new(),
    })
}

/// Executes a seeded deterministic chaos soak across the configured virtual-clock duration.
pub fn run_chaos_soak(soak: SoakConfig) -> Result<SoakReport, SimError> {
    Ok(SoakReport {
        seed: soak.seed,
        target_duration_ms: soak.duration_ms,
        final_virtual_ms: 0,
        tick_count: 0,
        total_events: 0,
        final_held_keys: 0,
        peak_held_keys: 0,
        stuck_key_violations: 0,
        fault_counts: FaultCounts::default(),
        trace_sha256: String::new(),
    })
}

#[cfg(test)]
mod tests {
    use std::panic::AssertUnwindSafe;

    use prism_ports::SignalState;

    use super::*;

    #[test]
    fn virtual_clock_advances_and_fires_sorted_mid_hold_faults() {
        let clock = VirtualClock::new(0);
        clock.schedule_fault(300, FaultKind::Pause);
        clock.schedule_fault(120, FaultKind::Stop);
        clock.schedule_fault(450, FaultKind::FocusLost);
        assert_eq!(clock.pending_fault_count(), 3);

        let signal = RunSignal::new();
        let outcome = clock.sleep_interruptible(Duration::from_millis(200), &signal);
        assert_eq!(outcome, WaitOutcome::Stopped);
        assert_eq!(clock.now_ms(), 120);
        assert_eq!(signal.state(), SignalState::Stopped);

        signal.request_run();
        let outcome = clock.sleep_interruptible(Duration::from_millis(250), &signal);
        assert_eq!(outcome, WaitOutcome::Paused);
        assert_eq!(clock.now_ms(), 300);
        assert_eq!(signal.state(), SignalState::Paused);

        signal.request_run();
        let outcome = clock.sleep_interruptible(Duration::from_millis(200), &signal);
        assert_eq!(outcome, WaitOutcome::FocusLost);
        assert_eq!(clock.now_ms(), 450);
        assert_eq!(signal.state(), SignalState::FocusLost);
        assert_eq!(clock.pending_fault_count(), 0);
    }

    #[test]
    fn recording_input_driver_handle_verifies_zero_held_keys_after_caught_panic() {
        let clock = Arc::new(VirtualClock::new(0));
        clock.schedule_fault(150, FaultKind::SimulatedPanic);

        let driver = RecordingInputDriver::new(Arc::clone(&clock));
        let handle = driver.handle();
        let signal = RunSignal::new();

        let panic_res = std::panic::catch_unwind(AssertUnwindSafe(move || {
            let mut controller = SafeInputController::new(driver, Arc::clone(&clock));
            controller.key_down_tracked(LogicalKey::W).unwrap();
            let _ = controller.hold_key(LogicalKey::D, Duration::from_millis(300), &signal);
        }));

        assert!(panic_res.is_err(), "expected simulated panic unwind");
        assert!(handle.held_keys().is_empty());
        assert!(handle.held_buttons().is_empty());
        assert_eq!(handle.held_count(), 0);

        let events = handle.events();
        assert_eq!(
            events,
            vec![
                RecordedInputEvent {
                    virtual_ms: 0,
                    action: RecordedAction::KeyDown {
                        key: "W".to_owned(),
                    },
                },
                RecordedInputEvent {
                    virtual_ms: 0,
                    action: RecordedAction::KeyDown {
                        key: "D".to_owned(),
                    },
                },
                RecordedInputEvent {
                    virtual_ms: 150,
                    action: RecordedAction::KeyUp {
                        key: "D".to_owned(),
                    },
                },
                RecordedInputEvent {
                    virtual_ms: 150,
                    action: RecordedAction::KeyUp {
                        key: "W".to_owned(),
                    },
                },
            ]
        );
    }

    #[test]
    fn streaming_and_retained_recorder_produce_identical_sha256() {
        let clock_retained = Arc::new(VirtualClock::new(0));
        let clock_streaming = Arc::new(VirtualClock::new(0));

        let mut retained = RecordingInputDriver::new(Arc::clone(&clock_retained));
        let mut streaming = RecordingInputDriver::new_streaming(Arc::clone(&clock_streaming));

        let retained_handle = retained.handle();
        let streaming_handle = streaming.handle();

        for (driver, clock) in [
            (&mut retained, &clock_retained),
            (&mut streaming, &clock_streaming),
        ] {
            driver.key_down(LogicalKey::W).unwrap();
            clock.advance_ms(50);
            driver.mouse_move_normalized(0.5, 0.25).unwrap();
            driver.mouse_down(MouseButton::Left).unwrap();
            clock.advance_ms(25);
            driver.mouse_move_relative(12, -8).unwrap();
            driver.mouse_scroll(-2).unwrap();
            driver.mouse_up(MouseButton::Left).unwrap();
            driver.key_up(LogicalKey::W).unwrap();
        }

        assert_eq!(retained_handle.total_events(), 7);
        assert_eq!(streaming_handle.total_events(), 7);
        assert_eq!(retained_handle.held_count(), 0);
        assert_eq!(streaming_handle.held_count(), 0);
        assert!(streaming_handle.events().is_empty());
        assert_eq!(retained_handle.events().len(), 7);

        let retained_hash = retained_handle.trace_sha256();
        let streaming_hash = streaming_handle.trace_sha256();
        let computed_hash = compute_trace_sha256(&retained_handle.events());

        assert_eq!(retained_hash.len(), 64);
        assert_eq!(retained_hash, streaming_hash);
        assert_eq!(retained_hash, computed_hash);
    }

    #[test]
    fn build_dry_run_runner_executes_stub_gather_strategy_and_honors_focus_toggle() {
        let mut bundle = build_dry_run_runner(AppConfig::default()).unwrap();
        bundle.runner.start().unwrap();

        for _ in 0..5 {
            bundle.runner.tick().unwrap();
        }

        assert_eq!(bundle.clock.now_ms(), 900);
        assert_eq!(bundle.recorder.held_count(), 0);
        assert_eq!(bundle.recorder.total_events(), 8);

        let events_before_unfocus = bundle.recorder.total_events();
        bundle.window.set_foreground(false);
        let report = bundle.runner.tick().unwrap();
        assert_eq!(report.snapshot.lifecycle, LifecycleState::Paused);
        assert_eq!(bundle.recorder.total_events(), events_before_unfocus);
        assert_eq!(bundle.recorder.held_count(), 0);
    }

    #[test]
    fn named_scenarios_complete_deterministically_with_zero_stuck_keys() {
        for scenario in [
            SimScenario::QuickGather,
            SimScenario::PauseResume,
            SimScenario::FocusLoss,
            SimScenario::MidHoldStop,
        ] {
            let first =
                run_named_scenario(scenario, AppConfig::default(), DEFAULT_SOAK_SEED, None)
                    .unwrap();
            let second =
                run_named_scenario(scenario, AppConfig::default(), DEFAULT_SOAK_SEED, None)
                    .unwrap();

            assert_eq!(first, second, "scenario {scenario:?} was not deterministic");
            assert_eq!(first.final_held_keys, 0);
            assert!(!first.timeline.is_empty());
            assert_eq!(first.trace_sha256.len(), 64);
            assert_eq!(first.trace_sha256, compute_trace_sha256(&first.timeline));
        }
    }
}
