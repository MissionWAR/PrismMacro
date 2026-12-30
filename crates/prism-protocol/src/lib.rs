use std::fmt;
use std::path::Path;

use serde::{Deserialize, Serialize};
use ts_rs::{ExportError, TS};

pub const EVENT_SNAPSHOT: &str = "";
pub const EVENT_LOG: &str = "";
pub const MAX_SNAPSHOT_HZ: u32 = 0;
pub const SNAPSHOT_MIN_INTERVAL_MS: u64 = 0;
pub const MAX_LOG_ENTRIES: usize = 0;
pub const CURRENT_CONFIG_SCHEMA_VERSION: u32 = 0;
pub const DEFAULT_PROFILE_NAME: &str = "";
pub const DEFAULT_GATHER_STRATEGY_ID: &str = "";
pub const GENERATED_TS_FILENAMES: &[&str] = &[];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
pub enum LifecycleState {
    #[default]
    Idle,
    Starting,
    Running,
    Paused,
    Stopping,
}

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
pub enum RunMode {
    #[default]
    DryRun,
    Live,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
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
    pub fn idle(run_mode: RunMode, active_profile: impl Into<String>) -> Self {
        Self {
            lifecycle: LifecycleState::Idle,
            phase: GameplayPhase::Idle,
            run_mode,
            dry_run: false,
            virtual_ms: 0,
            tick_count: 0,
            held_key_count: 0,
            active_profile: active_profile.into(),
            active_strategy_id: String::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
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

impl fmt::Display for IpcErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UNIMPLEMENTED")
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS, thiserror::Error)]
#[error("UNIMPLEMENTED")]
pub struct IpcError {
    pub code: IpcErrorCode,
    pub message: String,
    pub details: Option<String>,
}

impl IpcError {
    pub fn new(code: IpcErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            details: None,
        }
    }

    pub fn with_details(mut self, details: impl Into<String>) -> Self {
        self.details = Some(details.into());
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
pub enum LogLevel {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct LogEvent {
    pub timestamp_ms: u64,
    pub level: LogLevel,
    pub target: String,
    pub message: String,
}

impl LogEvent {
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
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
            schema_version: 0,
            profile_name: String::new(),
            base_movespeed: 0.0,
            hive_slot: None,
            gather_strategy_id: String::new(),
            auto_pause_on_focus_loss: false,
            max_log_entries: 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
pub enum MacroCommand {
    Start,
    Pause,
    Resume,
    Stop,
    UpdateConfig(AppConfig),
}

pub fn export_all_ts_bindings(_out_dir: &Path) -> Result<(), ExportError> {
    Ok(())
}

pub fn normalize_line_endings(input: &str) -> String {
    input.to_owned()
}
