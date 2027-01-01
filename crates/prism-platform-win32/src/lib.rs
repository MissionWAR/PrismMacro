use std::time::{Duration, Instant};

use prism_ports::{
    CaptureError, Clock, FrameBuffer, GameLauncher, HotkeyConfig, HotkeyError, HotkeyProvider,
    HotkeyReceiver, InputDriver, InputError, LaunchError, LogicalKey, MouseButton, RunSignal,
    ScreenCapture, WaitOutcome, WindowError, WindowId, WindowInfo, WindowManager,
};

/// Isolated Phase 1 Win32 adapter stub.
///
/// Implements all six `prism-ports` traits safely offline without synthesizing real OS
/// input, capturing screens, or launching Roblox. Live Win32 implementations land in Phase 5.
#[derive(Debug)]
pub struct Win32AdapterStub {
    started_at: Instant,
}

impl Default for Win32AdapterStub {
    fn default() -> Self {
        Self::new()
    }
}

impl Win32AdapterStub {
    pub fn new() -> Self {
        Self {
            started_at: Instant::now(),
        }
    }
}

impl ScreenCapture for Win32AdapterStub {
    fn capture_client_frame(&self, _window: WindowId) -> Result<FrameBuffer, CaptureError> {
        Err(CaptureError::Unsupported(
            "Win32 screen capture is implemented in Phase 5".to_string(),
        ))
    }
}

impl InputDriver for Win32AdapterStub {
    fn key_down(&mut self, _key: LogicalKey) -> Result<(), InputError> {
        Err(InputError::Unsupported(
            "Win32 keyboard input synthesis is implemented in Phase 5".to_string(),
        ))
    }

    fn key_up(&mut self, _key: LogicalKey) -> Result<(), InputError> {
        Err(InputError::Unsupported(
            "Win32 keyboard input synthesis is implemented in Phase 5".to_string(),
        ))
    }

    fn mouse_move_normalized(&mut self, _x_norm: f32, _y_norm: f32) -> Result<(), InputError> {
        Err(InputError::Unsupported(
            "Win32 mouse input synthesis is implemented in Phase 5".to_string(),
        ))
    }

    fn mouse_move_relative(&mut self, _dx: i32, _dy: i32) -> Result<(), InputError> {
        Err(InputError::Unsupported(
            "Win32 mouse input synthesis is implemented in Phase 5".to_string(),
        ))
    }

    fn mouse_down(&mut self, _button: MouseButton) -> Result<(), InputError> {
        Err(InputError::Unsupported(
            "Win32 mouse input synthesis is implemented in Phase 5".to_string(),
        ))
    }

    fn mouse_up(&mut self, _button: MouseButton) -> Result<(), InputError> {
        Err(InputError::Unsupported(
            "Win32 mouse input synthesis is implemented in Phase 5".to_string(),
        ))
    }

    fn mouse_scroll(&mut self, _delta_notches: i32) -> Result<(), InputError> {
        Err(InputError::Unsupported(
            "Win32 mouse scroll synthesis is implemented in Phase 5".to_string(),
        ))
    }
}

impl WindowManager for Win32AdapterStub {
    fn find_game_window(&self) -> Result<Option<WindowInfo>, WindowError> {
        Ok(None)
    }

    fn focus_window(&self, _id: WindowId) -> Result<(), WindowError> {
        Err(WindowError::Unsupported(
            "Win32 window focus is implemented in Phase 5".to_string(),
        ))
    }

    fn is_foreground(&self, _id: WindowId) -> Result<bool, WindowError> {
        Ok(false)
    }
}

impl Clock for Win32AdapterStub {
    fn now_ms(&self) -> u64 {
        u64::try_from(self.started_at.elapsed().as_millis()).unwrap_or(u64::MAX)
    }

    fn sleep_interruptible(&self, duration: Duration, signal: &RunSignal) -> WaitOutcome {
        signal.wait_timeout(duration)
    }
}

impl HotkeyProvider for Win32AdapterStub {
    fn register(&mut self, _bindings: HotkeyConfig) -> Result<HotkeyReceiver, HotkeyError> {
        Err(HotkeyError::Unsupported(
            "Win32 global hotkey registration is implemented in Phase 5".to_string(),
        ))
    }
}

impl GameLauncher for Win32AdapterStub {
    fn launch_roblox_uri(&self, _uri: &str) -> Result<(), LaunchError> {
        Err(LaunchError::Unsupported(
            "Win32 Roblox URI launcher is implemented in Phase 5".to_string(),
        ))
    }

    fn is_roblox_running(&self) -> bool {
        false
    }

    fn close_roblox_gracefully(&self) -> Result<(), LaunchError> {
        Err(LaunchError::Unsupported(
            "Win32 Roblox graceful shutdown is implemented in Phase 5".to_string(),
        ))
    }
}

/// Verifies approved Microsoft `windows` bindings link cleanly under `cfg(windows)`.
#[cfg(windows)]
pub fn win32_foundation_ready() -> bool {
    windows::Win32::Foundation::S_OK.is_ok()
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use prism_ports::{
        CaptureError, Clock, GameLauncher, HotkeyConfig, HotkeyError, HotkeyProvider, InputDriver,
        InputError, LaunchError, LogicalKey, MouseButton, RunSignal, ScreenCapture, WaitOutcome,
        WindowError, WindowId, WindowManager,
    };

    use super::*;

    #[test]
    fn win32_stub_implements_all_six_ports_safely_offline() {
        let mut stub = Win32AdapterStub::new();
        let window_id = WindowId(1);

        assert!(matches!(
            stub.capture_client_frame(window_id),
            Err(CaptureError::Unsupported(_))
        ));

        assert!(matches!(
            stub.key_down(LogicalKey::W),
            Err(InputError::Unsupported(_))
        ));
        assert!(matches!(
            stub.key_up(LogicalKey::W),
            Err(InputError::Unsupported(_))
        ));
        assert!(matches!(
            stub.mouse_move_normalized(0.5, 0.5),
            Err(InputError::Unsupported(_))
        ));
        assert!(matches!(
            stub.mouse_move_relative(5, -5),
            Err(InputError::Unsupported(_))
        ));
        assert!(matches!(
            stub.mouse_down(MouseButton::Left),
            Err(InputError::Unsupported(_))
        ));
        assert!(matches!(
            stub.mouse_up(MouseButton::Left),
            Err(InputError::Unsupported(_))
        ));
        assert!(matches!(
            stub.mouse_scroll(1),
            Err(InputError::Unsupported(_))
        ));

        assert_eq!(stub.find_game_window(), Ok(None));
        assert!(matches!(
            stub.focus_window(window_id),
            Err(WindowError::Unsupported(_))
        ));
        assert_eq!(stub.is_foreground(window_id), Ok(false));

        let signal = RunSignal::new();
        let t0 = stub.now_ms();
        assert_eq!(
            stub.sleep_interruptible(Duration::from_millis(5), &signal),
            WaitOutcome::Completed
        );
        assert!(stub.now_ms() >= t0);

        signal.request_stop();
        assert_eq!(
            stub.sleep_interruptible(Duration::from_secs(1), &signal),
            WaitOutcome::Stopped
        );

        assert!(matches!(
            stub.register(HotkeyConfig::default()),
            Err(HotkeyError::Unsupported(_))
        ));

        assert!(matches!(
            stub.launch_roblox_uri("roblox://placeId=1537690962"),
            Err(LaunchError::Unsupported(_))
        ));
        assert!(!stub.is_roblox_running());
        assert!(matches!(
            stub.close_roblox_gracefully(),
            Err(LaunchError::Unsupported(_))
        ));
    }

    #[cfg(windows)]
    #[test]
    fn win32_foundation_bindings_link_on_windows() {
        assert!(win32_foundation_ready());
    }
}
