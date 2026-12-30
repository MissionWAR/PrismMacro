//! Pure OS-agnostic Prism Macro core domain: single-writer RAII input safety,
//! hierarchical Lifecycle/Gameplay engine orchestration, and atomic TOML profile persistence.

pub mod config;
pub mod engine;
pub mod input;

pub use config::{
    APP_DATA_DIR_NAME, ConfigError, ConfigStore, MAX_PROFILE_FILE_BYTES, MAX_PROFILE_NAME_LEN,
    PORTABLE_DIR_NAME, PORTABLE_FLAG_FILENAME, PROFILE_EXTENSION, PROFILES_SUBDIR_NAME,
    ProfileRootInputs, ResolvedProfilesRoot, StorageMode, resolve_profiles_dir,
    validate_profile_name,
};
pub use engine::{
    BAG_FULL_THRESHOLD_PCT, DEFAULT_ACTIVE_FIELD, EngineError, EngineRunner, EngineTickReport,
    IDLE_PHASE_WAIT_MS, select_gameplay_phase,
};
pub use input::{DEFAULT_TAP_DURATION, SafeInputController, StepOutcome};
