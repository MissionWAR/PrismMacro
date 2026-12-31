//! Hexagonal Quest Log scroll coordinator driving [`SafeInputController`] and [`ScreenCapture`]
//! into pure `prism-vision::QuestLogStitcher` (`D-13`, `VISN-03`, `PROHIB-04`).

use std::time::Duration;

use prism_ports::{
    CaptureError, Clock, FrameBuffer, InputDriver, InputError, RunSignal, ScreenCapture,
    SignalState, WindowId,
};
use prism_vision::{
    HudAnchors, ParsedQuestLog, QuestLogStitcher, RoiId, TextRecognizer, ViewportMapper,
    VisionError, VisionProfile, validate_frame_buffer,
};
use thiserror::Error;

use crate::input::{SafeInputController, StepOutcome};

/// Default maximum downward scroll steps per Quest Log scan.
pub const DEFAULT_MAX_SCROLL_STEPS: usize = 20;

/// Hard upper ceiling on downward scroll steps preventing infinite scroll DoS (`T-02-18`).
pub const HARD_MAX_SCROLL_STEPS: usize = 64;

/// Default maximum upward scroll steps during optional reset-to-top pre-pass.
pub const DEFAULT_RESET_TOP_SCROLL_STEPS: usize = 6;

/// Hard upper ceiling on reset-to-top scroll steps (`T-02-18`).
pub const HARD_MAX_RESET_TOP_STEPS: usize = 32;

/// Default negative mouse-wheel notches per downward scroll step.
pub const DEFAULT_SCROLL_NOTCHES_PER_STEP: i32 = -4;

/// Default positive mouse-wheel notches per upward reset-to-top scroll step.
pub const DEFAULT_RESET_TOP_NOTCHES_PER_STEP: i32 = 8;

/// Default settle delay in milliseconds after cursor hover or scroll steps.
pub const DEFAULT_SCROLL_SETTLE_MS: u64 = 120;

/// Hard upper ceiling on settle delay in milliseconds (`T-02-18`).
pub const MAX_SCROLL_SETTLE_MS: u64 = 2_000;

/// Default consecutive identical panel frames required to declare a bottom plateau.
pub const DEFAULT_PLATEAU_CONSECUTIVE_FRAMES: usize = 2;

/// Typed domain errors returned by [`QuestLogScanner::scan`].
#[derive(Debug, Error)]
pub enum QuestScanError {
    /// Screen capture adapter error.
    #[error("screen capture error: {0}")]
    Capture(#[from] CaptureError),
    /// Pure vision frame validation, stitching, or OCR error.
    #[error("vision error: {0}")]
    Vision(#[from] VisionError),
    /// Safe input controller synthesis or validation error.
    #[error("input controller error: {0}")]
    Input(#[from] InputError),
}

impl QuestScanError {
    /// Returns a sanitized, path-free diagnostic detail string safe for IPC/logging.
    pub fn sanitized_detail(&self) -> String {
        match self {
            Self::Capture(err) => match err {
                CaptureError::WindowNotFound => "capture=window_not_found".to_owned(),
                CaptureError::CaptureFailed(_) => "capture=capture_failed".to_owned(),
                CaptureError::Unsupported(_) => "capture=unsupported".to_owned(),
            },
            Self::Vision(err) => match err {
                VisionError::InvalidFrameDimensions { width, height } => {
                    format!("vision=invalid_frame_dimensions width={width} height={height}")
                }
                VisionError::InvalidPixelBufferLen { expected, actual } => {
                    format!("vision=invalid_pixel_buffer_len expected={expected} actual={actual}")
                }
                VisionError::InvalidDpiScale { reason } => {
                    format!("vision=invalid_dpi_scale detail={reason}")
                }
                VisionError::InvalidProfile(detail) => {
                    format!("vision=invalid_profile detail={detail}")
                }
                VisionError::InvalidDictionary(detail) => {
                    format!("vision=invalid_dictionary detail={detail}")
                }
                VisionError::ModelIntegrityMismatch => {
                    "vision=model_integrity_mismatch".to_owned()
                }
                VisionError::ModelLoadFailed(detail) => {
                    format!("vision=model_load_failed detail={detail}")
                }
                VisionError::OcrFailed(detail) => format!("vision=ocr_failed detail={detail}"),
            },
            Self::Input(err) => match err {
                InputError::DeviceBusy => "input=device_busy".to_owned(),
                InputError::InvalidCoordinate(_) => "input=invalid_coordinate".to_owned(),
                InputError::SynthesisFailed(_) => "input=synthesis_failed".to_owned(),
                InputError::Unsupported(_) => "input=unsupported".to_owned(),
            },
        }
    }
}

fn canonicalize_unit_f32(value: f32) -> f32 {
    let clamped = value.clamp(0.0, 1.0);
    if clamped == 0.0 { 0.0 } else { clamped }
}

fn sanitize_cursor_override(override_norm: Option<(f32, f32)>) -> Option<(f32, f32)> {
    let (x, y) = override_norm?;
    if x.is_finite() && y.is_finite() && (0.0..=1.0).contains(&x) && (0.0..=1.0).contains(&y) {
        Some((canonicalize_unit_f32(x), canonicalize_unit_f32(y)))
    } else {
        None
    }
}

/// Bounded configuration for [`QuestLogScanner`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QuestScanConfig {
    pub max_scroll_steps: usize,
    pub scroll_notches_per_step: i32,
    pub reset_to_top_steps: usize,
    pub reset_top_notches_per_step: i32,
    pub settle_delay: Duration,
    pub plateau_consecutive_frames: usize,
    pub cursor_override_norm: Option<(f32, f32)>,
}

impl Default for QuestScanConfig {
    fn default() -> Self {
        Self {
            max_scroll_steps: DEFAULT_MAX_SCROLL_STEPS,
            scroll_notches_per_step: DEFAULT_SCROLL_NOTCHES_PER_STEP,
            reset_to_top_steps: DEFAULT_RESET_TOP_SCROLL_STEPS,
            reset_top_notches_per_step: DEFAULT_RESET_TOP_NOTCHES_PER_STEP,
            settle_delay: Duration::from_millis(DEFAULT_SCROLL_SETTLE_MS),
            plateau_consecutive_frames: DEFAULT_PLATEAU_CONSECUTIVE_FRAMES,
            cursor_override_norm: None,
        }
    }
}

impl QuestScanConfig {
    /// Clamps all scroll, reset, settle, plateau, and cursor fields into safe bounds (`T-02-18`).
    pub fn sanitized(self) -> Self {
        let scroll_notches_per_step = if self.scroll_notches_per_step == 0 {
            DEFAULT_SCROLL_NOTCHES_PER_STEP
        } else {
            -(self.scroll_notches_per_step.saturating_abs().clamp(1, 24))
        };

        let reset_top_notches_per_step = if self.reset_top_notches_per_step == 0 {
            DEFAULT_RESET_TOP_NOTCHES_PER_STEP
        } else {
            self.reset_top_notches_per_step
                .saturating_abs()
                .clamp(1, 24)
        };

        Self {
            max_scroll_steps: self.max_scroll_steps.clamp(1, HARD_MAX_SCROLL_STEPS),
            scroll_notches_per_step,
            reset_to_top_steps: self.reset_to_top_steps.min(HARD_MAX_RESET_TOP_STEPS),
            reset_top_notches_per_step,
            settle_delay: self
                .settle_delay
                .min(Duration::from_millis(MAX_SCROLL_SETTLE_MS)),
            plateau_consecutive_frames: self.plateau_consecutive_frames.clamp(2, 8),
            cursor_override_norm: sanitize_cursor_override(self.cursor_override_norm),
        }
    }
}

/// Telemetry and lossless [`ParsedQuestLog`] produced by a completed Quest Log scan.
#[derive(Debug, Clone, PartialEq)]
pub struct QuestScanReport {
    pub quest_log: ParsedQuestLog,
    pub scroll_steps_executed: usize,
    pub reset_steps_executed: usize,
    pub frames_captured: usize,
    pub plateau_reached: bool,
    pub hit_max_scroll_steps: bool,
    pub hover_cursor_norm: (f32, f32),
}

/// Outcome of executing [`QuestLogScanner::scan`].
#[derive(Debug, Clone, PartialEq)]
pub enum QuestScanOutcome {
    /// Scan ran to bottom plateau or `max_scroll_steps` ceiling and returned parsed quests.
    Completed(QuestScanReport),
    /// Scan halted immediately on a [`RunSignal`] interruption with all held inputs released.
    Interrupted(SignalState),
}

/// Thin Hexagonal coordinator that hovers the Quest Panel, drives bounded scrolls strictly
/// through [`SafeInputController`], captures frames via [`ScreenCapture`], and delegates
/// plateau checks and strip stitching + OCR to pure `prism-vision::QuestLogStitcher` (`D-13`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QuestLogScanner {
    config: QuestScanConfig,
}

impl Default for QuestLogScanner {
    fn default() -> Self {
        Self::new(QuestScanConfig::default())
    }
}

impl QuestLogScanner {
    /// Creates a new [`QuestLogScanner`], sanitizing all config bounds immediately (`T-02-18`).
    pub fn new(config: QuestScanConfig) -> Self {
        Self {
            config: config.sanitized(),
        }
    }

    /// Returns the active sanitized [`QuestScanConfig`].
    pub fn config(&self) -> QuestScanConfig {
        self.config
    }

    /// Resolves a normalized `(0.0..=1.0, 0.0..=1.0)` hover coordinate centered in the
    /// non-scrollbar interior of `RoiId::QuestPanel` (or returns a valid `override_norm`).
    pub fn compute_panel_hover_point(
        frame: &FrameBuffer,
        profile: &VisionProfile,
        anchors: &HudAnchors,
        override_norm: Option<(f32, f32)>,
    ) -> (f32, f32) {
        if let Some(valid) = sanitize_cursor_override(override_norm) {
            return valid;
        }

        let rect = ViewportMapper::new(profile)
            .resolve_roi(frame, anchors, RoiId::QuestPanel)
            .clamp_to(frame.width, frame.height);

        let raw_margin = profile.thresholds.quest_log.scrollbar_margin_frac;
        let margin = if raw_margin.is_finite() {
            raw_margin.clamp(0.0, 0.40)
        } else {
            0.09
        };

        let trim_px = ((rect.width as f32) * margin).round() as u32;
        let usable_w = rect.width.saturating_sub(trim_px).max(1);

        let cx = (rect.x as f32) + (usable_w as f32) * 0.5;
        let cy = (rect.y as f32) + (rect.height as f32) * 0.5;

        let fw = frame.width.max(1) as f32;
        let fh = frame.height.max(1) as f32;
        (canonicalize_unit_f32(cx / fw), canonicalize_unit_f32(cy / fh))
    }

    /// Executes a bounded, interruptible Quest Log scroll-and-stitch scan across the Hexagonal
    /// boundary (`D-13`, `PROHIB-04`, `T-02-18`, `T-02-19`).
    pub fn scan<I, C, S, R>(
        &self,
        input: &mut SafeInputController<I, C>,
        capture: &S,
        window: WindowId,
        anchors: &HudAnchors,
        stitcher: &QuestLogStitcher<R>,
        signal: &RunSignal,
    ) -> Result<QuestScanOutcome, QuestScanError>
    where
        I: InputDriver,
        C: Clock,
        S: ScreenCapture,
        R: TextRecognizer,
    {
        let cfg = self.config.sanitized();

        // Step A: Pre-flight interruption check + initial probe capture.
        if let Some(state) = check_interrupted(input, signal) {
            return Ok(QuestScanOutcome::Interrupted(state));
        }

        let probe_frame = capture_and_validate(input, capture, window)?;
        let mut frames_captured = 1usize;

        // Step B: Position cursor inside Quest Panel non-scrollbar interior & settle.
        let hover_cursor_norm = Self::compute_panel_hover_point(
            &probe_frame,
            stitcher.profile(),
            anchors,
            cfg.cursor_override_norm,
        );
        match input.move_mouse_normalized(hover_cursor_norm.0, hover_cursor_norm.1, signal) {
            Ok(StepOutcome::Completed) => {}
            Ok(StepOutcome::Interrupted(state)) => {
                return Ok(QuestScanOutcome::Interrupted(state));
            }
            Err(err) => {
                input.release_all_held();
                return Err(QuestScanError::Input(err));
            }
        }
        if let StepOutcome::Interrupted(state) = input.wait(cfg.settle_delay, signal) {
            return Ok(QuestScanOutcome::Interrupted(state));
        }

        // Step C: Optional bounded reset-to-top pre-pass.
        let mut top_frame = probe_frame;
        let mut reset_steps_executed = 0usize;
        for _ in 0..cfg.reset_to_top_steps {
            if let Some(state) = check_interrupted(input, signal) {
                return Ok(QuestScanOutcome::Interrupted(state));
            }
            match input.scroll_mouse(cfg.reset_top_notches_per_step, signal) {
                Ok(StepOutcome::Completed) => {}
                Ok(StepOutcome::Interrupted(state)) => {
                    return Ok(QuestScanOutcome::Interrupted(state));
                }
                Err(err) => {
                    input.release_all_held();
                    return Err(QuestScanError::Input(err));
                }
            }
            if let StepOutcome::Interrupted(state) = input.wait(cfg.settle_delay, signal) {
                return Ok(QuestScanOutcome::Interrupted(state));
            }
            if let Some(state) = check_interrupted(input, signal) {
                return Ok(QuestScanOutcome::Interrupted(state));
            }

            let next_top = capture_and_validate(input, capture, window)?;
            frames_captured = frames_captured.saturating_add(1);
            reset_steps_executed = reset_steps_executed.saturating_add(1);

            let is_same = match stitcher.is_bottom_plateau(&top_frame, &next_top, anchors) {
                Ok(same) => same,
                Err(err) => {
                    input.release_all_held();
                    return Err(QuestScanError::Vision(err));
                }
            };
            top_frame = next_top;
            if is_same {
                break;
            }
        }

        // Step D: Bounded downward scroll-and-capture loop.
        let stitcher_step_cap = stitcher.config().max_frames.saturating_sub(1).max(1);
        let effective_max_steps = cfg.max_scroll_steps.min(stitcher_step_cap);

        let mut frames = Vec::with_capacity(effective_max_steps.saturating_add(1));
        frames.push(top_frame);

        let mut unchanged_run_len = 1usize;
        let mut scroll_steps_executed = 0usize;
        let mut plateau_reached = false;

        while scroll_steps_executed < effective_max_steps {
            if let Some(state) = check_interrupted(input, signal) {
                return Ok(QuestScanOutcome::Interrupted(state));
            }
            match input.scroll_mouse(cfg.scroll_notches_per_step, signal) {
                Ok(StepOutcome::Completed) => {}
                Ok(StepOutcome::Interrupted(state)) => {
                    return Ok(QuestScanOutcome::Interrupted(state));
                }
                Err(err) => {
                    input.release_all_held();
                    return Err(QuestScanError::Input(err));
                }
            }
            if let StepOutcome::Interrupted(state) = input.wait(cfg.settle_delay, signal) {
                return Ok(QuestScanOutcome::Interrupted(state));
            }
            if let Some(state) = check_interrupted(input, signal) {
                return Ok(QuestScanOutcome::Interrupted(state));
            }

            let next_frame = match capture.capture_client_frame(window) {
                Ok(frame) => frame,
                Err(err) => {
                    input.release_all_held();
                    return Err(QuestScanError::Capture(err));
                }
            };
            frames_captured = frames_captured.saturating_add(1);
            scroll_steps_executed = scroll_steps_executed.saturating_add(1);

            let is_same = match frames.last() {
                Some(prev_frame) => match stitcher.is_bottom_plateau(prev_frame, &next_frame, anchors)
                {
                    Ok(same) => same,
                    Err(err) => {
                        input.release_all_held();
                        return Err(QuestScanError::Vision(err));
                    }
                },
                None => false,
            };

            frames.push(next_frame);

            if is_same {
                unchanged_run_len = unchanged_run_len.saturating_add(1);
                if unchanged_run_len >= cfg.plateau_consecutive_frames {
                    plateau_reached = true;
                    break;
                }
            } else {
                unchanged_run_len = 1;
            }
        }

        // Step E: Final interruption gate before invoking OCR + pure strip stitching.
        if let Some(state) = check_interrupted(input, signal) {
            return Ok(QuestScanOutcome::Interrupted(state));
        }

        let quest_log = match stitcher.stitch_and_parse_frames(&frames, anchors) {
            Ok(log) => log,
            Err(err) => {
                input.release_all_held();
                return Err(QuestScanError::Vision(err));
            }
        };

        Ok(QuestScanOutcome::Completed(QuestScanReport {
            quest_log,
            scroll_steps_executed,
            reset_steps_executed,
            frames_captured,
            plateau_reached,
            hit_max_scroll_steps: !plateau_reached && scroll_steps_executed >= effective_max_steps,
            hover_cursor_norm,
        }))
    }
}

fn check_interrupted<I: InputDriver, C: Clock>(
    input: &mut SafeInputController<I, C>,
    signal: &RunSignal,
) -> Option<SignalState> {
    let state = signal.interrupted_state()?;
    input.release_all_held();
    Some(state)
}

fn capture_and_validate<I: InputDriver, C: Clock, S: ScreenCapture>(
    input: &mut SafeInputController<I, C>,
    capture: &S,
    window: WindowId,
) -> Result<FrameBuffer, QuestScanError> {
    let frame = match capture.capture_client_frame(window) {
        Ok(frame) => frame,
        Err(err) => {
            input.release_all_held();
            return Err(QuestScanError::Capture(err));
        }
    };
    if let Err(err) = validate_frame_buffer(&frame) {
        input.release_all_held();
        return Err(QuestScanError::Vision(err));
    }
    Ok(frame)
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use prism_ports::{
        CaptureError, Clock, FrameBuffer, InputDriver, InputError, LogicalKey, MouseButton,
        RunSignal, ScreenCapture, SignalState, WaitOutcome, WindowId,
    };
    use prism_vision::{
        HudAnchors, PixelRect, QuestLogStitcher, RecognizedLine, RoiId, StubTextRecognizer,
        ViewportMapper, VisionProfile,
    };

    use super::*;

    #[derive(Debug, Clone, PartialEq, Eq)]
    enum MockAction {
        KeyDown(LogicalKey),
        KeyUp(LogicalKey),
        MouseDown(MouseButton),
        MouseUp(MouseButton),
        MouseMoveNorm(i32, i32),
        MouseScroll(i32),
    }

    #[derive(Default)]
    struct MockInputState {
        actions: Vec<MockAction>,
        fail_next_scroll: bool,
        fail_next_move: bool,
        interrupt_on_scroll_num: Option<(usize, SignalState)>,
        scroll_count: usize,
    }

    struct LocalMockInput {
        state: Arc<Mutex<MockInputState>>,
        signal: Option<Arc<RunSignal>>,
    }

    impl LocalMockInput {
        fn new(signal: Option<Arc<RunSignal>>) -> (Self, Arc<Mutex<MockInputState>>) {
            let state = Arc::new(Mutex::new(MockInputState::default()));
            (
                Self {
                    state: Arc::clone(&state),
                    signal,
                },
                state,
            )
        }
    }

    impl InputDriver for LocalMockInput {
        fn key_down(&mut self, key: LogicalKey) -> Result<(), InputError> {
            self.state.lock().unwrap().actions.push(MockAction::KeyDown(key));
            Ok(())
        }

        fn key_up(&mut self, key: LogicalKey) -> Result<(), InputError> {
            self.state.lock().unwrap().actions.push(MockAction::KeyUp(key));
            Ok(())
        }

        fn mouse_move_normalized(&mut self, x_norm: f32, y_norm: f32) -> Result<(), InputError> {
            let mut guard = self.state.lock().unwrap();
            if guard.fail_next_move {
                guard.fail_next_move = false;
                return Err(InputError::DeviceBusy);
            }
            guard.actions.push(MockAction::MouseMoveNorm(
                (x_norm * 1000.0).round() as i32,
                (y_norm * 1000.0).round() as i32,
            ));
            Ok(())
        }

        fn mouse_move_relative(&mut self, _dx: i32, _dy: i32) -> Result<(), InputError> {
            Ok(())
        }

        fn mouse_down(&mut self, button: MouseButton) -> Result<(), InputError> {
            self.state
                .lock()
                .unwrap()
                .actions
                .push(MockAction::MouseDown(button));
            Ok(())
        }

        fn mouse_up(&mut self, button: MouseButton) -> Result<(), InputError> {
            self.state
                .lock()
                .unwrap()
                .actions
                .push(MockAction::MouseUp(button));
            Ok(())
        }

        fn mouse_scroll(&mut self, delta_notches: i32) -> Result<(), InputError> {
            let mut guard = self.state.lock().unwrap();
            if guard.fail_next_scroll {
                guard.fail_next_scroll = false;
                return Err(InputError::DeviceBusy);
            }
            guard.scroll_count += 1;
            let count = guard.scroll_count;
            guard.actions.push(MockAction::MouseScroll(delta_notches));
            if let Some((target_n, next_state)) = guard.interrupt_on_scroll_num
                && count == target_n
                && let Some(sig) = &self.signal
            {
                match next_state {
                    SignalState::Paused => sig.request_pause(),
                    SignalState::Stopped => sig.request_stop(),
                    SignalState::FocusLost => sig.notify_focus_lost(),
                    SignalState::Running => sig.request_run(),
                }
            }
            Ok(())
        }
    }

    struct LocalMockClock {
        now_ms: AtomicU64,
        interrupt_at_ms: Option<(u64, SignalState)>,
    }

    impl LocalMockClock {
        fn new(interrupt_at_ms: Option<(u64, SignalState)>) -> Arc<Self> {
            Arc::new(Self {
                now_ms: AtomicU64::new(0),
                interrupt_at_ms,
            })
        }
    }

    impl Clock for LocalMockClock {
        fn now_ms(&self) -> u64 {
            self.now_ms.load(Ordering::Acquire)
        }

        fn sleep_interruptible(&self, duration: Duration, signal: &RunSignal) -> WaitOutcome {
            if let Some(interrupted) = signal.interrupted_state() {
                return WaitOutcome::from(interrupted);
            }
            let start = self.now_ms();
            let end = start.saturating_add(u64::try_from(duration.as_millis()).unwrap_or(u64::MAX));
            if let Some((fault_ms, state)) = self.interrupt_at_ms
                && fault_ms >= start
                && fault_ms <= end
            {
                self.now_ms.store(fault_ms, Ordering::Release);
                match state {
                    SignalState::Paused => {
                        signal.request_pause();
                        return WaitOutcome::Paused;
                    }
                    SignalState::Stopped => {
                        signal.request_stop();
                        return WaitOutcome::Stopped;
                    }
                    SignalState::FocusLost => {
                        signal.notify_focus_lost();
                        return WaitOutcome::FocusLost;
                    }
                    SignalState::Running => {}
                }
            }
            self.now_ms.store(end, Ordering::Release);
            WaitOutcome::Completed
        }
    }

    enum CaptureMode {
        Constant(FrameBuffer),
        UniquePerFrame { width: u32, height: u32 },
        Failing(CaptureError),
    }

    struct LocalMockCapture {
        mode: CaptureMode,
        calls: AtomicUsize,
    }

    impl LocalMockCapture {
        fn constant(frame: FrameBuffer) -> Self {
            Self {
                mode: CaptureMode::Constant(frame),
                calls: AtomicUsize::new(0),
            }
        }

        fn unique(width: u32, height: u32) -> Self {
            Self {
                mode: CaptureMode::UniquePerFrame { width, height },
                calls: AtomicUsize::new(0),
            }
        }

        fn failing(err: CaptureError) -> Self {
            Self {
                mode: CaptureMode::Failing(err),
                calls: AtomicUsize::new(0),
            }
        }

        fn call_count(&self) -> usize {
            self.calls.load(Ordering::SeqCst)
        }
    }

    impl ScreenCapture for LocalMockCapture {
        fn capture_client_frame(&self, _window: WindowId) -> Result<FrameBuffer, CaptureError> {
            let idx = self.calls.fetch_add(1, Ordering::SeqCst);
            match &self.mode {
                CaptureMode::Constant(frame) => Ok(frame.clone()),
                CaptureMode::UniquePerFrame { width, height } => {
                    let w = *width;
                    let h = *height;
                    let mut bgra = vec![0u8; (w as usize) * (h as usize) * 4];
                    let base = ((idx.wrapping_mul(53)) % 200) as u8;
                    for y in 0..h {
                        for x in 0..w {
                            let off = ((y as usize) * (w as usize) + (x as usize)) * 4;
                            bgra[off] = base.wrapping_add((y % 40) as u8);
                            bgra[off + 1] = base.wrapping_add(((x + y) % 50) as u8);
                            bgra[off + 2] = base.wrapping_add((x % 60) as u8);
                            bgra[off + 3] = 255;
                        }
                    }
                    Ok(FrameBuffer {
                        width: w,
                        height: h,
                        dpi_scale: 1.0,
                        captured_at_ms: (idx as u64) * 100,
                        bgra_pixels: bgra,
                    })
                }
                CaptureMode::Failing(err) => Err(err.clone()),
            }
        }
    }

    fn uniform_frame(width: u32, height: u32, dpi_scale: f32) -> FrameBuffer {
        let mut bgra = vec![0u8; (width as usize) * (height as usize) * 4];
        for px in bgra.as_chunks_mut::<4>().0 {
            *px = [40, 50, 60, 255];
        }
        FrameBuffer {
            width,
            height,
            dpi_scale,
            captured_at_ms: 100,
            bgra_pixels: bgra,
        }
    }

    #[test]
    fn config_sanitization_enforces_hard_dos_ceilings_and_cursor_validation() {
        let clamped_low = QuestScanConfig {
            max_scroll_steps: 0,
            scroll_notches_per_step: 0,
            reset_to_top_steps: 0,
            reset_top_notches_per_step: 0,
            settle_delay: Duration::from_millis(50),
            plateau_consecutive_frames: 0,
            cursor_override_norm: Some((-0.0, 1.0)),
        }
        .sanitized();

        assert_eq!(clamped_low.max_scroll_steps, 1);
        assert_eq!(
            clamped_low.scroll_notches_per_step,
            DEFAULT_SCROLL_NOTCHES_PER_STEP
        );
        assert_eq!(clamped_low.reset_to_top_steps, 0);
        assert_eq!(
            clamped_low.reset_top_notches_per_step,
            DEFAULT_RESET_TOP_NOTCHES_PER_STEP
        );
        assert_eq!(clamped_low.settle_delay, Duration::from_millis(50));
        assert_eq!(clamped_low.plateau_consecutive_frames, 2);
        let (cx, cy) = clamped_low.cursor_override_norm.unwrap();
        assert_eq!(cx.to_bits(), 0.0_f32.to_bits());
        assert_eq!(cy, 1.0);

        let clamped_high = QuestScanConfig {
            max_scroll_steps: 999,
            scroll_notches_per_step: 100,
            reset_to_top_steps: 999,
            reset_top_notches_per_step: -100,
            settle_delay: Duration::from_millis(30_000),
            plateau_consecutive_frames: 50,
            cursor_override_norm: Some((f32::NAN, 0.5)),
        }
        .sanitized();

        assert_eq!(clamped_high.max_scroll_steps, HARD_MAX_SCROLL_STEPS);
        assert_eq!(clamped_high.scroll_notches_per_step, -24);
        assert_eq!(clamped_high.reset_to_top_steps, HARD_MAX_RESET_TOP_STEPS);
        assert_eq!(clamped_high.reset_top_notches_per_step, 24);
        assert_eq!(
            clamped_high.settle_delay,
            Duration::from_millis(MAX_SCROLL_SETTLE_MS)
        );
        assert_eq!(clamped_high.plateau_consecutive_frames, 8);
        assert_eq!(clamped_high.cursor_override_norm, None);

        let out_of_bounds_override = QuestScanConfig {
            cursor_override_norm: Some((1.1, 0.5)),
            ..QuestScanConfig::default()
        }
        .sanitized();
        assert_eq!(out_of_bounds_override.cursor_override_norm, None);

        let scanner = QuestLogScanner::new(QuestScanConfig {
            max_scroll_steps: 500,
            ..QuestScanConfig::default()
        });
        assert_eq!(scanner.config().max_scroll_steps, HARD_MAX_SCROLL_STEPS);
    }

    #[test]
    fn compute_panel_hover_point_excludes_scrollbar_and_honors_anchors_and_overrides() {
        let profile = VisionProfile::embedded_default().unwrap();
        let frame = uniform_frame(1280, 720, 1.25);

        // Anchor-driven hover point excludes rightmost scrollbar_margin_frac strip
        let panel_rect = PixelRect {
            x: 20,
            y: 120,
            width: 300,
            height: 400,
        };
        let anchors = HudAnchors {
            quest_panel: Some(panel_rect),
            ..HudAnchors::default()
        };
        let (hx, hy) =
            QuestLogScanner::compute_panel_hover_point(&frame, &profile, &anchors, None);
        let full_center_x = (panel_rect.x as f32 + panel_rect.width as f32 * 0.5) / 1280.0;
        let expected_cy = (panel_rect.y as f32 + panel_rect.height as f32 * 0.5) / 720.0;
        assert!(
            hx < full_center_x,
            "hover x ({hx}) must shift left of full panel center ({full_center_x}) to avoid scrollbar"
        );
        assert!(hx > (panel_rect.x as f32) / 1280.0);
        assert!((hy - expected_cy).abs() < 0.01);

        // Fallback when anchor is absent matches ViewportMapper proportional ROI interior
        let fallback_rect =
            ViewportMapper::new(&profile).resolve_roi(&frame, &HudAnchors::default(), RoiId::QuestPanel);
        let (fx, fy) = QuestLogScanner::compute_panel_hover_point(
            &frame,
            &profile,
            &HudAnchors::default(),
            None,
        );
        assert!(fx >= (fallback_rect.x as f32) / 1280.0);
        assert!(fx <= (fallback_rect.right() as f32) / 1280.0);
        assert!(fy >= (fallback_rect.y as f32) / 720.0);
        assert!(fy <= (fallback_rect.bottom() as f32) / 720.0);

        // Valid override is honored (with -0.0 canonicalized)
        let (ox, oy) = QuestLogScanner::compute_panel_hover_point(
            &frame,
            &profile,
            &anchors,
            Some((-0.0, 0.42)),
        );
        assert_eq!(ox.to_bits(), 0.0_f32.to_bits());
        assert!((oy - 0.42).abs() < 1e-6);

        // Invalid override falls back cleanly to ROI center
        let (ix, iy) = QuestLogScanner::compute_panel_hover_point(
            &frame,
            &profile,
            &anchors,
            Some((1.5, f32::INFINITY)),
        );
        assert_eq!((ix, iy), (hx, hy));
    }

    #[test]
    fn scan_exits_cleanly_on_already_at_bottom_plateau_and_caps_non_plateauing_panels() {
        // Case A: Single-frame already-at-bottom panel exits on 1st unchanged scroll check
        let frame = uniform_frame(640, 360, 1.0);
        let capture = LocalMockCapture::constant(frame);
        let clock = LocalMockClock::new(None);
        let (driver, driver_state) = LocalMockInput::new(None);
        let mut controller = SafeInputController::new(driver, clock);
        let signal = RunSignal::new();
        let recognizer = StubTextRecognizer::with_lines(vec![RecognizedLine {
            text: "Black Bear".to_owned(),
            rect: PixelRect {
                x: 8,
                y: 8,
                width: 90,
                height: 16,
            },
            confidence: 0.95,
        }]);
        let stitcher = QuestLogStitcher::with_defaults(recognizer).unwrap();
        let scanner = QuestLogScanner::new(QuestScanConfig {
            max_scroll_steps: 10,
            reset_to_top_steps: 0,
            ..QuestScanConfig::default()
        });

        let outcome = scanner
            .scan(
                &mut controller,
                &capture,
                WindowId(1),
                &HudAnchors::default(),
                &stitcher,
                &signal,
            )
            .unwrap();

        let QuestScanOutcome::Completed(report) = outcome else {
            panic!("expected Completed outcome, got {outcome:?}");
        };
        assert!(report.plateau_reached);
        assert!(!report.hit_max_scroll_steps);
        assert_eq!(report.scroll_steps_executed, 1);
        assert_eq!(report.reset_steps_executed, 0);
        assert_eq!(report.frames_captured, 2);
        assert_eq!(stitcher.recognizer().call_count(), 1);
        assert_eq!(controller.held_count(), 0);
        let actions = driver_state.lock().unwrap().actions.clone();
        assert!(matches!(actions.first(), Some(MockAction::MouseMoveNorm(_, _))));
        assert_eq!(
            actions
                .iter()
                .filter(|a| matches!(a, MockAction::MouseScroll(_)))
                .count(),
            1
        );

        // Case B: Non-plateauing unique frames stop cleanly at max_scroll_steps
        let unique_capture = LocalMockCapture::unique(640, 360);
        let clock2 = LocalMockClock::new(None);
        let (driver2, _state2) = LocalMockInput::new(None);
        let mut controller2 = SafeInputController::new(driver2, clock2);
        let stitcher2 = QuestLogStitcher::with_defaults(StubTextRecognizer::new()).unwrap();
        let scanner2 = QuestLogScanner::new(QuestScanConfig {
            max_scroll_steps: 4,
            reset_to_top_steps: 0,
            ..QuestScanConfig::default()
        });

        let outcome2 = scanner2
            .scan(
                &mut controller2,
                &unique_capture,
                WindowId(1),
                &HudAnchors::default(),
                &stitcher2,
                &signal,
            )
            .unwrap();

        let QuestScanOutcome::Completed(report2) = outcome2 else {
            panic!("expected Completed outcome on cap, got {outcome2:?}");
        };
        assert!(!report2.plateau_reached);
        assert!(report2.hit_max_scroll_steps);
        assert_eq!(report2.scroll_steps_executed, 4);
        assert_eq!(report2.frames_captured, 5);
        assert_eq!(unique_capture.call_count(), 5);
    }

    #[test]
    fn scan_handles_pre_and_mid_scroll_interruptions_and_errors_with_zero_stuck_keys() {
        // Case A: Pre-interrupted signal releases held keys LIFO, performs 0 captures, 0 scrolls, 0 OCR
        for expected in [
            SignalState::Stopped,
            SignalState::Paused,
            SignalState::FocusLost,
        ] {
            let signal = RunSignal::new();
            let clock = LocalMockClock::new(None);
            let (driver, driver_state) = LocalMockInput::new(None);
            let mut controller = SafeInputController::new(driver, clock);
            controller.key_down_tracked(LogicalKey::W).unwrap();
            controller.key_down_tracked(LogicalKey::Space).unwrap();
            controller.mouse_down_tracked(MouseButton::Left).unwrap();

            match expected {
                SignalState::Stopped => signal.request_stop(),
                SignalState::Paused => signal.request_pause(),
                SignalState::FocusLost => signal.notify_focus_lost(),
                SignalState::Running => unreachable!(),
            }

            let capture = LocalMockCapture::unique(640, 360);
            let stitcher = QuestLogStitcher::with_defaults(StubTextRecognizer::new()).unwrap();
            let scanner = QuestLogScanner::default();

            let outcome = scanner
                .scan(
                    &mut controller,
                    &capture,
                    WindowId(1),
                    &HudAnchors::default(),
                    &stitcher,
                    &signal,
                )
                .unwrap();

            assert_eq!(outcome, QuestScanOutcome::Interrupted(expected));
            assert_eq!(controller.held_count(), 0);
            assert_eq!(capture.call_count(), 0);
            assert_eq!(stitcher.recognizer().call_count(), 0);
            let actions = driver_state.lock().unwrap().actions.clone();
            assert_eq!(
                actions,
                vec![
                    MockAction::KeyDown(LogicalKey::W),
                    MockAction::KeyDown(LogicalKey::Space),
                    MockAction::MouseDown(MouseButton::Left),
                    MockAction::KeyUp(LogicalKey::Space),
                    MockAction::KeyUp(LogicalKey::W),
                    MockAction::MouseUp(MouseButton::Left),
                ]
            );
        }

        // Case B: Mid-scroll interruption during wait releases held inputs LIFO and skips OCR
        let signal = RunSignal::new();
        let clock = LocalMockClock::new(Some((180, SignalState::Stopped)));
        let (driver, driver_state) = LocalMockInput::new(None);
        let mut controller = SafeInputController::new(driver, clock);
        controller.key_down_tracked(LogicalKey::W).unwrap();
        controller.key_down_tracked(LogicalKey::D).unwrap();
        let capture = LocalMockCapture::unique(640, 360);
        let stitcher = QuestLogStitcher::with_defaults(StubTextRecognizer::new()).unwrap();
        let scanner = QuestLogScanner::new(QuestScanConfig {
            max_scroll_steps: 10,
            reset_to_top_steps: 0,
            settle_delay: Duration::from_millis(120),
            ..QuestScanConfig::default()
        });

        let outcome = scanner
            .scan(
                &mut controller,
                &capture,
                WindowId(1),
                &HudAnchors::default(),
                &stitcher,
                &signal,
            )
            .unwrap();
        assert_eq!(outcome, QuestScanOutcome::Interrupted(SignalState::Stopped));
        assert_eq!(controller.held_count(), 0);
        assert_eq!(stitcher.recognizer().call_count(), 0);
        let actions = driver_state.lock().unwrap().actions.clone();
        assert_eq!(
            actions
                .iter()
                .filter(|a| matches!(a, MockAction::MouseScroll(_)))
                .count(),
            1
        );

        // Case C: Capture error and Input error release all held inputs and emit path-free sanitized_detail
        let signal_ok = RunSignal::new();
        let clock_err = LocalMockClock::new(None);
        let (driver_err, _) = LocalMockInput::new(None);
        let mut controller_err = SafeInputController::new(driver_err, clock_err);
        controller_err.key_down_tracked(LogicalKey::W).unwrap();
        let failing_capture = LocalMockCapture::failing(CaptureError::WindowNotFound);
        let stitcher_err = QuestLogStitcher::with_defaults(StubTextRecognizer::new()).unwrap();
        let scanner_err = QuestLogScanner::default();

        let cap_err = scanner_err
            .scan(
                &mut controller_err,
                &failing_capture,
                WindowId(1),
                &HudAnchors::default(),
                &stitcher_err,
                &signal_ok,
            )
            .unwrap_err();
        assert_eq!(controller_err.held_count(), 0);
        assert_eq!(cap_err.sanitized_detail(), "capture=window_not_found");
        assert!(!cap_err.sanitized_detail().contains('\\'));
        assert!(!cap_err.sanitized_detail().contains('/'));

        let clock_in_err = LocalMockClock::new(None);
        let (driver_in_err, state_in_err) = LocalMockInput::new(None);
        state_in_err.lock().unwrap().fail_next_scroll = true;
        let mut controller_in_err = SafeInputController::new(driver_in_err, clock_in_err);
        controller_in_err.key_down_tracked(LogicalKey::Space).unwrap();
        let ok_capture = LocalMockCapture::unique(640, 360);
        let in_err = scanner_err
            .scan(
                &mut controller_in_err,
                &ok_capture,
                WindowId(1),
                &HudAnchors::default(),
                &stitcher_err,
                &signal_ok,
            )
            .unwrap_err();
        assert_eq!(controller_in_err.held_count(), 0);
        assert_eq!(in_err.sanitized_detail(), "input=device_busy");
    }
}
