//! Pure, OS-agnostic IPC protocol DTOs, channel constants, and `ts-rs` export helpers
//! shared between the Prism Macro Rust backend and the React/TypeScript frontend.

use std::fmt;
use std::path::Path;

use serde::{Deserialize, Serialize};
use ts_rs::{Config, ExportError, TS};

/// Tauri event channel carrying throttled (`<= 10 Hz`) [`EngineSnapshot`] broadcasts.
pub const EVENT_SNAPSHOT: &str = "prism://snapshot";

/// Tauri event channel carrying structured [`LogEvent`] broadcasts.
pub const EVENT_LOG: &str = "prism://log";

/// Maximum sustained snapshot broadcast rate in Hz.
pub const MAX_SNAPSHOT_HZ: u32 = 10;

/// Minimum interval between steady-state snapshot broadcasts in milliseconds (`1000 / 10 Hz`).
pub const SNAPSHOT_MIN_INTERVAL_MS: u64 = 100;

/// Maximum number of log entries retained in the frontend live log ring buffer.
pub const MAX_LOG_ENTRIES: usize = 500;

/// Current persisted TOML configuration schema version.
pub const CURRENT_CONFIG_SCHEMA_VERSION: u32 = 1;

/// Default profile identifier created when no explicit profile is selected.
pub const DEFAULT_PROFILE_NAME: &str = "default";

/// Default v1 lightweight gather strategy plugin identifier.
pub const DEFAULT_GATHER_STRATEGY_ID: &str = "stub-gather-v1";

/// Sorted canonical list of all `ts-rs` TypeScript files committed under `src/types/generated/`.
pub const GENERATED_TS_FILENAMES: &[&str] = &[
    "AppConfig.ts",
    "EngineSnapshot.ts",
    "GameplayPhase.ts",
    "IpcError.ts",
    "IpcErrorCode.ts",
    "LifecycleState.ts",
    "LogEvent.ts",
    "LogLevel.ts",
    "MacroCommand.ts",
    "RunMode.ts",
];

/// Outer lifecycle state of the macro supervisor / engine runner.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
pub enum LifecycleState {
    #[default]
    Idle,
    Starting,
    Running,
    Paused,
    Stopping,
}

/// Inner Bee Swarm Simulator gameplay phase reported by the core FSM.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
pub enum GameplayPhase {
    #[default]
    Idle,
    ClaimingHive,
    Navigating,
    Gathering,
    ReturningToHive,
    Converting,
    Recovering,
    Reconnecting,
}

/// Execution mode indicating whether real Windows inputs or offline dry-run simulation is active.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
pub enum RunMode {
    #[default]
    DryRun,
    Live,
}

/// Immutable telemetry snapshot pushed from the Rust backend to the desktop UI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct EngineSnapshot {
    pub lifecycle: LifecycleState,
    pub phase: GameplayPhase,
    pub run_mode: RunMode,
    pub dry_run: bool,
    pub virtual_ms: u64,
    pub tick_count: u64,
    pub held_key_count: u32,
    pub active_profile: String,
    pub active_strategy_id: String,
}

impl Default for EngineSnapshot {
    fn default() -> Self {
        Self::idle(RunMode::DryRun, DEFAULT_PROFILE_NAME)
    }
}

impl EngineSnapshot {
    /// Constructs a fresh `Idle` snapshot for the given execution mode and active profile.
    pub fn idle(run_mode: RunMode, active_profile: impl Into<String>) -> Self {
        Self {
            lifecycle: LifecycleState::Idle,
            phase: GameplayPhase::Idle,
            run_mode,
            dry_run: matches!(run_mode, RunMode::DryRun),
            virtual_ms: 0,
            tick_count: 0,
            held_key_count: 0,
            active_profile: active_profile.into(),
            active_strategy_id: DEFAULT_GATHER_STRATEGY_ID.to_owned(),
        }
    }
}

/// Stable machine-readable IPC error classification serialized in `SCREAMING_SNAKE_CASE`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum IpcErrorCode {
    InvalidState,
    InvalidProfileName,
    ProfileNotFound,
    ConfigIoError,
    ConfigParseError,
    UnsupportedInPhase,
    BackendUnavailable,
    InternalError,
}

impl IpcErrorCode {
    /// Returns the wire-format `SCREAMING_SNAKE_CASE` identifier for this error code.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::InvalidState => "INVALID_STATE",
            Self::InvalidProfileName => "INVALID_PROFILE_NAME",
            Self::ProfileNotFound => "PROFILE_NOT_FOUND",
            Self::ConfigIoError => "CONFIG_IO_ERROR",
            Self::ConfigParseError => "CONFIG_PARSE_ERROR",
            Self::UnsupportedInPhase => "UNSUPPORTED_IN_PHASE",
            Self::BackendUnavailable => "BACKEND_UNAVAILABLE",
            Self::InternalError => "INTERNAL_ERROR",
        }
    }
}

impl fmt::Display for IpcErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Structured IPC error envelope returned by every Tauri command (`Result<T, IpcError>`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS, thiserror::Error)]
#[error("{code}: {message}")]
#[serde(rename_all = "camelCase")]
pub struct IpcError {
    pub code: IpcErrorCode,
    pub message: String,
    #[serde(default)]
    pub details: Option<String>,
}

impl IpcError {
    /// Creates a structured IPC error with a stable code and user-facing message.
    pub fn new(code: IpcErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            details: None,
        }
    }

    /// Attaches optional safe diagnostic details to an [`IpcError`].
    pub fn with_details(mut self, details: impl Into<String>) -> Self {
        self.details = Some(details.into());
        self
    }
}

/// Severity level for structured log events streamed over `prism://log`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
pub enum LogLevel {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
}

/// Single structured log record emitted over `prism://log`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LogEvent {
    pub timestamp_ms: u64,
    pub level: LogLevel,
    pub target: String,
    pub message: String,
}

impl LogEvent {
    /// Creates a new [`LogEvent`] payload.
    pub fn new(
        timestamp_ms: u64,
        level: LogLevel,
        target: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            timestamp_ms,
            level,
            target: target.into(),
            message: message.into(),
        }
    }
}

/// Persisted profile configuration serialized to TOML and exchanged over IPC as camelCase JSON.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
pub struct AppConfig {
    pub schema_version: u32,
    pub profile_name: String,
    pub base_movespeed: f32,
    pub hive_slot: Option<u8>,
    pub gather_strategy_id: String,
    pub auto_pause_on_focus_loss: bool,
    pub max_log_entries: u32,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            schema_version: CURRENT_CONFIG_SCHEMA_VERSION,
            profile_name: DEFAULT_PROFILE_NAME.to_owned(),
            base_movespeed: 28.0,
            hive_slot: None,
            gather_strategy_id: DEFAULT_GATHER_STRATEGY_ID.to_owned(),
            auto_pause_on_focus_loss: true,
            max_log_entries: MAX_LOG_ENTRIES as u32,
        }
    }
}

/// Control commands sent to the macro supervisor / engine runner.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(
    tag = "kind",
    content = "payload",
    rename_all = "camelCase",
    deny_unknown_fields
)]
pub enum MacroCommand {
    Start,
    Pause,
    Resume,
    Stop,
    UpdateConfig(AppConfig),
}

/// Programmatically exports all 10 `prism-protocol` TypeScript DTO files into `out_dir`.
///
/// Reads `TS_RS_LARGE_INT` (configured to `"number"` in `.cargo/config.toml`) via
/// [`ts_rs::Config::from_env`] while explicitly overriding the output directory so plain
/// `cargo test` runs never mutate tracked files under `src/types/generated/`.
pub fn export_all_ts_bindings(out_dir: &Path) -> Result<(), ExportError> {
    let cfg = Config::from_env().with_out_dir(out_dir);
    LifecycleState::export_all(&cfg)?;
    GameplayPhase::export_all(&cfg)?;
    RunMode::export_all(&cfg)?;
    EngineSnapshot::export_all(&cfg)?;
    IpcErrorCode::export_all(&cfg)?;
    IpcError::export_all(&cfg)?;
    LogLevel::export_all(&cfg)?;
    LogEvent::export_all(&cfg)?;
    AppConfig::export_all(&cfg)?;
    MacroCommand::export_all(&cfg)?;
    Ok(())
}

/// Normalizes CRLF (`\r\n`) line endings to LF (`\n`) for cross-OS drift comparison.
pub fn normalize_line_endings(input: &str) -> String {
    input.replace("\r\n", "\n")
}
