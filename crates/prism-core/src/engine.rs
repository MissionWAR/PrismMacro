//! Hierarchical Lifecycle/Gameplay FSM, focus-guarded engine runner, and sanitized
//! domain-to-IPC error mapping.

use std::sync::Arc;

use prism_plugins_api::{GatherStrategy, PLUGIN_API_VERSION, StrategyAction};
use prism_ports::{
    CaptureError, Clock, InputDriver, InputError, RunSignal, ScreenCapture, SignalState,
    WindowError, WindowManager,
};
use prism_protocol::{
    AppConfig, EngineSnapshot, GameplayPhase, IpcError, IpcErrorCode, LifecycleState, LogEvent,
    LogLevel, MacroCommand, RunMode,
};
use prism_vision::{GameFacts, VisionError, VisionPipeline};
use thiserror::Error;

use crate::input::{SafeInputController, StepOutcome};

/// Bag fill percentage at or above which the macro returns to hive to convert pollen.
pub const BAG_FULL_THRESHOLD_PCT: f32 = 95.0;

/// Default field identifier passed to [`GatherStrategy::on_enter_field`] on start.
pub const DEFAULT_ACTIVE_FIELD: &str = "default-field";

/// Safe wait slice (ms) executed during non-gathering phases so no stray movement keys are emitted.
pub const IDLE_PHASE_WAIT_MS: u64 = 100;

const LOG_TARGET_ENGINE: &str = "prism_core::engine";

/// Domain errors returned by [`EngineRunner`].
#[derive(Debug, Error)]
pub enum EngineError {
    /// Attempted a lifecycle transition disallowed from the current [`LifecycleState`].
    #[error("cannot {action} macro while lifecycle state is {from:?}")]
    InvalidTransition {
        from: LifecycleState,
        action: &'static str,
    },
    /// Supplied [`GatherStrategy`] targets an incompatible plugin ABI version.
    #[error("gathering strategy '{strategy_id}' targets plugin API v{found}, expected v{expected}")]
    UnsupportedStrategyVersion {
        strategy_id: String,
        found: u32,
        expected: u32,
    },
    /// Screen capture adapter error.
    #[error("screen capture error: {0}")]
    Capture(#[from] CaptureError),
    /// Vision pipeline analysis error.
    #[error("vision pipeline error: {0}")]
    Vision(#[from] VisionError),
    /// Safe input driver synthesis error.
    #[error("input controller error: {0}")]
    Input(#[from] InputError),
    /// Window manager lookup or focus inspection error.
    #[error("window manager error: {0}")]
    Window(#[from] WindowError),
}

fn sanitize_strategy_id(raw: &str) -> &str {
    if !raw.is_empty()
        && raw.len() <= 64
        && raw
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
    {
        raw
    } else {
        "unknown"
    }
}

fn capture_error_detail(err: &CaptureError) -> &'static str {
    match err {
        CaptureError::WindowNotFound => "reason=window_not_found",
        CaptureError::CaptureFailed(_) => "reason=capture_failed",
        CaptureError::Unsupported(_) => "reason=unsupported",
    }
}

fn window_error_detail(err: &WindowError) -> &'static str {
    match err {
        WindowError::WindowNotFound => "reason=window_not_found",
        WindowError::FocusFailed(_) => "reason=focus_failed",
        WindowError::Unsupported(_) => "reason=unsupported",
    }
}

fn vision_error_detail(err: &VisionError) -> String {
    match err {
        VisionError::InvalidFrameDimensions { width, height } => {
            format!("reason=invalid_frame_dimensions width={width} height={height}")
        }
        VisionError::InvalidPixelBufferLen { expected, actual } => {
            format!("reason=invalid_pixel_buffer_len expected={expected} actual={actual}")
        }
        VisionError::InvalidDpiScale { reason } => {
            format!("reason=invalid_dpi_scale detail={reason}")
        }
        VisionError::InvalidProfile(detail) => {
            format!("reason=invalid_profile detail={detail}")
        }
        VisionError::InvalidDictionary(detail) => {
            format!("reason=invalid_dictionary detail={detail}")
        }
        VisionError::ModelIntegrityMismatch => "reason=model_integrity_mismatch".to_owned(),
        VisionError::ModelLoadFailed(detail) => {
            format!("reason=model_load_failed detail={detail}")
        }
        VisionError::OcrFailed(detail) => format!("reason=ocr_failed detail={detail}"),
    }
}

fn input_error_detail(err: &InputError) -> &'static str {
    match err {
        InputError::DeviceBusy => "reason=device_busy",
        InputError::InvalidCoordinate(_) => "reason=invalid_coordinate",
        InputError::SynthesisFailed(_) => "reason=synthesis_failed",
        InputError::Unsupported(_) => "reason=unsupported",
    }
}

impl From<EngineError> for IpcError {
    fn from(err: EngineError) -> Self {
        match err {
            EngineError::InvalidTransition { from, action } => IpcError::new(
                IpcErrorCode::InvalidState,
                format!("Cannot {action} macro while lifecycle state is {from:?}."),
            ),
            EngineError::UnsupportedStrategyVersion {
                strategy_id,
                found,
                expected,
            } => IpcError::new(
                IpcErrorCode::InternalError,
                "The selected gathering strategy is incompatible with this version of Prism Macro.",
            )
            .with_details(format!(
                "strategy={} found_api_version={found} expected_api_version={expected}",
                sanitize_strategy_id(&strategy_id)
            )),
            EngineError::Capture(cause) => IpcError::new(
                IpcErrorCode::BackendUnavailable,
                "Unable to capture a frame from the Roblox game window.",
            )
            .with_details(capture_error_detail(&cause)),
            EngineError::Window(cause) => IpcError::new(
                IpcErrorCode::BackendUnavailable,
                "Unable to access the Roblox game window.",
            )
            .with_details(window_error_detail(&cause)),
            EngineError::Vision(cause) => IpcError::new(
                IpcErrorCode::InternalError,
                "Unable to analyze the captured game frame.",
            )
            .with_details(vision_error_detail(&cause)),
            EngineError::Input(cause) => IpcError::new(
                IpcErrorCode::InternalError,
                "Unable to dispatch macro input safely.",
            )
            .with_details(input_error_detail(&cause)),
        }
    }
}

/// Telemetry, step outcome, executed intent, and structured logs produced by one [`EngineRunner::tick`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineTickReport {
    pub snapshot: EngineSnapshot,
    pub step_outcome: StepOutcome,
    pub action_executed: Option<StrategyAction>,
    pub logs: Vec<LogEvent>,
}

/// Evaluates the deterministic inner Gameplay phase priority ladder from [`GameFacts`].
///
/// Priority order:
/// `Reconnecting > Recovering > ClaimingHive > Converting > ReturningToHive > Gathering`.
pub fn select_gameplay_phase(facts: &GameFacts, requires_hive_claim: bool) -> GameplayPhase {
    if facts.is_disconnected {
        GameplayPhase::Reconnecting
    } else if facts.is_dead {
        GameplayPhase::Recovering
    } else if requires_hive_claim && facts.hive_slot.is_none() {
        GameplayPhase::ClaimingHive
    } else if facts.is_converting {
        GameplayPhase::Converting
    } else if facts.bag_fill_pct >= BAG_FULL_THRESHOLD_PCT {
        GameplayPhase::ReturningToHive
    } else {
        GameplayPhase::Gathering
    }
}

/// Hierarchical Lifecycle/Gameplay macro engine owning [`SafeInputController`] exclusively.
pub struct EngineRunner<
    I: InputDriver,
    C: Clock,
    S: ScreenCapture,
    W: WindowManager,
    V: VisionPipeline,
    G: GatherStrategy,
> {
    input: SafeInputController<I, C>,
    capture: S,
    window_manager: W,
    vision: V,
    strategy: G,
    config: AppConfig,
    run_mode: RunMode,
    lifecycle: LifecycleState,
    phase: GameplayPhase,
    tick_count: u64,
    active_field: String,
    requires_hive_claim: bool,
    focus_lost_logged: bool,
    signal: Arc<RunSignal>,
}

impl<I, C, S, W, V, G> EngineRunner<I, C, S, W, V, G>
where
    I: InputDriver,
    C: Clock,
    S: ScreenCapture,
    W: WindowManager,
    V: VisionPipeline,
    G: GatherStrategy,
{
    /// Constructs a new `EngineRunner` after verifying `strategy.api_version() == PLUGIN_API_VERSION`.
    pub fn new(
        input: SafeInputController<I, C>,
        capture: S,
        window_manager: W,
        vision: V,
        strategy: G,
        config: AppConfig,
        run_mode: RunMode,
    ) -> Result<Self, EngineError> {
        let found_version = strategy.api_version();
        if found_version != PLUGIN_API_VERSION {
            return Err(EngineError::UnsupportedStrategyVersion {
                strategy_id: strategy.id().to_owned(),
                found: found_version,
                expected: PLUGIN_API_VERSION,
            });
        }

        let signal = Arc::new(RunSignal::new());
        signal.request_stop();

        Ok(Self {
            input,
            capture,
            window_manager,
            vision,
            strategy,
            config,
            run_mode,
            lifecycle: LifecycleState::Idle,
            phase: GameplayPhase::Idle,
            tick_count: 0,
            active_field: DEFAULT_ACTIVE_FIELD.to_owned(),
            requires_hive_claim: false,
            focus_lost_logged: false,
            signal,
        })
    }

    /// Returns a cloned handle to the runner's shared [`RunSignal`].
    pub fn signal(&self) -> Arc<RunSignal> {
        Arc::clone(&self.signal)
    }

    /// Returns the currently active [`AppConfig`].
    pub fn config(&self) -> &AppConfig {
        &self.config
    }

    /// Returns the current outer [`LifecycleState`].
    pub fn lifecycle(&self) -> LifecycleState {
        self.lifecycle
    }

    /// Returns the current inner [`GameplayPhase`].
    pub fn phase(&self) -> GameplayPhase {
        self.phase
    }

    /// Returns the number of keys and mouse buttons currently held by [`SafeInputController`].
    pub fn held_key_count(&self) -> usize {
        self.input.held_count()
    }

    /// Produces an immutable [`EngineSnapshot`] reflecting current engine state.
    pub fn snapshot(&self) -> EngineSnapshot {
        EngineSnapshot {
            lifecycle: self.lifecycle,
            phase: self.phase,
            run_mode: self.run_mode,
            dry_run: matches!(self.run_mode, RunMode::DryRun),
            virtual_ms: self.input.now_ms(),
            tick_count: self.tick_count,
            held_key_count: u32::try_from(self.input.held_count()).unwrap_or(u32::MAX),
            active_profile: self.config.profile_name.clone(),
            active_strategy_id: self.strategy.id().to_owned(),
        }
    }

    /// Transitions `Idle -> Starting -> Running`, notifies the strategy, and arms `RunSignal`.
    pub fn start(&mut self) -> Result<EngineSnapshot, EngineError> {
        if self.lifecycle != LifecycleState::Idle {
            return Err(EngineError::InvalidTransition {
                from: self.lifecycle,
                action: "start",
            });
        }

        self.lifecycle = LifecycleState::Starting;
        self.phase = GameplayPhase::Gathering;
        self.focus_lost_logged = false;
        self.strategy.on_enter_field(&self.active_field);
        self.signal.request_run();
        self.lifecycle = LifecycleState::Running;
        Ok(self.snapshot())
    }

    /// Transitions `Running -> Paused` and immediately releases all held inputs.
    pub fn pause(&mut self) -> Result<EngineSnapshot, EngineError> {
        if self.lifecycle != LifecycleState::Running {
            return Err(EngineError::InvalidTransition {
                from: self.lifecycle,
                action: "pause",
            });
        }

        self.signal.request_pause();
        self.input.release_all_held();
        self.focus_lost_logged = false;
        self.lifecycle = LifecycleState::Paused;
        Ok(self.snapshot())
    }

    /// Transitions `Paused -> Running` and re-arms `RunSignal`.
    pub fn resume(&mut self) -> Result<EngineSnapshot, EngineError> {
        if self.lifecycle != LifecycleState::Paused {
            return Err(EngineError::InvalidTransition {
                from: self.lifecycle,
                action: "resume",
            });
        }

        self.focus_lost_logged = false;
        self.signal.request_run();
        self.lifecycle = LifecycleState::Running;
        Ok(self.snapshot())
    }

    /// Emergency or normal stop: releases all held inputs and transitions to `Idle` (idempotent).
    pub fn stop(&mut self) -> EngineSnapshot {
        self.signal.request_stop();
        self.input.release_all_held();
        self.focus_lost_logged = false;
        if self.lifecycle != LifecycleState::Idle {
            self.lifecycle = LifecycleState::Stopping;
            self.lifecycle = LifecycleState::Idle;
        }
        self.phase = GameplayPhase::Idle;
        self.snapshot()
    }

    /// Replaces the active [`AppConfig`] and returns the updated snapshot.
    pub fn update_config(&mut self, config: AppConfig) -> EngineSnapshot {
        self.config = config;
        self.snapshot()
    }

    /// Dispatches a [`MacroCommand`] against the engine lifecycle or configuration.
    pub fn apply_command(&mut self, cmd: MacroCommand) -> Result<EngineSnapshot, EngineError> {
        match cmd {
            MacroCommand::Start => self.start(),
            MacroCommand::Pause => self.pause(),
            MacroCommand::Resume => self.resume(),
            MacroCommand::Stop => Ok(self.stop()),
            MacroCommand::UpdateConfig(cfg) => Ok(self.update_config(cfg)),
        }
    }

    /// Executes a single focus-guarded capture -> vision -> priority -> strategy -> input tick.
    pub fn tick(&mut self) -> Result<EngineTickReport, EngineError> {
        let mut logs = Vec::new();

        if self.lifecycle != LifecycleState::Running {
            return Ok(EngineTickReport {
                snapshot: self.snapshot(),
                step_outcome: StepOutcome::Interrupted(self.signal.state()),
                action_executed: None,
                logs,
            });
        }

        // Pre-tick signal check (allowing auto-recovery from FocusLost when auto-pause is disabled)
        if let Some(interrupted) = self.signal.interrupted_state() {
            let allow_focus_recheck =
                interrupted == SignalState::FocusLost && !self.config.auto_pause_on_focus_loss;
            if !allow_focus_recheck {
                self.apply_interruption(interrupted, None, &mut logs);
                return Ok(EngineTickReport {
                    snapshot: self.snapshot(),
                    step_outcome: StepOutcome::Interrupted(interrupted),
                    action_executed: None,
                    logs,
                });
            }
        }

        // Fail-closed window guard before capturing or issuing any input
        let Some(window) = self.window_manager.find_game_window()? else {
            self.signal.notify_focus_lost();
            self.apply_interruption(
                SignalState::FocusLost,
                Some("Roblox game window not found; zero input emitted."),
                &mut logs,
            );
            return Ok(EngineTickReport {
                snapshot: self.snapshot(),
                step_outcome: StepOutcome::Interrupted(SignalState::FocusLost),
                action_executed: None,
                logs,
            });
        };

        if !self.window_manager.is_foreground(window.id)? {
            self.signal.notify_focus_lost();
            self.apply_interruption(
                SignalState::FocusLost,
                Some("Roblox game window is not foreground; zero input emitted."),
                &mut logs,
            );
            return Ok(EngineTickReport {
                snapshot: self.snapshot(),
                step_outcome: StepOutcome::Interrupted(SignalState::FocusLost),
                action_executed: None,
                logs,
            });
        }

        // If focus returned while auto_pause_on_focus_loss == false, clear stale FocusLost state
        if self.signal.state() == SignalState::FocusLost {
            self.signal.request_run();
        }
        self.focus_lost_logged = false;

        // Capture + Vision + Priority Arbitrator
        let frame = self.capture.capture_client_frame(window.id)?;
        let facts = self.vision.analyze(&frame)?;
        self.phase = select_gameplay_phase(&facts, self.requires_hive_claim);

        // Dispatch strategy intent strictly during Gathering; safe wait slice otherwise
        let action = if self.phase == GameplayPhase::Gathering {
            self.strategy.next_step(Some(&frame), &facts)
        } else {
            StrategyAction::Wait {
                duration_ms: IDLE_PHASE_WAIT_MS,
            }
        };

        let step_outcome = self.input.execute_strategy_action(action, &self.signal)?;
        self.tick_count = self.tick_count.saturating_add(1);

        // Post-step interrupt synchronization
        let post_interrupt = match step_outcome {
            StepOutcome::Interrupted(state) => Some(state),
            StepOutcome::Completed => self.signal.interrupted_state(),
        };

        if let Some(interrupted) = post_interrupt {
            self.apply_interruption(interrupted, None, &mut logs);
        }

        Ok(EngineTickReport {
            snapshot: self.snapshot(),
            step_outcome,
            action_executed: Some(action),
            logs,
        })
    }

    fn apply_interruption(
        &mut self,
        state: SignalState,
        custom_message: Option<&str>,
        logs: &mut Vec<LogEvent>,
    ) {
        self.input.release_all_held();
        match state {
            SignalState::Stopped => {
                self.lifecycle = LifecycleState::Idle;
                self.phase = GameplayPhase::Idle;
                logs.push(LogEvent::new(
                    self.input.now_ms(),
                    LogLevel::Info,
                    LOG_TARGET_ENGINE,
                    custom_message.unwrap_or("Macro stopped; all held inputs released."),
                ));
            }
            SignalState::Paused => {
                self.lifecycle = LifecycleState::Paused;
                logs.push(LogEvent::new(
                    self.input.now_ms(),
                    LogLevel::Info,
                    LOG_TARGET_ENGINE,
                    custom_message.unwrap_or("Macro paused; all held inputs released."),
                ));
            }
            SignalState::FocusLost => {
                if self.config.auto_pause_on_focus_loss {
                    self.lifecycle = LifecycleState::Paused;
                    self.focus_lost_logged = false;
                    logs.push(LogEvent::new(
                        self.input.now_ms(),
                        LogLevel::Warn,
                        LOG_TARGET_ENGINE,
                        custom_message
                            .unwrap_or("Game window focus lost; all held inputs released."),
                    ));
                } else if !self.focus_lost_logged {
                    self.focus_lost_logged = true;
                    logs.push(LogEvent::new(
                        self.input.now_ms(),
                        LogLevel::Warn,
                        LOG_TARGET_ENGINE,
                        custom_message
                            .unwrap_or("Game window focus lost; all held inputs released."),
                    ));
                }
            }
            SignalState::Running => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use prism_ports::FrameBuffer;
    use prism_protocol::{GameplayPhase, IpcError, IpcErrorCode};
    use prism_vision::{
        DisconnectReason, HivePromptKind, HudAnchors, PixelRect, SignalConfidences,
        StubVisionPipeline, VisionError, VisionPipeline,
    };

    use super::*;

    #[test]
    fn tracer_frame_buffer_to_expanded_game_facts_to_select_gameplay_phase() {
        let mut pipeline = StubVisionPipeline::new();
        let frame = FrameBuffer {
            width: 16,
            height: 8,
            dpi_scale: 1.25,
            captured_at_ms: 98_765,
            bgra_pixels: vec![0u8; 16 * 8 * 4],
        };

        let mut facts = pipeline.analyze(&frame).unwrap();
        assert_eq!(facts.frame_timestamp_ms, 98_765);
        assert_eq!(facts.disconnect_reason, None);
        assert_eq!(facts.hive_prompt, HivePromptKind::None);
        assert!(!facts.hive_balloon_present);
        assert!(!facts.hud_anchors_detected);
        assert_eq!(facts.hud_anchors, HudAnchors::default());
        assert!(!facts.chat_open);
        assert!(!facts.leaderboard_open);
        assert_eq!(facts.confidences, SignalConfidences::default());
        assert_eq!(select_gameplay_phase(&facts, false), GameplayPhase::Gathering);

        facts.hud_anchors_detected = true;
        facts.hud_anchors.topbar = Some(PixelRect {
            x: 0,
            y: 0,
            width: 16,
            height: 2,
        });
        facts.hive_prompt = HivePromptKind::MakeHoney;
        facts.hive_balloon_present = true;
        facts.chat_open = true;
        facts.leaderboard_open = true;
        facts.is_disconnected = true;
        facts.disconnect_reason = Some(DisconnectReason::Error277);
        assert_eq!(
            select_gameplay_phase(&facts, true),
            GameplayPhase::Reconnecting
        );
    }

    #[test]
    fn tracer_vision_error_variants_map_to_sanitized_ipc_details_without_paths() {
        let cases = [
            (
                VisionError::InvalidFrameDimensions {
                    width: 0,
                    height: 10,
                },
                "reason=invalid_frame_dimensions width=0 height=10",
            ),
            (
                VisionError::InvalidPixelBufferLen {
                    expected: 64,
                    actual: 12,
                },
                "reason=invalid_pixel_buffer_len expected=64 actual=12",
            ),
            (
                VisionError::InvalidDpiScale {
                    reason: "non_positive",
                },
                "reason=invalid_dpi_scale detail=non_positive",
            ),
            (
                VisionError::InvalidProfile("symlink_rejected"),
                "reason=invalid_profile detail=symlink_rejected",
            ),
            (
                VisionError::InvalidDictionary("toml_parse"),
                "reason=invalid_dictionary detail=toml_parse",
            ),
            (
                VisionError::ModelIntegrityMismatch,
                "reason=model_integrity_mismatch",
            ),
            (
                VisionError::ModelLoadFailed("file_too_large"),
                "reason=model_load_failed detail=file_too_large",
            ),
            (
                VisionError::OcrFailed("engine_error"),
                "reason=ocr_failed detail=engine_error",
            ),
        ];

        for (err, expected_detail) in cases {
            let ipc = IpcError::from(EngineError::Vision(err));
            assert_eq!(ipc.code, IpcErrorCode::InternalError);
            let details = ipc.details.as_deref().unwrap_or_default();
            assert_eq!(details, expected_detail);
            assert!(
                !details.contains('/') && !details.contains('\\'),
                "IPC details must never contain path separators: {details}"
            );
            assert!(
                !ipc.message.contains('/') && !ipc.message.contains('\\'),
                "IPC message must never contain path separators: {}",
                ipc.message
            );
        }
    }
}
