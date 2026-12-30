//! Hierarchical Lifecycle/Gameplay FSM and focus-guarded engine runner.

use std::sync::Arc;

use prism_plugins_api::{GatherStrategy, StrategyAction};
use prism_ports::{
    CaptureError, Clock, InputDriver, InputError, RunSignal, ScreenCapture, SignalState,
    WindowError, WindowManager,
};
use prism_protocol::{
    AppConfig, EngineSnapshot, GameplayPhase, IpcError, IpcErrorCode, LifecycleState, LogEvent,
    MacroCommand, RunMode,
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

/// Domain errors returned by [`EngineRunner`].
#[derive(Debug, Error)]
pub enum EngineError {
    #[error("cannot {action} macro while lifecycle state is {from:?}")]
    InvalidTransition {
        from: LifecycleState,
        action: &'static str,
    },
    #[error("gathering strategy '{strategy_id}' targets plugin API v{found}, expected v{expected}")]
    UnsupportedStrategyVersion {
        strategy_id: String,
        found: u32,
        expected: u32,
    },
    #[error("screen capture error: {0}")]
    Capture(#[from] CaptureError),
    #[error("vision pipeline error: {0}")]
    Vision(#[from] VisionError),
    #[error("input controller error: {0}")]
    Input(#[from] InputError),
    #[error("window manager error: {0}")]
    Window(#[from] WindowError),
}

impl From<EngineError> for IpcError {
    fn from(_err: EngineError) -> Self {
        IpcError::new(IpcErrorCode::InternalError, "")
    }
}

/// Telemetry and outcome emitted by a single [`EngineRunner::tick`] step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineTickReport {
    pub snapshot: EngineSnapshot,
    pub step_outcome: StepOutcome,
    pub action_executed: Option<StrategyAction>,
    pub logs: Vec<LogEvent>,
}

/// Evaluates the deterministic inner Gameplay phase priority ladder from [`GameFacts`].
pub fn select_gameplay_phase(_facts: &GameFacts, _requires_hive_claim: bool) -> GameplayPhase {
    GameplayPhase::Idle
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
    _capture: S,
    _window_manager: W,
    _vision: V,
    strategy: G,
    config: AppConfig,
    run_mode: RunMode,
    lifecycle: LifecycleState,
    phase: GameplayPhase,
    tick_count: u64,
    _active_field: String,
    _requires_hive_claim: bool,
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
    pub fn new(
        input: SafeInputController<I, C>,
        capture: S,
        window_manager: W,
        vision: V,
        strategy: G,
        config: AppConfig,
        run_mode: RunMode,
    ) -> Result<Self, EngineError> {
        Ok(Self {
            input,
            _capture: capture,
            _window_manager: window_manager,
            _vision: vision,
            strategy,
            config,
            run_mode,
            lifecycle: LifecycleState::Idle,
            phase: GameplayPhase::Idle,
            tick_count: 0,
            _active_field: DEFAULT_ACTIVE_FIELD.to_owned(),
            _requires_hive_claim: false,
            signal: Arc::new(RunSignal::new()),
        })
    }

    pub fn signal(&self) -> Arc<RunSignal> {
        Arc::clone(&self.signal)
    }

    pub fn config(&self) -> &AppConfig {
        &self.config
    }

    pub fn lifecycle(&self) -> LifecycleState {
        self.lifecycle
    }

    pub fn phase(&self) -> GameplayPhase {
        self.phase
    }

    pub fn held_key_count(&self) -> usize {
        self.input.held_count()
    }

    pub fn snapshot(&self) -> EngineSnapshot {
        EngineSnapshot {
            lifecycle: self.lifecycle,
            phase: self.phase,
            run_mode: self.run_mode,
            dry_run: matches!(self.run_mode, RunMode::DryRun),
            virtual_ms: self.input.now_ms(),
            tick_count: self.tick_count,
            held_key_count: self.input.held_count() as u32,
            active_profile: self.config.profile_name.clone(),
            active_strategy_id: self.strategy.id().to_owned(),
        }
    }

    pub fn start(&mut self) -> Result<EngineSnapshot, EngineError> {
        Ok(self.snapshot())
    }

    pub fn pause(&mut self) -> Result<EngineSnapshot, EngineError> {
        Ok(self.snapshot())
    }

    pub fn resume(&mut self) -> Result<EngineSnapshot, EngineError> {
        Ok(self.snapshot())
    }

    pub fn stop(&mut self) -> EngineSnapshot {
        self.snapshot()
    }

    pub fn update_config(&mut self, _config: AppConfig) -> EngineSnapshot {
        self.snapshot()
    }

    pub fn apply_command(&mut self, _cmd: MacroCommand) -> Result<EngineSnapshot, EngineError> {
        Ok(self.snapshot())
    }

    pub fn tick(&mut self) -> Result<EngineTickReport, EngineError> {
        Ok(EngineTickReport {
            snapshot: self.snapshot(),
            step_outcome: StepOutcome::Interrupted(SignalState::Stopped),
            action_executed: None,
            logs: Vec::new(),
        })
    }
}
