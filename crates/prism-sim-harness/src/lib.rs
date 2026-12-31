//! Pure OS-agnostic deterministic offline simulator, fault-injecting `VirtualClock`,
//! shared-handle `RecordingInputDriver`, dry-run runner bundle, and seeded 12-hour chaos soak
//! engine for Prism Macro (`FOUND-02`, `D-09`, `D-10`, `D-11`, `D-12`).

use std::collections::VecDeque;
use std::fmt::Write as _;
use std::panic::{self, AssertUnwindSafe};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use prism_core::{ConfigError, EngineError, EngineRunner, SafeInputController, StepOutcome};
use prism_plugins_api::StubGatherStrategy;
use prism_ports::{
    CaptureError, Clock, FrameBuffer, InputDriver, InputError, LogicalKey, MouseButton, RunSignal,
    ScreenCapture, SignalState, WaitOutcome, WindowError, WindowId, WindowInfo, WindowManager,
};
use prism_protocol::{AppConfig, LifecycleState, RunMode};
use prism_vision::{PixelRect, StubVisionPipeline};
use rand::{RngExt, SeedableRng};
use rand_chacha::ChaCha8Rng;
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

    pub fn advance_ms(&self, delta_ms: u64) -> u64 {
        let mut current = self.now_ms.load(Ordering::Acquire);
        loop {
            let next = current.saturating_add(delta_ms);
            match self.now_ms.compare_exchange_weak(
                current,
                next,
                Ordering::AcqRel,
                Ordering::Acquire,
            ) {
                Ok(_) => return next,
                Err(observed) => current = observed,
            }
        }
    }

    pub fn schedule_fault(&self, trigger_at_ms: u64, kind: FaultKind) {
        let mut queue = self.faults.lock().unwrap_or_else(|p| p.into_inner());
        let insert_idx = queue
            .iter()
            .position(|existing| existing.trigger_at_ms > trigger_at_ms)
            .unwrap_or(queue.len());
        queue.insert(
            insert_idx,
            ScheduledFault {
                trigger_at_ms,
                kind,
            },
        );
    }

    pub fn schedule_faults<I>(&self, faults: I)
    where
        I: IntoIterator<Item = ScheduledFault>,
    {
        for fault in faults {
            self.schedule_fault(fault.trigger_at_ms, fault.kind);
        }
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

    fn sleep_interruptible(&self, duration: Duration, signal: &RunSignal) -> WaitOutcome {
        if let Some(interrupted) = signal.interrupted_state() {
            return WaitOutcome::from(interrupted);
        }

        let t0 = self.now_ms.load(Ordering::Acquire);
        let duration_ms = u64::try_from(duration.as_millis()).unwrap_or(u64::MAX);
        let target = t0.saturating_add(duration_ms);

        let triggered_fault = {
            let mut queue = self.faults.lock().unwrap_or_else(|p| p.into_inner());
            if queue
                .front()
                .is_some_and(|fault| fault.trigger_at_ms <= target)
            {
                queue.pop_front()
            } else {
                None
            }
        };

        if let Some(fault) = triggered_fault {
            let fault_ms = fault.trigger_at_ms.max(t0);
            self.now_ms.store(fault_ms, Ordering::Release);
            return match fault.kind {
                FaultKind::Stop => {
                    signal.request_stop();
                    WaitOutcome::Stopped
                }
                FaultKind::Pause => {
                    signal.request_pause();
                    WaitOutcome::Paused
                }
                FaultKind::FocusLost => {
                    signal.notify_focus_lost();
                    WaitOutcome::FocusLost
                }
                FaultKind::SimulatedPanic => {
                    panic!("prism-sim injected chaos panic at {fault_ms}ms");
                }
            };
        }

        self.now_ms.store(target, Ordering::Release);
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
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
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

fn update_hasher_with_str(hasher: &mut Sha256, value: &str) {
    let len = u32::try_from(value.len()).unwrap_or(u32::MAX);
    hasher.update(len.to_le_bytes());
    hasher.update(value.as_bytes());
}

fn update_hasher_with_event(hasher: &mut Sha256, event: &RecordedInputEvent) {
    hasher.update(event.virtual_ms.to_le_bytes());
    match &event.action {
        RecordedAction::KeyDown { key } => {
            hasher.update([1u8]);
            update_hasher_with_str(hasher, key);
        }
        RecordedAction::KeyUp { key } => {
            hasher.update([2u8]);
            update_hasher_with_str(hasher, key);
        }
        RecordedAction::MouseDown { button } => {
            hasher.update([3u8]);
            update_hasher_with_str(hasher, button);
        }
        RecordedAction::MouseUp { button } => {
            hasher.update([4u8]);
            update_hasher_with_str(hasher, button);
        }
        RecordedAction::MouseMoveNormalized { x_milli, y_milli } => {
            hasher.update([5u8]);
            hasher.update(x_milli.to_le_bytes());
            hasher.update(y_milli.to_le_bytes());
        }
        RecordedAction::MouseMoveRelative { dx, dy } => {
            hasher.update([6u8]);
            hasher.update(dx.to_le_bytes());
            hasher.update(dy.to_le_bytes());
        }
        RecordedAction::MouseScroll { delta_notches } => {
            hasher.update([7u8]);
            hasher.update(delta_notches.to_le_bytes());
        }
    }
}

fn finalize_sha256_hex(hasher: Sha256) -> String {
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(digest.len() * 2);
    for byte in digest {
        let _ = write!(&mut hex, "{byte:02x}");
    }
    hex
}

/// Computes the deterministic lowercase 64-char SHA-256 hex digest over a canonical event slice.
pub fn compute_trace_sha256(events: &[RecordedInputEvent]) -> String {
    let mut hasher = Sha256::new();
    for event in events {
        update_hasher_with_event(&mut hasher, event);
    }
    finalize_sha256_hex(hasher)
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
        let guard = self.state.lock().unwrap_or_else(|p| p.into_inner());
        finalize_sha256_hex(guard.hasher.clone())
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

    fn record_with<F>(&self, action: RecordedAction, mutate_held: F)
    where
        F: FnOnce(&mut RecorderState),
    {
        let event = RecordedInputEvent {
            virtual_ms: self.clock.now_ms(),
            action,
        };
        let mut guard = self.state.lock().unwrap_or_else(|p| p.into_inner());
        mutate_held(&mut guard);
        let held_now = guard.held_keys.len() + guard.held_buttons.len();
        if held_now > guard.peak_held_count {
            guard.peak_held_count = held_now;
        }
        guard.total_events = guard.total_events.saturating_add(1);
        update_hasher_with_event(&mut guard.hasher, &event);
        if guard.retain_events {
            guard.events.push(event);
        }
    }
}

impl InputDriver for RecordingInputDriver {
    fn key_down(&mut self, key: LogicalKey) -> Result<(), InputError> {
        self.record_with(
            RecordedAction::KeyDown {
                key: logical_key_name(key).to_owned(),
            },
            |state| {
                if !state.held_keys.contains(&key) {
                    state.held_keys.push(key);
                }
            },
        );
        Ok(())
    }

    fn key_up(&mut self, key: LogicalKey) -> Result<(), InputError> {
        self.record_with(
            RecordedAction::KeyUp {
                key: logical_key_name(key).to_owned(),
            },
            |state| {
                if let Some(pos) = state.held_keys.iter().rposition(|held| *held == key) {
                    state.held_keys.remove(pos);
                }
            },
        );
        Ok(())
    }

    fn mouse_move_normalized(&mut self, x_norm: f32, y_norm: f32) -> Result<(), InputError> {
        if !x_norm.is_finite() || !y_norm.is_finite() {
            return Err(InputError::InvalidCoordinate(format!(
                "non-finite normalized mouse coordinate ({x_norm}, {y_norm})"
            )));
        }
        let x_milli = (x_norm * 1000.0).round() as i32;
        let y_milli = (y_norm * 1000.0).round() as i32;
        self.record_with(
            RecordedAction::MouseMoveNormalized { x_milli, y_milli },
            |_| {},
        );
        Ok(())
    }

    fn mouse_move_relative(&mut self, dx: i32, dy: i32) -> Result<(), InputError> {
        self.record_with(RecordedAction::MouseMoveRelative { dx, dy }, |_| {});
        Ok(())
    }

    fn mouse_down(&mut self, button: MouseButton) -> Result<(), InputError> {
        self.record_with(
            RecordedAction::MouseDown {
                button: mouse_button_name(button).to_owned(),
            },
            |state| {
                if !state.held_buttons.contains(&button) {
                    state.held_buttons.push(button);
                }
            },
        );
        Ok(())
    }

    fn mouse_up(&mut self, button: MouseButton) -> Result<(), InputError> {
        self.record_with(
            RecordedAction::MouseUp {
                button: mouse_button_name(button).to_owned(),
            },
            |state| {
                if let Some(pos) = state.held_buttons.iter().rposition(|held| *held == button) {
                    state.held_buttons.remove(pos);
                }
            },
        );
        Ok(())
    }

    fn mouse_scroll(&mut self, delta_notches: i32) -> Result<(), InputError> {
        self.record_with(RecordedAction::MouseScroll { delta_notches }, |_| {});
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
        Self::with_dimensions(
            clock,
            DEFAULT_SYNTHETIC_WIDTH,
            DEFAULT_SYNTHETIC_HEIGHT,
            1.0,
        )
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

/// Geometry and scroll-behavior configuration for [`VirtualScrollCapture`] & [`VirtualScrollInputDriver`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VirtualScrollViewport {
    pub frame_width: u32,
    pub frame_height: u32,
    pub dpi_scale: f32,
    pub panel_rect: PixelRect,
    pub canvas_height: u32,
    pub px_per_notch: u32,
    pub require_cursor_in_panel: bool,
    pub infinite_scroll_mode: bool,
}

#[derive(Debug)]
struct VirtualScrollState {
    scroll_offset_px: u32,
    max_scroll_px: u32,
    px_per_notch: u32,
    frame_width: u32,
    frame_height: u32,
    panel_rect: PixelRect,
    require_cursor_in_panel: bool,
    infinite_scroll_mode: bool,
    cursor_norm: Option<(f32, f32)>,
    scroll_events_applied: u32,
    scroll_events_ignored_outside_panel: u32,
    frames_captured: u32,
}

/// Cloneable, panic-safe handle for inspecting or mutating virtual Quest Panel scroll state.
#[derive(Clone)]
pub struct VirtualScrollHandle {
    state: Arc<Mutex<VirtualScrollState>>,
}

impl VirtualScrollHandle {
    pub fn scroll_offset_px(&self) -> u32 {
        self.state
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .scroll_offset_px
    }

    pub fn max_scroll_px(&self) -> u32 {
        self.state
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .max_scroll_px
    }

    pub fn set_scroll_offset_px(&self, offset_px: u32) {
        let mut guard = self.state.lock().unwrap_or_else(|p| p.into_inner());
        guard.scroll_offset_px = if guard.infinite_scroll_mode {
            offset_px
        } else {
            offset_px.min(guard.max_scroll_px)
        };
    }

    pub fn cursor_norm(&self) -> Option<(f32, f32)> {
        self.state
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .cursor_norm
    }

    pub fn scroll_events_applied(&self) -> u32 {
        self.state
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .scroll_events_applied
    }

    pub fn scroll_events_ignored_outside_panel(&self) -> u32 {
        self.state
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .scroll_events_ignored_outside_panel
    }

    pub fn frames_captured(&self) -> u32 {
        self.state
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .frames_captured
    }

    pub fn is_at_bottom(&self) -> bool {
        let guard = self.state.lock().unwrap_or_else(|p| p.into_inner());
        !guard.infinite_scroll_mode && guard.scroll_offset_px >= guard.max_scroll_px
    }
}

/// Offline [`ScreenCapture`] rendering a scrollable BGRA Quest Panel viewport with a moving
/// far-right scrollbar thumb (`D-13`, `VISN-03`).
pub struct VirtualScrollCapture {
    clock: Arc<VirtualClock>,
    viewport: VirtualScrollViewport,
    base_frame_bgra: Vec<u8>,
    panel_canvas_bgra: Vec<u8>,
    state: Arc<Mutex<VirtualScrollState>>,
}

impl VirtualScrollCapture {
    pub fn new(
        clock: Arc<VirtualClock>,
        viewport: VirtualScrollViewport,
        base_frame_bgra: Vec<u8>,
        panel_canvas_bgra: Vec<u8>,
    ) -> Result<(Self, VirtualScrollHandle), SimError> {
        if viewport.frame_width == 0 || viewport.frame_height == 0 {
            return Err(SimError::Io(
                "virtual scroll frame dimensions must be non-zero".to_owned(),
            ));
        }
        if !viewport.dpi_scale.is_finite() || viewport.dpi_scale <= 0.0 {
            return Err(SimError::Io(
                "virtual scroll dpi_scale must be finite and positive".to_owned(),
            ));
        }
        if viewport.panel_rect.is_empty()
            || viewport.panel_rect.right() > viewport.frame_width
            || viewport.panel_rect.bottom() > viewport.frame_height
        {
            return Err(SimError::Io(
                "virtual scroll panel_rect must be non-empty and contained within frame".to_owned(),
            ));
        }
        if viewport.canvas_height < viewport.panel_rect.height {
            return Err(SimError::Io(
                "virtual scroll canvas_height must be >= panel_rect.height".to_owned(),
            ));
        }
        if viewport.px_per_notch == 0 {
            return Err(SimError::Io(
                "virtual scroll px_per_notch must be >= 1".to_owned(),
            ));
        }

        let expected_base_len = (viewport.frame_width as usize)
            .checked_mul(viewport.frame_height as usize)
            .and_then(|px| px.checked_mul(4))
            .ok_or_else(|| SimError::Io("base frame BGRA dimensions overflow".to_owned()))?;
        if base_frame_bgra.len() != expected_base_len {
            return Err(SimError::Io(format!(
                "base_frame_bgra length mismatch: expected {expected_base_len}, got {}",
                base_frame_bgra.len()
            )));
        }

        let expected_canvas_len = (viewport.panel_rect.width as usize)
            .checked_mul(viewport.canvas_height as usize)
            .and_then(|px| px.checked_mul(4))
            .ok_or_else(|| SimError::Io("panel canvas BGRA dimensions overflow".to_owned()))?;
        if panel_canvas_bgra.len() != expected_canvas_len {
            return Err(SimError::Io(format!(
                "panel_canvas_bgra length mismatch: expected {expected_canvas_len}, got {}",
                panel_canvas_bgra.len()
            )));
        }

        let max_scroll_px = viewport
            .canvas_height
            .saturating_sub(viewport.panel_rect.height);

        let state = Arc::new(Mutex::new(VirtualScrollState {
            scroll_offset_px: 0,
            max_scroll_px,
            px_per_notch: viewport.px_per_notch,
            frame_width: viewport.frame_width,
            frame_height: viewport.frame_height,
            panel_rect: viewport.panel_rect,
            require_cursor_in_panel: viewport.require_cursor_in_panel,
            infinite_scroll_mode: viewport.infinite_scroll_mode,
            cursor_norm: None,
            scroll_events_applied: 0,
            scroll_events_ignored_outside_panel: 0,
            frames_captured: 0,
        }));
        let handle = VirtualScrollHandle {
            state: Arc::clone(&state),
        };
        Ok((
            Self {
                clock,
                viewport,
                base_frame_bgra,
                panel_canvas_bgra,
                state,
            },
            handle,
        ))
    }
}

impl ScreenCapture for VirtualScrollCapture {
    fn capture_client_frame(&self, _window: WindowId) -> Result<FrameBuffer, CaptureError> {
        let (scroll_offset_px, max_scroll_px, infinite_scroll_mode) = {
            let mut guard = self.state.lock().unwrap_or_else(|p| p.into_inner());
            guard.frames_captured = guard.frames_captured.saturating_add(1);
            (
                guard.scroll_offset_px,
                guard.max_scroll_px,
                guard.infinite_scroll_mode,
            )
        };

        let mut bgra_pixels = self.base_frame_bgra.clone();
        let fw = self.viewport.frame_width as usize;
        let panel = self.viewport.panel_rect;
        let pw = panel.width as usize;
        let panel_row_bytes = pw
            .checked_mul(4)
            .ok_or_else(|| CaptureError::CaptureFailed("panel row bytes overflow".to_owned()))?;

        if infinite_scroll_mode {
            for vy in 0..panel.height {
                let fy = (panel.y + vy) as usize;
                let dst_start = fy
                    .checked_mul(fw)
                    .and_then(|base| base.checked_add(panel.x as usize))
                    .and_then(|px| px.checked_mul(4))
                    .ok_or_else(|| {
                        CaptureError::CaptureFailed("virtual scroll dst offset overflow".to_owned())
                    })?;
                let dst_end = dst_start.checked_add(panel_row_bytes).ok_or_else(|| {
                    CaptureError::CaptureFailed("virtual scroll dst end overflow".to_owned())
                })?;
                let Some(dst_row) = bgra_pixels.get_mut(dst_start..dst_end) else {
                    return Err(CaptureError::CaptureFailed(
                        "virtual scroll destination row out of bounds".to_owned(),
                    ));
                };

                let band = scroll_offset_px.wrapping_add(vy);
                let step_seed = scroll_offset_px.wrapping_mul(37);
                for (dx, px) in dst_row.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                    let b = ((step_seed.wrapping_add(band).wrapping_add(dx as u32)) % 220 + 20) as u8;
                    let g = ((step_seed
                        .wrapping_mul(3)
                        .wrapping_add(band.wrapping_mul(2))
                        .wrapping_add(dx as u32))
                        % 220
                        + 20) as u8;
                    let r = ((step_seed
                        .wrapping_mul(5)
                        .wrapping_add(vy.wrapping_mul(3))
                        .wrapping_add(dx as u32))
                        % 220
                        + 20) as u8;
                    *px = [b, g, r, 255];
                }
            }
        } else {
            let clamped_offset = scroll_offset_px.min(max_scroll_px);
            for vy in 0..panel.height {
                let src_y = clamped_offset.saturating_add(vy) as usize;
                let src_start = src_y
                    .checked_mul(panel_row_bytes)
                    .ok_or_else(|| CaptureError::CaptureFailed("canvas src offset overflow".to_owned()))?;
                let src_end = src_start.checked_add(panel_row_bytes).ok_or_else(|| {
                    CaptureError::CaptureFailed("canvas src end overflow".to_owned())
                })?;
                let Some(src_row) = self.panel_canvas_bgra.get(src_start..src_end) else {
                    return Err(CaptureError::CaptureFailed(
                        "panel canvas row out of bounds".to_owned(),
                    ));
                };

                let fy = (panel.y + vy) as usize;
                let dst_start = fy
                    .checked_mul(fw)
                    .and_then(|base| base.checked_add(panel.x as usize))
                    .and_then(|px| px.checked_mul(4))
                    .ok_or_else(|| {
                        CaptureError::CaptureFailed("frame dst offset overflow".to_owned())
                    })?;
                let dst_end = dst_start.checked_add(panel_row_bytes).ok_or_else(|| {
                    CaptureError::CaptureFailed("frame dst end overflow".to_owned())
                })?;
                let Some(dst_row) = bgra_pixels.get_mut(dst_start..dst_end) else {
                    return Err(CaptureError::CaptureFailed(
                        "frame destination row out of bounds".to_owned(),
                    ));
                };

                dst_row.copy_from_slice(src_row);
            }
        }

        // Paint moving bright scrollbar thumb strictly inside the rightmost 5% of panel_rect.
        let thumb_w = (panel.width / 20).max(2).min(panel.width);
        let thumb_x0 = panel.right().saturating_sub(thumb_w);
        let thumb_h = (panel.height / 6).clamp(8, panel.height);
        let track_travel = panel.height.saturating_sub(thumb_h);
        let thumb_rel_y = if infinite_scroll_mode {
            if track_travel > 0 {
                scroll_offset_px % track_travel
            } else {
                0
            }
        } else if max_scroll_px > 0 {
            let frac = (scroll_offset_px.min(max_scroll_px) as f32) / (max_scroll_px as f32);
            ((track_travel as f32) * frac).round() as u32
        } else {
            0
        };
        let thumb_y0 = panel.y.saturating_add(thumb_rel_y);
        let thumb_y1 = thumb_y0.saturating_add(thumb_h).min(panel.bottom());

        for y in thumb_y0..thumb_y1 {
            for x in thumb_x0..panel.right() {
                let off = (y as usize)
                    .checked_mul(fw)
                    .and_then(|row| row.checked_add(x as usize))
                    .and_then(|px| px.checked_mul(4));
                if let Some(idx) = off
                    && let Some(px) = bgra_pixels.get_mut(idx..idx + 4)
                {
                    px.copy_from_slice(&[236, 236, 236, 255]);
                }
            }
        }

        Ok(FrameBuffer {
            width: self.viewport.frame_width,
            height: self.viewport.frame_height,
            dpi_scale: self.viewport.dpi_scale,
            captured_at_ms: self.clock.now_ms(),
            bgra_pixels,
        })
    }
}

/// Offline [`InputDriver`] wrapping [`RecordingInputDriver`] and coupling normalized cursor
/// positioning + mouse-wheel notches to a [`VirtualScrollHandle`] (`D-13`).
pub struct VirtualScrollInputDriver {
    inner: RecordingInputDriver,
    scroll: VirtualScrollHandle,
}

impl VirtualScrollInputDriver {
    pub fn new(clock: Arc<VirtualClock>, scroll: VirtualScrollHandle) -> Self {
        Self::from_recorder(RecordingInputDriver::new(clock), scroll)
    }

    pub fn from_recorder(inner: RecordingInputDriver, scroll: VirtualScrollHandle) -> Self {
        Self { inner, scroll }
    }

    pub fn recorder_handle(&self) -> RecorderHandle {
        self.inner.handle()
    }

    pub fn scroll_handle(&self) -> VirtualScrollHandle {
        self.scroll.clone()
    }
}

impl InputDriver for VirtualScrollInputDriver {
    fn key_down(&mut self, key: LogicalKey) -> Result<(), InputError> {
        self.inner.key_down(key)
    }

    fn key_up(&mut self, key: LogicalKey) -> Result<(), InputError> {
        self.inner.key_up(key)
    }

    fn mouse_move_normalized(&mut self, x_norm: f32, y_norm: f32) -> Result<(), InputError> {
        self.inner.mouse_move_normalized(x_norm, y_norm)?;
        let mut guard = self.scroll.state.lock().unwrap_or_else(|p| p.into_inner());
        guard.cursor_norm = Some((x_norm, y_norm));
        Ok(())
    }

    fn mouse_move_relative(&mut self, dx: i32, dy: i32) -> Result<(), InputError> {
        self.inner.mouse_move_relative(dx, dy)
    }

    fn mouse_down(&mut self, button: MouseButton) -> Result<(), InputError> {
        self.inner.mouse_down(button)
    }

    fn mouse_up(&mut self, button: MouseButton) -> Result<(), InputError> {
        self.inner.mouse_up(button)
    }

    fn mouse_scroll(&mut self, delta_notches: i32) -> Result<(), InputError> {
        self.inner.mouse_scroll(delta_notches)?;
        let mut guard = self.scroll.state.lock().unwrap_or_else(|p| p.into_inner());
        if guard.require_cursor_in_panel {
            let inside = guard.cursor_norm.is_some_and(|(x_norm, y_norm)| {
                let px = x_norm * (guard.frame_width as f32);
                let py = y_norm * (guard.frame_height as f32);
                let rect = guard.panel_rect;
                px >= (rect.x as f32)
                    && px < (rect.right() as f32)
                    && py >= (rect.y as f32)
                    && py < (rect.bottom() as f32)
            });
            if !inside {
                guard.scroll_events_ignored_outside_panel =
                    guard.scroll_events_ignored_outside_panel.saturating_add(1);
                return Ok(());
            }
        }

        let delta_px = delta_notches
            .unsigned_abs()
            .saturating_mul(guard.px_per_notch);
        if delta_notches < 0 {
            let next = guard.scroll_offset_px.saturating_add(delta_px);
            guard.scroll_offset_px = if guard.infinite_scroll_mode {
                next
            } else {
                next.min(guard.max_scroll_px)
            };
        } else if delta_notches > 0 {
            guard.scroll_offset_px = guard.scroll_offset_px.saturating_sub(delta_px);
        }
        guard.scroll_events_applied = guard.scroll_events_applied.saturating_add(1);
        Ok(())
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

fn build_runner_from_parts(
    clock: Arc<VirtualClock>,
    driver: RecordingInputDriver,
    window_manager: MockWindowManager,
    config: AppConfig,
) -> Result<DryRunEngine, EngineError> {
    let capture = SyntheticCapture::new(Arc::clone(&clock));
    let input = SafeInputController::new(driver, clock);
    EngineRunner::new(
        input,
        capture,
        window_manager,
        StubVisionPipeline::new(),
        StubGatherStrategy::new(),
        config,
        RunMode::DryRun,
    )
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
    let window_manager = MockWindowManager::new();
    let window = window_manager.handle();
    let runner = build_runner_from_parts(Arc::clone(&clock), driver, window_manager, config)?;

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
    config: AppConfig,
    seed: u64,
    duration_ms: Option<u64>,
) -> Result<ScenarioReport, SimError> {
    if let Some(requested_ms) = duration_ms
        && (requested_ms == 0 || requested_ms > MAX_SIM_DURATION_MS)
    {
        return Err(SimError::InvalidDuration {
            requested_ms,
            max_ms: MAX_SIM_DURATION_MS,
        });
    }

    if scenario == SimScenario::ChaosSoak {
        let soak_report = run_chaos_soak(SoakConfig {
            seed,
            duration_ms: duration_ms.unwrap_or(60_000),
            config,
            ..SoakConfig::default()
        })?;
        return Ok(ScenarioReport {
            scenario,
            seed: soak_report.seed,
            final_lifecycle: LifecycleState::Idle,
            final_virtual_ms: soak_report.final_virtual_ms,
            tick_count: soak_report.tick_count,
            total_events: soak_report.total_events,
            final_held_keys: soak_report.final_held_keys,
            peak_held_keys: soak_report.peak_held_keys,
            trace_sha256: soak_report.trace_sha256,
            timeline: Vec::new(),
        });
    }

    let mut bundle = build_dry_run_runner(config)?;
    bundle.runner.start()?;

    match scenario {
        SimScenario::QuickGather => {
            for _ in 0..10 {
                bundle.runner.tick()?;
            }
            bundle.runner.stop();
        }
        SimScenario::PauseResume => {
            bundle.clock.schedule_fault(300, FaultKind::Pause);
            for _ in 0..20 {
                bundle.runner.tick()?;
                if bundle.runner.lifecycle() == LifecycleState::Paused {
                    break;
                }
            }
            bundle.clock.advance_ms(250);
            bundle.runner.resume()?;
            for _ in 0..3 {
                bundle.runner.tick()?;
            }
            bundle.runner.stop();
        }
        SimScenario::FocusLoss => {
            bundle.clock.schedule_fault(500, FaultKind::FocusLost);
            for _ in 0..20 {
                let report = bundle.runner.tick()?;
                if bundle.runner.lifecycle() == LifecycleState::Paused
                    || report.step_outcome == StepOutcome::Interrupted(SignalState::FocusLost)
                {
                    break;
                }
            }
            bundle.window.set_foreground(false);
            let _ = bundle.runner.tick()?;
            bundle.window.set_foreground(true);
            if bundle.runner.lifecycle() == LifecycleState::Paused {
                bundle.runner.resume()?;
            }
            for _ in 0..2 {
                bundle.runner.tick()?;
            }
            bundle.runner.stop();
        }
        SimScenario::MidHoldStop => {
            bundle.clock.schedule_fault(120, FaultKind::Stop);
            for _ in 0..20 {
                bundle.runner.tick()?;
                if bundle.runner.lifecycle() == LifecycleState::Idle {
                    break;
                }
            }
            let _ = bundle.runner.tick()?;
        }
        SimScenario::ChaosSoak => unreachable!(),
    }

    let snapshot = bundle.runner.snapshot();
    Ok(ScenarioReport {
        scenario,
        seed,
        final_lifecycle: snapshot.lifecycle,
        final_virtual_ms: snapshot.virtual_ms,
        tick_count: snapshot.tick_count,
        total_events: bundle.recorder.total_events(),
        final_held_keys: bundle.recorder.held_count(),
        peak_held_keys: bundle.recorder.peak_held_count(),
        trace_sha256: bundle.recorder.trace_sha256(),
        timeline: bundle.recorder.events(),
    })
}

fn next_chaos_fault_kind(
    rng: &mut ChaCha8Rng,
    bag: &mut [FaultKind; 4],
    cursor: &mut usize,
) -> FaultKind {
    if *cursor >= bag.len() {
        // Deterministic Fisher-Yates shuffle guaranteeing balanced coverage of all 4 fault classes.
        for i in (1..bag.len()).rev() {
            let j = rng.random_range(0..=i);
            bag.swap(i, j);
        }
        *cursor = 0;
    }
    let kind = bag[*cursor];
    *cursor += 1;
    kind
}

fn schedule_next_chaos_fault(
    clock: &VirtualClock,
    rng: &mut ChaCha8Rng,
    min_interval_ms: u64,
    max_interval_ms: u64,
    bag: &mut [FaultKind; 4],
    cursor: &mut usize,
) {
    let interval = rng.random_range(min_interval_ms..=max_interval_ms);
    let mid_hold_offset = rng.random_range(1u64..=190);
    let trigger_at = clock
        .now_ms()
        .saturating_add(interval)
        .saturating_add(mid_hold_offset);
    let kind = next_chaos_fault_kind(rng, bag, cursor);
    clock.schedule_fault(trigger_at, kind);
}

/// Executes a seeded deterministic chaos soak across the configured virtual-clock duration.
pub fn run_chaos_soak(soak: SoakConfig) -> Result<SoakReport, SimError> {
    if soak.duration_ms == 0 || soak.duration_ms > MAX_SIM_DURATION_MS {
        return Err(SimError::InvalidDuration {
            requested_ms: soak.duration_ms,
            max_ms: MAX_SIM_DURATION_MS,
        });
    }
    if soak.max_ticks == 0 || soak.max_ticks > MAX_SIM_TICKS {
        return Err(SimError::InvalidMaxTicks {
            requested: soak.max_ticks,
            max_ticks: MAX_SIM_TICKS,
        });
    }

    let min_interval = soak.fault_interval_min_ms.max(1);
    let max_interval = soak.fault_interval_max_ms.max(min_interval);

    let mut rng = ChaCha8Rng::seed_from_u64(soak.seed);
    let clock = Arc::new(VirtualClock::new(0));
    let initial_driver = RecordingInputDriver::new_streaming(Arc::clone(&clock));
    let recorder = initial_driver.handle();
    let initial_wm = MockWindowManager::new();
    let window = initial_wm.handle();

    let mut runner = build_runner_from_parts(
        Arc::clone(&clock),
        initial_driver,
        initial_wm,
        soak.config.clone(),
    )?;
    runner.start()?;

    let mut fault_bag = [
        FaultKind::Stop,
        FaultKind::Pause,
        FaultKind::FocusLost,
        FaultKind::SimulatedPanic,
    ];
    let mut bag_cursor = fault_bag.len(); // trigger deterministic shuffle on first draw
    schedule_next_chaos_fault(
        &clock,
        &mut rng,
        min_interval,
        max_interval,
        &mut fault_bag,
        &mut bag_cursor,
    );

    let mut total_ticks: u64 = 0;
    let mut fault_counts = FaultCounts::default();

    while clock.now_ms() < soak.duration_ms && total_ticks < soak.max_ticks {
        let tick_attempt = panic::catch_unwind(AssertUnwindSafe(move || {
            let result = runner.tick();
            (runner, result)
        }));
        total_ticks = total_ticks.saturating_add(1);

        match tick_attempt {
            Err(_panic_payload) => {
                // `runner` was owned by the unwinding closure, so `SafeInputController::drop()`
                // has already executed during the stack unwind.
                fault_counts.simulated_panic = fault_counts.simulated_panic.saturating_add(1);
                let held_after_panic = recorder.held_count();
                if held_after_panic != 0 {
                    return Err(SimError::SoakInvariantViolation {
                        seed: soak.seed,
                        virtual_ms: clock.now_ms(),
                        detail: format!(
                            "held_count={held_after_panic} remained non-zero after caught SimulatedPanic unwind"
                        ),
                    });
                }

                clock.clear_faults();
                clock.advance_ms(50);
                let fresh_driver =
                    RecordingInputDriver::from_handle(Arc::clone(&clock), recorder.clone());
                let fresh_wm = MockWindowManager::from_handle(window.clone());
                runner = build_runner_from_parts(
                    Arc::clone(&clock),
                    fresh_driver,
                    fresh_wm,
                    soak.config.clone(),
                )?;
                runner.start()?;
                schedule_next_chaos_fault(
                    &clock,
                    &mut rng,
                    min_interval,
                    max_interval,
                    &mut fault_bag,
                    &mut bag_cursor,
                );
            }
            Ok((returned_runner, Err(engine_err))) => {
                let _ = returned_runner;
                return Err(SimError::Engine(engine_err));
            }
            Ok((returned_runner, Ok(report))) => {
                runner = returned_runner;
                if let StepOutcome::Interrupted(state) = report.step_outcome {
                    let held_now = recorder.held_count();
                    if held_now != 0 || report.snapshot.held_key_count != 0 {
                        return Err(SimError::SoakInvariantViolation {
                            seed: soak.seed,
                            virtual_ms: clock.now_ms(),
                            detail: format!(
                                "held_count={held_now}, snapshot.held_key_count={} after {state:?} interruption",
                                report.snapshot.held_key_count
                            ),
                        });
                    }

                    match state {
                        SignalState::Stopped => {
                            fault_counts.stop = fault_counts.stop.saturating_add(1);
                            clock.advance_ms(100);
                            if runner.lifecycle() != LifecycleState::Idle {
                                return Err(SimError::SoakInvariantViolation {
                                    seed: soak.seed,
                                    virtual_ms: clock.now_ms(),
                                    detail: format!(
                                        "expected LifecycleState::Idle after Stop, got {:?}",
                                        runner.lifecycle()
                                    ),
                                });
                            }
                            runner.start()?;
                            schedule_next_chaos_fault(
                                &clock,
                                &mut rng,
                                min_interval,
                                max_interval,
                                &mut fault_bag,
                                &mut bag_cursor,
                            );
                        }
                        SignalState::Paused => {
                            fault_counts.pause = fault_counts.pause.saturating_add(1);
                            clock.advance_ms(150);
                            if runner.lifecycle() == LifecycleState::Paused {
                                runner.resume()?;
                            }
                            schedule_next_chaos_fault(
                                &clock,
                                &mut rng,
                                min_interval,
                                max_interval,
                                &mut fault_bag,
                                &mut bag_cursor,
                            );
                        }
                        SignalState::FocusLost => {
                            fault_counts.focus_loss = fault_counts.focus_loss.saturating_add(1);
                            window.set_foreground(false);
                            let events_before = recorder.total_events();
                            let _ = runner.tick()?;
                            if recorder.total_events() != events_before
                                || recorder.held_count() != 0
                            {
                                return Err(SimError::SoakInvariantViolation {
                                    seed: soak.seed,
                                    virtual_ms: clock.now_ms(),
                                    detail: format!(
                                        "input leaked during unfocused tick (events {} -> {}, held={})",
                                        events_before,
                                        recorder.total_events(),
                                        recorder.held_count()
                                    ),
                                });
                            }
                            window.set_foreground(true);
                            clock.advance_ms(100);
                            if runner.lifecycle() == LifecycleState::Paused {
                                runner.resume()?;
                            }
                            schedule_next_chaos_fault(
                                &clock,
                                &mut rng,
                                min_interval,
                                max_interval,
                                &mut fault_bag,
                                &mut bag_cursor,
                            );
                        }
                        SignalState::Running => {}
                    }
                }
            }
        }
    }

    let _ = runner.stop();
    let final_held_keys = recorder.held_count();
    if final_held_keys != 0 {
        return Err(SimError::SoakInvariantViolation {
            seed: soak.seed,
            virtual_ms: clock.now_ms(),
            detail: format!("held_count={final_held_keys} remained after final stop"),
        });
    }

    Ok(SoakReport {
        seed: soak.seed,
        target_duration_ms: soak.duration_ms,
        final_virtual_ms: clock.now_ms(),
        tick_count: total_ticks,
        total_events: recorder.total_events(),
        final_held_keys,
        peak_held_keys: recorder.peak_held_count(),
        stuck_key_violations: 0,
        fault_counts,
        trace_sha256: recorder.trace_sha256(),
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
            let first = run_named_scenario(scenario, AppConfig::default(), DEFAULT_SOAK_SEED, None)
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
