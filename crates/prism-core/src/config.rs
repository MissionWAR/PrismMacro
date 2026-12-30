//! Pure OS-agnostic atomic TOML profile persistence with 3-tier storage precedence
//! (`Override` > `portable.flag` > `%APPDATA%/PrismMacro/profiles/`), strict profile-name
//! validation, symlink/size guards, and sanitized `IpcError` conversion.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use prism_protocol::{AppConfig, IpcError, IpcErrorCode};
use thiserror::Error;

/// Application data root directory name under `%APPDATA%` / `$XDG_CONFIG_HOME` (`D-01`).
pub const APP_DATA_DIR_NAME: &str = "PrismMacro";

/// Portable storage folder name adjacent to the executable when `portable.flag` exists (`D-14`).
pub const PORTABLE_DIR_NAME: &str = "portable";

/// Subdirectory holding persisted TOML profile files.
pub const PROFILES_SUBDIR_NAME: &str = "profiles";

/// Sentinel file adjacent to the executable that switches storage into portable mode (`D-14`).
pub const PORTABLE_FLAG_FILENAME: &str = "portable.flag";

/// File extension used for persisted profile configuration files.
pub const PROFILE_EXTENSION: &str = "toml";

/// Maximum allowed profile name length in ASCII bytes.
pub const MAX_PROFILE_NAME_LEN: usize = 64;

/// Maximum profile file size in bytes read into memory (`1 MiB`).
pub const MAX_PROFILE_FILE_BYTES: u64 = 1_048_576;

/// Storage mode selected by [`resolve_profiles_dir`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StorageMode {
    /// Explicit caller-provided directory override (highest precedence).
    Override,
    /// Self-contained `<exe_dir>/portable/profiles/` triggered by `<exe_dir>/portable.flag`.
    Portable,
    /// Standard OS user configuration directory (`%APPDATA%/PrismMacro/profiles/` or XDG/HOME).
    Standard,
}

/// Explicit directory inputs used to resolve the profiles root without mutating process env vars.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProfileRootInputs {
    pub override_dir: Option<PathBuf>,
    pub exe_dir: Option<PathBuf>,
    pub appdata_dir: Option<PathBuf>,
    pub xdg_config_home: Option<PathBuf>,
    pub home_dir: Option<PathBuf>,
}

/// Resolved profiles root path together with the active [`StorageMode`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedProfilesRoot {
    pub path: PathBuf,
    pub mode: StorageMode,
}

/// Domain errors returned by [`ConfigStore`], [`validate_profile_name`], and [`resolve_profiles_dir`].
///
/// Deliberately omits raw host filesystem paths so formatted diagnostics and [`IpcError`]
/// conversions never leak usernames or local directory structures (`D-15`).
#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("invalid profile name: {reason}")]
    InvalidProfileName { reason: &'static str },

    #[error("profile '{profile}' was not found")]
    NotFound { profile: String },

    #[error("profile '{profile}' is a symlink and was rejected for safety")]
    SymlinkRejected { profile: String },

    #[error("profile '{profile}' exceeds maximum size ({bytes} bytes > {max_bytes} bytes)")]
    FileTooLarge {
        profile: String,
        bytes: u64,
        max_bytes: u64,
    },

    #[error(
        "profile '{profile}' uses unsupported schema version {found} (supported: 1..={max_supported})"
    )]
    UnsupportedSchemaVersion {
        profile: String,
        found: u32,
        max_supported: u32,
    },

    #[error("failed to parse TOML for profile '{profile}': {detail}")]
    Parse { profile: String, detail: String },

    #[error("failed to serialize TOML for profile '{profile}': {detail}")]
    Serialize { profile: String, detail: String },

    #[error("configuration I/O error during {action} ({kind:?})")]
    Io {
        action: &'static str,
        kind: ErrorKind,
    },

    #[error("failed to atomically persist profile '{profile}' ({kind:?})")]
    Persist { profile: String, kind: ErrorKind },

    #[error("unable to resolve a configuration directory from the available environment")]
    UnresolvableConfigDir,
}

impl From<ConfigError> for IpcError {
    fn from(err: ConfigError) -> Self {
        match err {
            ConfigError::InvalidProfileName { reason } => {
                IpcError::new(IpcErrorCode::InvalidProfileName, "Invalid profile name.")
                    .with_details(reason)
            }
            ConfigError::SymlinkRejected { profile } => IpcError::new(
                IpcErrorCode::InvalidProfileName,
                "Symlinked profile files are not permitted.",
            )
            .with_details(format!("profile={profile}")),
            ConfigError::NotFound { profile } => IpcError::new(
                IpcErrorCode::ProfileNotFound,
                format!("Profile '{profile}' does not exist."),
            ),
            ConfigError::UnsupportedSchemaVersion {
                profile,
                found,
                max_supported,
            } => IpcError::new(
                IpcErrorCode::ConfigParseError,
                format!(
                    "Profile '{profile}' uses unsupported configuration schema version {found}."
                ),
            )
            .with_details(format!("supported=1..={max_supported}")),
            ConfigError::Parse { profile, detail } => IpcError::new(
                IpcErrorCode::ConfigParseError,
                format!("Profile '{profile}' contains invalid TOML syntax or values."),
            )
            .with_details(detail),
            ConfigError::Serialize { profile, detail } => IpcError::new(
                IpcErrorCode::ConfigParseError,
                format!("Profile '{profile}' could not be serialized to TOML."),
            )
            .with_details(detail),
            ConfigError::FileTooLarge {
                profile,
                bytes,
                max_bytes,
            } => IpcError::new(
                IpcErrorCode::ConfigIoError,
                format!("Profile '{profile}' exceeds the maximum allowed file size."),
            )
            .with_details(format!("bytes={bytes}, max_bytes={max_bytes}")),
            ConfigError::Io { action, kind } => IpcError::new(
                IpcErrorCode::ConfigIoError,
                format!("Configuration storage error during {action}."),
            )
            .with_details(format!("io_kind={kind:?}")),
            ConfigError::Persist { profile, kind } => IpcError::new(
                IpcErrorCode::ConfigIoError,
                format!("Failed to save profile '{profile}' atomically."),
            )
            .with_details(format!("io_kind={kind:?}")),
            ConfigError::UnresolvableConfigDir => IpcError::new(
                IpcErrorCode::ConfigIoError,
                "Could not determine a configuration storage directory.",
            ),
        }
    }
}

/// Validates that `name` strictly matches `^[A-Za-z0-9_-]{1,64}$` and is not a Windows reserved
/// DOS device name.
pub fn validate_profile_name(name: &str) -> Result<(), ConfigError> {
    if name.is_empty() {
        return Err(ConfigError::InvalidProfileName {
            reason: "profile name must not be empty",
        });
    }
    if name.len() > MAX_PROFILE_NAME_LEN {
        return Err(ConfigError::InvalidProfileName {
            reason: "profile name exceeds 64-character limit",
        });
    }
    if !name
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    {
        return Err(ConfigError::InvalidProfileName {
            reason: "profile name may contain only ASCII letters, digits, underscores, and hyphens",
        });
    }
    if is_windows_reserved_device_name(name) {
        return Err(ConfigError::InvalidProfileName {
            reason: "profile name uses a reserved Windows DOS device name",
        });
    }
    Ok(())
}

fn is_windows_reserved_device_name(name: &str) -> bool {
    if name.eq_ignore_ascii_case("CON")
        || name.eq_ignore_ascii_case("PRN")
        || name.eq_ignore_ascii_case("AUX")
        || name.eq_ignore_ascii_case("NUL")
    {
        return true;
    }

    let bytes = name.as_bytes();
    if bytes.len() == 4 {
        let prefix = &name[..3];
        let digit = bytes[3];
        if (prefix.eq_ignore_ascii_case("COM") || prefix.eq_ignore_ascii_case("LPT"))
            && (b'1'..=b'9').contains(&digit)
        {
            return true;
        }
    }

    false
}

fn non_empty_path(path: Option<&PathBuf>) -> Option<&Path> {
    path.filter(|p| !p.as_os_str().is_empty())
        .map(PathBuf::as_path)
}

/// Resolves the profiles directory following strict 3-tier precedence:
/// `override_dir` -> `<exe_dir>/portable/profiles/` (if `portable.flag` file exists) -> standard OS dir.
pub fn resolve_profiles_dir(inputs: &ProfileRootInputs) -> Result<ResolvedProfilesRoot, ConfigError> {
    if let Some(override_dir) = non_empty_path(inputs.override_dir.as_ref()) {
        return Ok(ResolvedProfilesRoot {
            path: override_dir.to_path_buf(),
            mode: StorageMode::Override,
        });
    }

    if let Some(exe_dir) = non_empty_path(inputs.exe_dir.as_ref())
        && exe_dir.join(PORTABLE_FLAG_FILENAME).is_file()
    {
        return Ok(ResolvedProfilesRoot {
            path: exe_dir.join(PORTABLE_DIR_NAME).join(PROFILES_SUBDIR_NAME),
            mode: StorageMode::Portable,
        });
    }

    if let Some(appdata) = non_empty_path(inputs.appdata_dir.as_ref()) {
        return Ok(ResolvedProfilesRoot {
            path: appdata.join(APP_DATA_DIR_NAME).join(PROFILES_SUBDIR_NAME),
            mode: StorageMode::Standard,
        });
    }

    if let Some(xdg) = non_empty_path(inputs.xdg_config_home.as_ref()) {
        return Ok(ResolvedProfilesRoot {
            path: xdg.join(APP_DATA_DIR_NAME).join(PROFILES_SUBDIR_NAME),
            mode: StorageMode::Standard,
        });
    }

    if let Some(home) = non_empty_path(inputs.home_dir.as_ref()) {
        return Ok(ResolvedProfilesRoot {
            path: home
                .join(".config")
                .join(APP_DATA_DIR_NAME)
                .join(PROFILES_SUBDIR_NAME),
            mode: StorageMode::Standard,
        });
    }

    Err(ConfigError::UnresolvableConfigDir)
}

/// Atomic TOML profile configuration store isolated to a single resolved profiles directory.
#[derive(Debug, Clone)]
pub struct ConfigStore {
    profiles_dir: PathBuf,
    storage_mode: StorageMode,
}

impl ConfigStore {
    /// Creates a [`ConfigStore`] bound directly to `profiles_dir` in [`StorageMode::Override`].
    pub fn with_dir(profiles_dir: impl Into<PathBuf>) -> Self {
        Self {
            profiles_dir: profiles_dir.into(),
            storage_mode: StorageMode::Override,
        }
    }

    /// Creates a [`ConfigStore`] by resolving `inputs` via [`resolve_profiles_dir`].
    pub fn from_inputs(inputs: &ProfileRootInputs) -> Result<Self, ConfigError> {
        let resolved = resolve_profiles_dir(inputs)?;
        Ok(Self {
            profiles_dir: resolved.path,
            storage_mode: resolved.mode,
        })
    }

    /// Creates a [`ConfigStore`] from the host runtime environment and optional explicit override.
    pub fn from_environment(override_dir: Option<PathBuf>) -> Result<Self, ConfigError> {
        let exe_dir = std::env::current_exe()
            .ok()
            .and_then(|path| path.parent().map(Path::to_path_buf));

        #[cfg(windows)]
        let appdata_dir = std::env::var_os("APPDATA")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from);
        #[cfg(not(windows))]
        let appdata_dir = None;

        let xdg_config_home = std::env::var_os("XDG_CONFIG_HOME")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from);
        let home_dir = std::env::var_os("HOME")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from);

        let inputs = ProfileRootInputs {
            override_dir,
            exe_dir,
            appdata_dir,
            xdg_config_home,
            home_dir,
        };
        Self::from_inputs(&inputs)
    }

    /// Returns the resolved profiles directory path.
    pub fn profiles_dir(&self) -> &Path {
        &self.profiles_dir
    }

    /// Returns the active [`StorageMode`] selected for this store.
    pub fn storage_mode(&self) -> StorageMode {
        self.storage_mode
    }

    /// Atomically persists `config` as `<profiles_dir>/<profile_name>.toml`.
    pub fn save_profile(
        &self,
        _profile_name: &str,
        _config: &AppConfig,
    ) -> Result<PathBuf, ConfigError> {
        Err(ConfigError::Io {
            action: "save_profile stub",
            kind: ErrorKind::Unsupported,
        })
    }

    /// Loads and validates `<profiles_dir>/<profile_name>.toml`.
    pub fn load_profile(&self, _profile_name: &str) -> Result<AppConfig, ConfigError> {
        Err(ConfigError::Io {
            action: "load_profile stub",
            kind: ErrorKind::Unsupported,
        })
    }

    /// Loads `<profiles_dir>/<profile_name>.toml` or returns normalized [`AppConfig::default`]
    /// when the profile does not yet exist on disk.
    pub fn load_or_default(&self, _profile_name: &str) -> Result<AppConfig, ConfigError> {
        Err(ConfigError::Io {
            action: "load_or_default stub",
            kind: ErrorKind::Unsupported,
        })
    }

    /// Lists valid persisted profile names in sorted lexicographical order.
    pub fn list_profiles(&self) -> Result<Vec<String>, ConfigError> {
        Err(ConfigError::Io {
            action: "list_profiles stub",
            kind: ErrorKind::Unsupported,
        })
    }

    /// Deletes `<profiles_dir>/<profile_name>.toml` after validating name and symlink guards.
    pub fn delete_profile(&self, _profile_name: &str) -> Result<(), ConfigError> {
        Err(ConfigError::Io {
            action: "delete_profile stub",
            kind: ErrorKind::Unsupported,
        })
    }
}
