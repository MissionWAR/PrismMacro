use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Condvar, Mutex, mpsc};
use std::time::{Duration, Instant};

use thiserror::Error;

/// Opaque identifier for a captured OS window handle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WindowId(pub u64);

/// Metadata describing a located game client window.
#[derive(Debug, Clone, PartialEq)]
pub struct WindowInfo {
    pub id: WindowId,
    pub title: String,
    pub width: u32,
    pub height: u32,
    pub dpi_scale: f32,
}

/// Tightly packed BGRA8 frame captured from the game client viewport.
#[derive(Debug, Clone, PartialEq)]
pub struct FrameBuffer {
    pub width: u32,
    pub height: u32,
    pub dpi_scale: f32,
    pub captured_at_ms: u64,
    pub bgra_pixels: Vec<u8>,
}

/// OS-agnostic logical keys supported by Prism Macro input actions and hotkeys.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LogicalKey {
    W,
    A,
    S,
    D,
    Space,
    E,
    Q,
    R,
    Comma,
    Period,
    Slash,
    Escape,
    Enter,
    Digit1,
    Digit2,
    Digit3,
    Digit4,
    Digit5,
    Digit6,
    Digit7,
    F1,
    F2,
    F3,
}

/// Logical mouse buttons supported by the input port.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}

/// Global hotkey actions dispatched by a `HotkeyProvider`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HotkeyAction {
    Start,
    PauseResume,
    Stop,
}

/// Key bindings for the macro's global lifecycle hotkeys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HotkeyConfig {
    pub start_key: LogicalKey,
    pub pause_resume_key: LogicalKey,
    pub stop_key: LogicalKey,
}

impl Default for HotkeyConfig {
    fn default() -> Self {
        Self {
            start_key: LogicalKey::F1,
            pause_resume_key: LogicalKey::F2,
            stop_key: LogicalKey::F3,
        }
    }
}

/// Receiver channel yielding triggered global hotkey actions.
#[derive(Debug)]
pub struct HotkeyReceiver {
    rx: mpsc::Receiver<HotkeyAction>,
}

impl HotkeyReceiver {
    pub fn new(rx: mpsc::Receiver<HotkeyAction>) -> Self {
        Self { rx }
    }

    pub fn try_recv(&self) -> Result<HotkeyAction, mpsc::TryRecvError> {
        self.rx.try_recv()
    }

    pub fn recv_timeout(&self, timeout: Duration) -> Result<HotkeyAction, mpsc::RecvTimeoutError> {
        self.rx.recv_timeout(timeout)
    }

    pub fn into_inner(self) -> mpsc::Receiver<HotkeyAction> {
        self.rx
    }
}

/// Current execution signal state shared across the engine and clock waits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SignalState {
    Running = 0,
    Paused = 1,
    Stopped = 2,
    FocusLost = 3,
}

impl SignalState {
    fn from_u8(value: u8) -> Self {
        match value {
            0 => Self::Running,
            1 => Self::Paused,
            2 => Self::Stopped,
            3 => Self::FocusLost,
            _ => Self::Stopped,
        }
    }
}

/// Outcome returned by an interruptible wait on a `Clock` or `RunSignal`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WaitOutcome {
    Completed,
    Paused,
    Stopped,
    FocusLost,
}

impl From<SignalState> for WaitOutcome {
    fn from(state: SignalState) -> Self {
        match state {
            SignalState::Running => Self::Completed,
            SignalState::Paused => Self::Paused,
            SignalState::Stopped => Self::Stopped,
            SignalState::FocusLost => Self::FocusLost,
        }
    }
}

/// Lock-free / Condvar-backed cancellation and pause signal with zero async runtime dependency.
#[derive(Debug)]
pub struct RunSignal {
    state: AtomicU8,
    lock: Mutex<()>,
    cvar: Condvar,
}

impl Default for RunSignal {
    fn default() -> Self {
        Self::new()
    }
}

impl RunSignal {
    /// Creates a new `RunSignal` initialized to `SignalState::Running`.
    pub fn new() -> Self {
        Self {
            state: AtomicU8::new(SignalState::Running as u8),
            lock: Mutex::new(()),
            cvar: Condvar::new(),
        }
    }

    /// Reads the current `SignalState`.
    pub fn state(&self) -> SignalState {
        SignalState::from_u8(self.state.load(Ordering::Acquire))
    }

    /// Returns `Some(state)` if execution is interrupted (`Paused`, `Stopped`, or `FocusLost`).
    pub fn interrupted_state(&self) -> Option<SignalState> {
        match self.state() {
            SignalState::Running => None,
            other => Some(other),
        }
    }

    /// Returns `true` when the signal is not in `SignalState::Running`.
    pub fn is_interrupted(&self) -> bool {
        self.interrupted_state().is_some()
    }

    fn set_state(&self, next: SignalState) {
        let _guard = self.lock.lock().unwrap_or_else(|p| p.into_inner());
        self.state.store(next as u8, Ordering::Release);
        self.cvar.notify_all();
    }

    /// Transitions the signal to `SignalState::Running` and wakes waiters.
    pub fn request_run(&self) {
        self.set_state(SignalState::Running);
    }

    /// Transitions the signal to `SignalState::Paused` and wakes waiters immediately.
    pub fn request_pause(&self) {
        self.set_state(SignalState::Paused);
    }

    /// Atomically transitions `SignalState::Running -> SignalState::Paused` under the signal lock,
    /// waking waiters and returning `true`.
    ///
    /// Returns `false` without modifying state if the signal is already `Paused`, `Stopped`, or
    /// `FocusLost`, ensuring a concurrent pause can never overwrite `SignalState::Stopped`.
    pub fn request_pause_if_running(&self) -> bool {
        let _guard = self.lock.lock().unwrap_or_else(|p| p.into_inner());
        if SignalState::from_u8(self.state.load(Ordering::Acquire)) == SignalState::Running {
            self.state
                .store(SignalState::Paused as u8, Ordering::Release);
            self.cvar.notify_all();
            true
        } else {
            false
        }
    }

    /// Transitions the signal to `SignalState::Stopped` and wakes waiters immediately.
    pub fn request_stop(&self) {
        self.set_state(SignalState::Stopped);
    }

    /// Transitions the signal to `SignalState::FocusLost` and wakes waiters immediately.
    pub fn notify_focus_lost(&self) {
        self.set_state(SignalState::FocusLost);
    }

    /// Waits up to `duration` for an interruption without calling `std::thread::sleep`.
    pub fn wait_timeout(&self, duration: Duration) -> WaitOutcome {
        if let Some(interrupted) = self.interrupted_state() {
            return WaitOutcome::from(interrupted);
        }

        if duration.is_zero() {
            return WaitOutcome::Completed;
        }

        let deadline = Instant::now() + duration;
        let mut guard = self.lock.lock().unwrap_or_else(|p| p.into_inner());

        loop {
            if let Some(interrupted) = self.interrupted_state() {
                return WaitOutcome::from(interrupted);
            }

            let now = Instant::now();
            if now >= deadline {
                return WaitOutcome::Completed;
            }

            let remaining = deadline.saturating_duration_since(now);
            let (next_guard, timeout_result) = self
                .cvar
                .wait_timeout(guard, remaining)
                .unwrap_or_else(|p| p.into_inner());
            guard = next_guard;

            if let Some(interrupted) = self.interrupted_state() {
                return WaitOutcome::from(interrupted);
            }

            if timeout_result.timed_out() {
                return WaitOutcome::Completed;
            }
        }
    }
}

/// Errors produced by `ScreenCapture` adapters.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum CaptureError {
    #[error("game window not found")]
    WindowNotFound,
    #[error("frame capture failed: {0}")]
    CaptureFailed(String),
    #[error("screen capture unsupported: {0}")]
    Unsupported(String),
}

/// Errors produced by `InputDriver` adapters.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum InputError {
    #[error("input device busy")]
    DeviceBusy,
    #[error("invalid mouse coordinate: {0}")]
    InvalidCoordinate(String),
    #[error("input synthesis failed: {0}")]
    SynthesisFailed(String),
    #[error("input driver unsupported: {0}")]
    Unsupported(String),
}

/// Errors produced by `WindowManager` adapters.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum WindowError {
    #[error("game window not found")]
    WindowNotFound,
    #[error("failed to focus window: {0}")]
    FocusFailed(String),
    #[error("window manager unsupported: {0}")]
    Unsupported(String),
}

/// Errors produced by `HotkeyProvider` adapters.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum HotkeyError {
    #[error("hotkey conflict on key {0:?}")]
    Conflict(LogicalKey),
    #[error("hotkey registration failed: {0}")]
    RegistrationFailed(String),
    #[error("hotkey provider unsupported: {0}")]
    Unsupported(String),
}

/// Errors produced by `GameLauncher` adapters.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum LaunchError {
    #[error("game process is not running")]
    ProcessNotRunning,
    #[error("invalid launch URI: {0}")]
    InvalidUri(String),
    #[error("failed to launch game: {0}")]
    LaunchFailed(String),
    #[error("game launcher unsupported: {0}")]
    Unsupported(String),
}

/// 1. OS Screen Capture Port — produces DPI-normalized frame buffers.
pub trait ScreenCapture: Send + Sync {
    fn capture_client_frame(&self, window: WindowId) -> Result<FrameBuffer, CaptureError>;
}

/// 2. OS Input Synthesis Port — thin scan-code wrapper (owned exclusively by `SafeInputController`).
pub trait InputDriver: Send {
    fn key_down(&mut self, key: LogicalKey) -> Result<(), InputError>;
    fn key_up(&mut self, key: LogicalKey) -> Result<(), InputError>;
    fn mouse_move_normalized(&mut self, x_norm: f32, y_norm: f32) -> Result<(), InputError>;
    fn mouse_move_relative(&mut self, dx: i32, dy: i32) -> Result<(), InputError>;
    fn mouse_down(&mut self, button: MouseButton) -> Result<(), InputError>;
    fn mouse_up(&mut self, button: MouseButton) -> Result<(), InputError>;
    fn mouse_scroll(&mut self, delta_notches: i32) -> Result<(), InputError>;
}

/// 3. Window Management Port — locates and validates the Roblox client window.
pub trait WindowManager: Send + Sync {
    fn find_game_window(&self) -> Result<Option<WindowInfo>, WindowError>;
    fn focus_window(&self, id: WindowId) -> Result<(), WindowError>;
    fn is_foreground(&self, id: WindowId) -> Result<bool, WindowError>;
}

/// 4. Virtualizable Clock Port — enables instant deterministic offline tests.
pub trait Clock: Send + Sync {
    fn now_ms(&self) -> u64;
    fn sleep_interruptible(&self, duration: Duration, signal: &RunSignal) -> WaitOutcome;
}

/// 5. Global Hotkey Port — OS-wide Start / Pause-Resume / Stop triggers.
pub trait HotkeyProvider: Send {
    fn register(&mut self, bindings: HotkeyConfig) -> Result<HotkeyReceiver, HotkeyError>;
}

/// 6. Game Process & Reconnect Launcher Port.
pub trait GameLauncher: Send + Sync {
    fn launch_roblox_uri(&self, uri: &str) -> Result<(), LaunchError>;
    fn is_roblox_running(&self) -> bool;
    fn close_roblox_gracefully(&self) -> Result<(), LaunchError>;
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, mpsc};
    use std::thread;
    use std::time::Duration;

    use super::*;

    #[test]
    fn run_signal_transitions_between_running_paused_stopped_and_focus_lost() {
        let signal = RunSignal::new();
        assert_eq!(signal.state(), SignalState::Running);
        assert_eq!(signal.interrupted_state(), None);
        assert!(!signal.is_interrupted());

        signal.request_pause();
        assert_eq!(signal.state(), SignalState::Paused);
        assert_eq!(signal.interrupted_state(), Some(SignalState::Paused));
        assert!(signal.is_interrupted());
        assert_eq!(
            signal.wait_timeout(Duration::from_millis(50)),
            WaitOutcome::Paused
        );

        signal.request_run();
        assert_eq!(signal.state(), SignalState::Running);
        assert_eq!(signal.interrupted_state(), None);
        assert!(!signal.is_interrupted());

        signal.notify_focus_lost();
        assert_eq!(signal.state(), SignalState::FocusLost);
        assert_eq!(signal.interrupted_state(), Some(SignalState::FocusLost));
        assert_eq!(
            signal.wait_timeout(Duration::from_millis(50)),
            WaitOutcome::FocusLost
        );

        signal.request_stop();
        assert_eq!(signal.state(), SignalState::Stopped);
        assert_eq!(signal.interrupted_state(), Some(SignalState::Stopped));
        assert_eq!(
            signal.wait_timeout(Duration::from_millis(50)),
            WaitOutcome::Stopped
        );
    }

    #[test]
    fn run_signal_request_pause_if_running_never_overwrites_stopped_or_non_running() {
        let signal = RunSignal::new();
        assert_eq!(signal.state(), SignalState::Running);

        // Running -> Paused succeeds
        assert!(signal.request_pause_if_running());
        assert_eq!(signal.state(), SignalState::Paused);

        // Paused -> Paused is a no-op returning false
        assert!(!signal.request_pause_if_running());
        assert_eq!(signal.state(), SignalState::Paused);

        // Stopped must NEVER be overwritten by Paused
        signal.request_stop();
        assert!(!signal.request_pause_if_running());
        assert_eq!(signal.state(), SignalState::Stopped);

        // FocusLost is not Running and returns false without overwriting
        signal.notify_focus_lost();
        assert!(!signal.request_pause_if_running());
        assert_eq!(signal.state(), SignalState::FocusLost);
    }

    #[test]
    fn run_signal_wait_timeout_completes_when_running_and_wakes_on_stop() {
        let signal = Arc::new(RunSignal::new());
        assert_eq!(
            signal.wait_timeout(Duration::from_millis(5)),
            WaitOutcome::Completed
        );

        let stopper = Arc::clone(&signal);
        let handle = thread::spawn(move || {
            let blocker = RunSignal::new();
            let _ = blocker.wait_timeout(Duration::from_millis(15));
            stopper.request_stop();
        });

        let outcome = signal.wait_timeout(Duration::from_secs(2));
        assert_eq!(outcome, WaitOutcome::Stopped);
        handle.join().unwrap();
    }

    #[test]
    fn hotkey_config_defaults_to_f1_f2_f3_and_receiver_delivers_actions() {
        let cfg = HotkeyConfig::default();
        assert_eq!(cfg.start_key, LogicalKey::F1);
        assert_eq!(cfg.pause_resume_key, LogicalKey::F2);
        assert_eq!(cfg.stop_key, LogicalKey::F3);

        let (tx, rx) = mpsc::channel();
        let receiver = HotkeyReceiver::new(rx);
        tx.send(HotkeyAction::Stop).unwrap();
        assert_eq!(receiver.try_recv().unwrap(), HotkeyAction::Stop);
    }
}
