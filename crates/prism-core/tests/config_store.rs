use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use prism_core::{
    APP_DATA_DIR_NAME, ConfigError, ConfigStore, MAX_PROFILE_FILE_BYTES, MAX_PROFILE_NAME_LEN,
    PORTABLE_DIR_NAME, PORTABLE_FLAG_FILENAME, PROFILES_SUBDIR_NAME, ProfileRootInputs,
    StorageMode, resolve_profiles_dir, validate_profile_name,
};
use prism_protocol::{AppConfig, CURRENT_CONFIG_SCHEMA_VERSION, IpcError, IpcErrorCode};
use tempfile::TempDir;

#[test]
fn config_store_accepts_valid_profile_names() {
    let max_len_name = "A".repeat(MAX_PROFILE_NAME_LEN);
    for valid in ["default", "Blue_Hive-2026", "a", max_len_name.as_str()] {
        assert!(
            validate_profile_name(valid).is_ok(),
            "expected valid profile name '{valid}' to be accepted"
        );
    }
}

#[test]
fn config_store_rejects_traversal_and_malformed_profile_names() {
    let too_long = "x".repeat(MAX_PROFILE_NAME_LEN + 1);
    let invalid_cases = [
        "",
        too_long.as_str(),
        ".",
        "..",
        "../secret",
        "..\\secret",
        "nested/profile",
        "nested\\profile",
        "default.toml",
        "with space",
        "bad\0nul",
        "C:drive",
        "stream:ads",
        "pröfile",
    ];

    // Also prove valid names aren't rejected by a broken always-Err stub.
    assert!(
        validate_profile_name("valid_name-1").is_ok(),
        "baseline valid profile name must be accepted"
    );

    for invalid in invalid_cases {
        let err = validate_profile_name(invalid).expect_err(&format!(
            "expected invalid profile name '{invalid:?}' to be rejected"
        ));
        assert!(
            matches!(err, ConfigError::InvalidProfileName { .. }),
            "expected InvalidProfileName for '{invalid:?}', got {err:?}"
        );
    }
}

#[test]
fn config_store_rejects_windows_reserved_device_names() {
    let reserved = [
        "CON", "con", "PRN", "AUX", "NUL", "COM1", "com9", "LPT1", "lpt9",
    ];
    for name in reserved {
        let err = validate_profile_name(name).expect_err(&format!(
            "expected Windows reserved DOS device name '{name}' to be rejected"
        ));
        assert!(
            matches!(err, ConfigError::InvalidProfileName { .. }),
            "expected InvalidProfileName for '{name}', got {err:?}"
        );
    }

    for allowed_lookalike in ["config", "console", "COM10", "null_profile"] {
        assert!(
            validate_profile_name(allowed_lookalike).is_ok(),
            "expected non-reserved lookalike '{allowed_lookalike}' to be accepted"
        );
    }
}

#[test]
fn config_store_precedence_override_beats_portable_and_standard() {
    let sandbox = TempDir::new().expect("create tempdir");
    let custom_dir = sandbox.path().join("custom_profiles");
    let exe_dir = sandbox.path().join("exe");
    let appdata_dir = sandbox.path().join("appdata");
    fs::create_dir_all(&exe_dir).expect("create exe_dir");
    fs::create_dir_all(&appdata_dir).expect("create appdata_dir");
    fs::write(exe_dir.join(PORTABLE_FLAG_FILENAME), b"").expect("write portable.flag");

    let resolved = resolve_profiles_dir(&ProfileRootInputs {
        override_dir: Some(custom_dir.clone()),
        exe_dir: Some(exe_dir),
        appdata_dir: Some(appdata_dir),
        xdg_config_home: None,
        home_dir: None,
    })
    .expect("override should resolve");

    assert_eq!(resolved.mode, StorageMode::Override);
    assert_eq!(resolved.path, custom_dir);
}

#[test]
fn config_store_precedence_portable_flag_switches_to_portable_profiles() {
    let sandbox = TempDir::new().expect("create tempdir");
    let exe_dir = sandbox.path().join("exe");
    let appdata_dir = sandbox.path().join("appdata");
    fs::create_dir_all(&exe_dir).expect("create exe_dir");
    fs::create_dir_all(&appdata_dir).expect("create appdata_dir");

    let flag_path = exe_dir.join(PORTABLE_FLAG_FILENAME);
    fs::write(&flag_path, b"portable").expect("create portable.flag file");

    let portable = resolve_profiles_dir(&ProfileRootInputs {
        override_dir: None,
        exe_dir: Some(exe_dir.clone()),
        appdata_dir: Some(appdata_dir.clone()),
        xdg_config_home: None,
        home_dir: None,
    })
    .expect("portable.flag file should select portable mode");

    assert_eq!(portable.mode, StorageMode::Portable);
    assert_eq!(
        portable.path,
        exe_dir.join(PORTABLE_DIR_NAME).join(PROFILES_SUBDIR_NAME)
    );

    // Absent portable.flag falls through to Standard.
    fs::remove_file(&flag_path).expect("remove portable.flag");
    let absent = resolve_profiles_dir(&ProfileRootInputs {
        override_dir: None,
        exe_dir: Some(exe_dir.clone()),
        appdata_dir: Some(appdata_dir.clone()),
        xdg_config_home: None,
        home_dir: None,
    })
    .expect("absent portable.flag should fall through to standard");

    assert_eq!(absent.mode, StorageMode::Standard);
    assert_eq!(
        absent.path,
        appdata_dir
            .join(APP_DATA_DIR_NAME)
            .join(PROFILES_SUBDIR_NAME)
    );

    // A directory named portable.flag (not a regular file) must NOT enable portable mode.
    fs::create_dir(&flag_path).expect("create directory named portable.flag");
    let flag_is_dir = resolve_profiles_dir(&ProfileRootInputs {
        override_dir: None,
        exe_dir: Some(exe_dir),
        appdata_dir: Some(appdata_dir.clone()),
        xdg_config_home: None,
        home_dir: None,
    })
    .expect("directory portable.flag should fall through to standard");

    assert_eq!(flag_is_dir.mode, StorageMode::Standard);
    assert_eq!(
        flag_is_dir.path,
        appdata_dir
            .join(APP_DATA_DIR_NAME)
            .join(PROFILES_SUBDIR_NAME)
    );
}

#[test]
fn config_store_precedence_standard_appdata_xdg_and_home_fallbacks() {
    let sandbox = TempDir::new().expect("create tempdir");
    let appdata_dir = sandbox.path().join("appdata");
    let xdg_dir = sandbox.path().join("xdg");
    let home_dir = sandbox.path().join("home");

    let from_appdata = resolve_profiles_dir(&ProfileRootInputs {
        override_dir: None,
        exe_dir: None,
        appdata_dir: Some(appdata_dir.clone()),
        xdg_config_home: Some(xdg_dir.clone()),
        home_dir: Some(home_dir.clone()),
    })
    .expect("appdata should resolve");
    assert_eq!(from_appdata.mode, StorageMode::Standard);
    assert_eq!(
        from_appdata.path,
        appdata_dir
            .join(APP_DATA_DIR_NAME)
            .join(PROFILES_SUBDIR_NAME)
    );

    let from_xdg = resolve_profiles_dir(&ProfileRootInputs {
        override_dir: None,
        exe_dir: None,
        appdata_dir: None,
        xdg_config_home: Some(xdg_dir.clone()),
        home_dir: Some(home_dir.clone()),
    })
    .expect("xdg should resolve");
    assert_eq!(from_xdg.mode, StorageMode::Standard);
    assert_eq!(
        from_xdg.path,
        xdg_dir.join(APP_DATA_DIR_NAME).join(PROFILES_SUBDIR_NAME)
    );

    let from_home = resolve_profiles_dir(&ProfileRootInputs {
        override_dir: None,
        exe_dir: None,
        appdata_dir: None,
        xdg_config_home: None,
        home_dir: Some(home_dir.clone()),
    })
    .expect("home should resolve");
    assert_eq!(from_home.mode, StorageMode::Standard);
    assert_eq!(
        from_home.path,
        home_dir
            .join(".config")
            .join(APP_DATA_DIR_NAME)
            .join(PROFILES_SUBDIR_NAME)
    );

    let unresolvable_none = resolve_profiles_dir(&ProfileRootInputs::default());
    assert!(matches!(
        unresolvable_none,
        Err(ConfigError::UnresolvableConfigDir)
    ));

    let unresolvable_empty = resolve_profiles_dir(&ProfileRootInputs {
        override_dir: Some(PathBuf::new()),
        exe_dir: Some(PathBuf::new()),
        appdata_dir: Some(PathBuf::new()),
        xdg_config_home: Some(PathBuf::new()),
        home_dir: Some(PathBuf::new()),
    });
    assert!(matches!(
        unresolvable_empty,
        Err(ConfigError::UnresolvableConfigDir)
    ));
}

#[test]
fn config_store_save_and_load_round_trip_creates_dir_and_normalizes_name() {
    let sandbox = TempDir::new().expect("create tempdir");
    let nested_dir = sandbox.path().join("deep").join("profiles");
    assert!(!nested_dir.exists());

    let store = ConfigStore::with_dir(&nested_dir);
    assert_eq!(store.storage_mode(), StorageMode::Override);
    assert_eq!(store.profiles_dir(), nested_dir.as_path());

    let custom = AppConfig {
        schema_version: CURRENT_CONFIG_SCHEMA_VERSION,
        profile_name: "stale_different_name".to_owned(),
        base_movespeed: 34.5,
        hive_slot: Some(4),
        auto_pause_on_focus_loss: false,
        max_log_entries: 250,
        ..AppConfig::default()
    };

    let saved_path = store
        .save_profile("blue_hive", &custom)
        .expect("save_profile should create dir and persist pretty TOML");
    assert_eq!(saved_path, nested_dir.join("blue_hive.toml"));
    assert!(saved_path.is_file());

    let raw_toml = fs::read_to_string(&saved_path).expect("read persisted TOML");
    assert!(raw_toml.contains("profileName = \"blue_hive\""));
    assert!(raw_toml.ends_with('\n'));

    let loaded = store
        .load_profile("blue_hive")
        .expect("load_profile should return normalized config");
    let expected = AppConfig {
        profile_name: "blue_hive".to_owned(),
        ..custom
    };
    assert_eq!(loaded, expected);
}

#[test]
fn config_store_atomic_overwrite_replaces_existing_without_temp_files() {
    let sandbox = TempDir::new().expect("create tempdir");
    let profiles_dir = sandbox.path().join("profiles");
    let store = ConfigStore::with_dir(&profiles_dir);

    let first = AppConfig {
        base_movespeed: 28.0,
        hive_slot: Some(1),
        ..AppConfig::default()
    };
    store
        .save_profile("default", &first)
        .expect("initial save should succeed");

    let second = AppConfig {
        base_movespeed: 37.25,
        hive_slot: Some(6),
        ..AppConfig::default()
    };
    store
        .save_profile("default", &second)
        .expect("atomic overwrite should replace existing profile");

    let loaded = store
        .load_profile("default")
        .expect("reloading overwritten profile should succeed");
    assert_eq!(loaded.base_movespeed, 37.25);
    assert_eq!(loaded.hive_slot, Some(6));
    assert_eq!(loaded.profile_name, "default");

    let entries: Vec<String> = fs::read_dir(&profiles_dir)
        .expect("read profiles_dir")
        .map(|e| {
            e.expect("dir entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    assert_eq!(
        entries,
        vec!["default.toml".to_owned()],
        "atomic overwrite must leave zero leftover temp files"
    );
}

#[test]
fn config_store_portable_flag_routes_disk_io_away_from_appdata() {
    let sandbox = TempDir::new().expect("create tempdir");
    let exe_dir = sandbox.path().join("exe");
    let appdata_dir = sandbox.path().join("appdata");
    fs::create_dir_all(&exe_dir).expect("create exe_dir");
    fs::create_dir_all(&appdata_dir).expect("create appdata_dir");

    let flag_path = exe_dir.join(PORTABLE_FLAG_FILENAME);
    fs::write(&flag_path, b"").expect("create portable.flag");

    let inputs = ProfileRootInputs {
        override_dir: None,
        exe_dir: Some(exe_dir.clone()),
        appdata_dir: Some(appdata_dir.clone()),
        xdg_config_home: None,
        home_dir: None,
    };

    let portable_store = ConfigStore::from_inputs(&inputs).expect("resolve portable store");
    assert_eq!(portable_store.storage_mode(), StorageMode::Portable);

    let cfg = AppConfig {
        base_movespeed: 31.5,
        ..AppConfig::default()
    };
    portable_store
        .save_profile("usb_run", &cfg)
        .expect("save into portable profiles dir");

    assert!(
        exe_dir
            .join(PORTABLE_DIR_NAME)
            .join(PROFILES_SUBDIR_NAME)
            .join("usb_run.toml")
            .is_file()
    );
    assert_eq!(
        portable_store
            .list_profiles()
            .expect("list portable profiles"),
        vec!["usb_run".to_owned()]
    );
    assert_eq!(
        portable_store
            .load_profile("usb_run")
            .expect("load portable profile")
            .base_movespeed,
        31.5
    );
    assert!(
        !appdata_dir
            .join(APP_DATA_DIR_NAME)
            .join(PROFILES_SUBDIR_NAME)
            .exists(),
        "portable mode must never create or mutate AppData profiles"
    );

    // Removing portable.flag switches a fresh ConfigStore to Standard AppData mode.
    fs::remove_file(&flag_path).expect("remove portable.flag");
    let standard_store = ConfigStore::from_inputs(&inputs).expect("resolve standard store");
    assert_eq!(standard_store.storage_mode(), StorageMode::Standard);
    assert_eq!(
        standard_store.profiles_dir(),
        appdata_dir
            .join(APP_DATA_DIR_NAME)
            .join(PROFILES_SUBDIR_NAME)
            .as_path()
    );
    assert!(
        standard_store
            .list_profiles()
            .expect("list standard profiles before creation")
            .is_empty()
    );
    standard_store
        .save_profile("desktop_run", &AppConfig::default())
        .expect("save into standard appdata profiles dir");
    assert!(
        appdata_dir
            .join(APP_DATA_DIR_NAME)
            .join(PROFILES_SUBDIR_NAME)
            .join("desktop_run.toml")
            .is_file()
    );
}

#[test]
fn config_store_list_profiles_sorted_and_filters_non_profile_entries() {
    let sandbox = TempDir::new().expect("create tempdir");
    let profiles_dir = sandbox.path().join("profiles");
    let store = ConfigStore::with_dir(&profiles_dir);

    assert_eq!(
        store
            .list_profiles()
            .expect("missing directory should list empty"),
        Vec::<String>::new()
    );

    for name in ["zeta", "alpha", "mid_1"] {
        store
            .save_profile(name, &AppConfig::default())
            .expect("save valid profile");
    }
    fs::write(profiles_dir.join("notes.txt"), b"not a profile").expect("write notes.txt");
    fs::create_dir(profiles_dir.join("subdir.toml")).expect("create subdir.toml");
    fs::write(profiles_dir.join("bad name.toml"), b"schemaVersion = 1")
        .expect("write invalid-stem file");

    let listed = store.list_profiles().expect("list filtered profiles");
    assert_eq!(
        listed,
        vec!["alpha".to_owned(), "mid_1".to_owned(), "zeta".to_owned()]
    );
}

#[test]
fn config_store_load_or_default_and_delete_profile_semantics() {
    let sandbox = TempDir::new().expect("create tempdir");
    let profiles_dir = sandbox.path().join("profiles");
    let store = ConfigStore::with_dir(&profiles_dir);

    let fresh = store
        .load_or_default("fresh_run")
        .expect("load_or_default should synthesize defaults for missing profile");
    assert_eq!(fresh.profile_name, "fresh_run");
    assert_eq!(fresh.schema_version, CURRENT_CONFIG_SCHEMA_VERSION);
    assert!(
        !profiles_dir.join("fresh_run.toml").exists(),
        "load_or_default must not write to disk"
    );

    let bad_load = store.load_or_default("../escape");
    assert!(matches!(
        bad_load,
        Err(ConfigError::InvalidProfileName { .. })
    ));

    store
        .save_profile("alpha", &AppConfig::default())
        .expect("save alpha");
    assert!(profiles_dir.join("alpha.toml").is_file());

    store
        .delete_profile("alpha")
        .expect("delete existing alpha should succeed");
    assert!(!profiles_dir.join("alpha.toml").exists());

    let second_delete = store.delete_profile("alpha");
    assert!(matches!(
        second_delete,
        Err(ConfigError::NotFound { ref profile }) if profile == "alpha"
    ));

    let bad_delete = store.delete_profile("../escape");
    assert!(matches!(
        bad_delete,
        Err(ConfigError::InvalidProfileName { .. })
    ));
}

#[test]
fn config_store_rejects_corrupt_oversized_and_future_schema_profiles() {
    let sandbox = TempDir::new().expect("create tempdir");
    let profiles_dir = sandbox.path().join("profiles");
    fs::create_dir_all(&profiles_dir).expect("create profiles_dir");
    let store = ConfigStore::with_dir(&profiles_dir);

    // 1. Corrupt TOML -> ConfigError::Parse
    fs::write(
        profiles_dir.join("corrupt.toml"),
        "baseMovespeed = [not valid",
    )
    .expect("write corrupt toml");
    let parse_err = store.load_profile("corrupt");
    assert!(matches!(
        parse_err,
        Err(ConfigError::Parse { ref profile, .. }) if profile == "corrupt"
    ));

    // 2. Oversized (> 1 MiB) -> ConfigError::FileTooLarge
    let oversized = vec![b' '; (MAX_PROFILE_FILE_BYTES as usize) + 1];
    fs::write(profiles_dir.join("huge.toml"), &oversized).expect("write oversized file");
    let size_err = store.load_profile("huge");
    assert!(matches!(
        size_err,
        Err(ConfigError::FileTooLarge {
            ref profile,
            bytes,
            max_bytes
        }) if profile == "huge"
            && bytes == MAX_PROFILE_FILE_BYTES + 1
            && max_bytes == MAX_PROFILE_FILE_BYTES
    ));

    // 3. Future schemaVersion = 99 and invalid schemaVersion = 0 -> UnsupportedSchemaVersion
    fs::write(profiles_dir.join("future.toml"), "schemaVersion = 99\n")
        .expect("write future schema");
    let future_err = store.load_profile("future");
    assert!(matches!(
        future_err,
        Err(ConfigError::UnsupportedSchemaVersion {
            ref profile,
            found: 99,
            max_supported
        }) if profile == "future" && max_supported == CURRENT_CONFIG_SCHEMA_VERSION
    ));

    fs::write(profiles_dir.join("zero_schema.toml"), "schemaVersion = 0\n")
        .expect("write zero schema");
    let zero_err = store.load_profile("zero_schema");
    assert!(matches!(
        zero_err,
        Err(ConfigError::UnsupportedSchemaVersion {
            ref profile,
            found: 0,
            max_supported
        }) if profile == "zero_schema" && max_supported == CURRENT_CONFIG_SCHEMA_VERSION
    ));

    // 4. Forward compatibility: empty v1 file and v1 file with extra unknown future key both succeed
    fs::write(profiles_dir.join("empty_v1.toml"), "").expect("write empty v1 toml");
    let empty_loaded = store
        .load_profile("empty_v1")
        .expect("empty v1 file should use AppConfig defaults");
    assert_eq!(empty_loaded.profile_name, "empty_v1");
    assert_eq!(empty_loaded.schema_version, CURRENT_CONFIG_SCHEMA_VERSION);
    assert_eq!(
        empty_loaded.base_movespeed,
        AppConfig::default().base_movespeed
    );

    fs::write(
        profiles_dir.join("forward_v1.toml"),
        "schemaVersion = 1\nbaseMovespeed = 32.0\nfutureAiToggle = true\n",
    )
    .expect("write forward-compat v1 toml");
    let forward_loaded = store
        .load_profile("forward_v1")
        .expect("v1 file with extra unknown future key should load cleanly");
    assert_eq!(forward_loaded.profile_name, "forward_v1");
    assert_eq!(forward_loaded.base_movespeed, 32.0);
}

fn assert_ipc_error_sanitized(ipc: &IpcError, expected_code: IpcErrorCode, forbidden_path: &Path) {
    assert_eq!(ipc.code, expected_code);
    assert!(
        !ipc.message.trim().is_empty(),
        "IpcError message must be non-empty"
    );

    let forbidden_str = forbidden_path.to_string_lossy();
    assert!(
        !ipc.message.contains(forbidden_str.as_ref()),
        "IpcError message leaked host path '{forbidden_str}': {}",
        ipc.message
    );
    if let Some(details) = &ipc.details {
        assert!(
            !details.contains(forbidden_str.as_ref()),
            "IpcError details leaked host path '{forbidden_str}': {details}"
        );
    }
}

#[test]
fn config_store_ipc_error_conversion_is_sanitized_and_never_leaks_paths() {
    let sandbox = TempDir::new().expect("create tempdir");
    let profiles_dir = sandbox.path().join("secret_host_user_dir");
    fs::create_dir_all(&profiles_dir).expect("create profiles_dir");
    let store = ConfigStore::from_environment(Some(profiles_dir.clone()))
        .expect("from_environment with override should succeed");
    assert_eq!(store.storage_mode(), StorageMode::Override);

    // Trigger real ConfigStore failures backed by sandboxed paths and verify zero path leakage.
    let missing_ipc: IpcError = store
        .load_profile("missing_one")
        .expect_err("missing profile should fail")
        .into();
    assert_ipc_error_sanitized(&missing_ipc, IpcErrorCode::ProfileNotFound, sandbox.path());

    let traversal_ipc: IpcError = store
        .load_profile("../etc/passwd")
        .expect_err("traversal should fail")
        .into();
    assert_ipc_error_sanitized(
        &traversal_ipc,
        IpcErrorCode::InvalidProfileName,
        sandbox.path(),
    );

    fs::write(profiles_dir.join("broken.toml"), "invalid = [").expect("write broken toml");
    let parse_ipc: IpcError = store
        .load_profile("broken")
        .expect_err("corrupt TOML should fail")
        .into();
    assert_ipc_error_sanitized(&parse_ipc, IpcErrorCode::ConfigParseError, sandbox.path());

    fs::create_dir(profiles_dir.join("dir_target.toml")).expect("create dir target");
    let dir_io_ipc: IpcError = store
        .save_profile("dir_target", &AppConfig::default())
        .expect_err("saving over a directory target should fail")
        .into();
    assert_ipc_error_sanitized(&dir_io_ipc, IpcErrorCode::ConfigIoError, sandbox.path());

    let bad_schema_save_ipc: IpcError = store
        .save_profile(
            "bad_schema",
            &AppConfig {
                schema_version: 99,
                ..AppConfig::default()
            },
        )
        .expect_err("unsupported schema version on save should fail")
        .into();
    assert_ipc_error_sanitized(
        &bad_schema_save_ipc,
        IpcErrorCode::ConfigParseError,
        sandbox.path(),
    );

    // Exhaustively assert every ConfigError enum variant maps to the expected sanitized IpcErrorCode.
    let variant_cases = [
        (
            ConfigError::InvalidProfileName {
                reason: "empty name",
            },
            IpcErrorCode::InvalidProfileName,
        ),
        (
            ConfigError::NotFound {
                profile: "ghost".to_owned(),
            },
            IpcErrorCode::ProfileNotFound,
        ),
        (
            ConfigError::SymlinkRejected {
                profile: "linked".to_owned(),
            },
            IpcErrorCode::InvalidProfileName,
        ),
        (
            ConfigError::FileTooLarge {
                profile: "huge".to_owned(),
                bytes: MAX_PROFILE_FILE_BYTES + 1,
                max_bytes: MAX_PROFILE_FILE_BYTES,
            },
            IpcErrorCode::ConfigIoError,
        ),
        (
            ConfigError::UnsupportedSchemaVersion {
                profile: "future".to_owned(),
                found: 99,
                max_supported: CURRENT_CONFIG_SCHEMA_VERSION,
            },
            IpcErrorCode::ConfigParseError,
        ),
        (
            ConfigError::Parse {
                profile: "broken".to_owned(),
                detail: "unexpected token".to_owned(),
            },
            IpcErrorCode::ConfigParseError,
        ),
        (
            ConfigError::Serialize {
                profile: "broken".to_owned(),
                detail: "unsupported value".to_owned(),
            },
            IpcErrorCode::ConfigParseError,
        ),
        (
            ConfigError::Io {
                action: "read profile file",
                kind: ErrorKind::PermissionDenied,
            },
            IpcErrorCode::ConfigIoError,
        ),
        (
            ConfigError::Persist {
                profile: "locked".to_owned(),
                kind: ErrorKind::PermissionDenied,
            },
            IpcErrorCode::ConfigIoError,
        ),
        (
            ConfigError::UnresolvableConfigDir,
            IpcErrorCode::ConfigIoError,
        ),
    ];

    for (err, expected_code) in variant_cases {
        let ipc: IpcError = err.into();
        assert_ipc_error_sanitized(&ipc, expected_code, sandbox.path());
    }
}

#[test]
fn config_store_rejects_symlinked_profile_targets() {
    let sandbox = TempDir::new().expect("create tempdir");
    let profiles_dir = sandbox.path().join("profiles");
    fs::create_dir_all(&profiles_dir).expect("create profiles_dir");
    let external_secret = sandbox.path().join("external_secret.txt");
    fs::write(&external_secret, "TOP_SECRET_OUTSIDE_PROFILES").expect("write external secret");

    // Unconditionally verify SymlinkRejected -> IpcError mapping refuses disclosure.
    let symlink_ipc: IpcError = ConfigError::SymlinkRejected {
        profile: "linked".to_owned(),
    }
    .into();
    assert_ipc_error_sanitized(
        &symlink_ipc,
        IpcErrorCode::InvalidProfileName,
        sandbox.path(),
    );

    let link_path = profiles_dir.join("linked.toml");
    #[cfg(unix)]
    let symlink_created = {
        std::os::unix::fs::symlink(&external_secret, &link_path)
            .expect("create unix symlink for test");
        true
    };
    #[cfg(windows)]
    let symlink_created = match std::os::windows::fs::symlink_file(&external_secret, &link_path) {
        Ok(()) => true,
        Err(err)
            if err.kind() == ErrorKind::PermissionDenied || err.raw_os_error() == Some(1314) =>
        {
            // Unprivileged Windows host without Developer Mode cannot create file symlinks.
            false
        }
        Err(err) => panic!("unexpected error creating Windows symlink: {err}"),
    };

    if symlink_created {
        let store = ConfigStore::with_dir(&profiles_dir);

        assert!(matches!(
            store.load_profile("linked"),
            Err(ConfigError::SymlinkRejected { ref profile }) if profile == "linked"
        ));
        assert!(matches!(
            store.save_profile("linked", &AppConfig::default()),
            Err(ConfigError::SymlinkRejected { ref profile }) if profile == "linked"
        ));
        assert!(matches!(
            store.delete_profile("linked"),
            Err(ConfigError::SymlinkRejected { ref profile }) if profile == "linked"
        ));
        assert!(
            store
                .list_profiles()
                .expect("list_profiles should ignore symlinks")
                .is_empty()
        );

        let secret_after = fs::read_to_string(&external_secret).expect("read external secret");
        assert_eq!(
            secret_after, "TOP_SECRET_OUTSIDE_PROFILES",
            "symlink rejection must leave external target completely untouched"
        );
    }
}

#[test]
fn config_store_repeated_atomic_overwrites_leave_zero_temp_artifacts() {
    let sandbox = TempDir::new().expect("create tempdir");
    let profiles_dir = sandbox.path().join("profiles");
    let store = ConfigStore::with_dir(&profiles_dir);

    for step in 0..25_u32 {
        let speed = 28.0 + (step as f32) * 0.5;
        let slot = Some(((step % 6) + 1) as u8);
        let cfg = AppConfig {
            base_movespeed: speed,
            hive_slot: slot,
            max_log_entries: 100 + step * 10,
            ..AppConfig::default()
        };

        store
            .save_profile("soak_profile", &cfg)
            .expect("rapid atomic save should succeed");
        let reloaded = store
            .load_profile("soak_profile")
            .expect("reloading immediately after atomic save should succeed");
        assert_eq!(reloaded.profile_name, "soak_profile");
        assert_eq!(reloaded.base_movespeed, speed);
        assert_eq!(reloaded.hive_slot, slot);
        assert_eq!(reloaded.max_log_entries, 100 + step * 10);
    }

    let entries: Vec<String> = fs::read_dir(&profiles_dir)
        .expect("read profiles_dir after rapid soak")
        .map(|entry| {
            entry
                .expect("dir entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    assert_eq!(
        entries,
        vec!["soak_profile.toml".to_owned()],
        "25 rapid atomic overwrites must leave zero temporary files behind"
    );
}

#[test]
fn config_store_rejects_non_finite_non_positive_movespeed_and_zero_log_cap() {
    let sandbox = TempDir::new().expect("create tempdir");
    let profiles_dir = sandbox.path().join("profiles");
    let store = ConfigStore::with_dir(&profiles_dir);

    for bad_speed in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 0.0, -5.0] {
        let cfg = AppConfig {
            base_movespeed: bad_speed,
            ..AppConfig::default()
        };
        let err = store
            .save_profile("bad_speed", &cfg)
            .expect_err("invalid base_movespeed must be rejected on save");
        assert!(
            matches!(err, ConfigError::Parse { ref profile, .. } if profile == "bad_speed"),
            "expected ConfigError::Parse for speed {bad_speed:?}, got {err:?}"
        );
    }

    let zero_log_cfg = AppConfig {
        max_log_entries: 0,
        ..AppConfig::default()
    };
    let err = store
        .save_profile("zero_logs", &zero_log_cfg)
        .expect_err("max_log_entries == 0 must be rejected on save");
    assert!(
        matches!(err, ConfigError::Parse { ref profile, .. } if profile == "zero_logs"),
        "expected ConfigError::Parse for max_log_entries == 0, got {err:?}"
    );
    assert!(
        !profiles_dir.exists(),
        "rejected saves must not create invalid profile files on disk"
    );

    fs::create_dir_all(&profiles_dir).expect("create profiles_dir");
    let bad_toml_cases = [
        ("nan_toml", "schemaVersion = 1\nbaseMovespeed = nan\n"),
        ("inf_toml", "schemaVersion = 1\nbaseMovespeed = inf\n"),
        ("neginf_toml", "schemaVersion = 1\nbaseMovespeed = -inf\n"),
        ("zero_speed", "schemaVersion = 1\nbaseMovespeed = 0.0\n"),
        ("neg_speed", "schemaVersion = 1\nbaseMovespeed = -12.5\n"),
        ("zero_logs", "schemaVersion = 1\nmaxLogEntries = 0\n"),
    ];

    for (name, content) in bad_toml_cases {
        fs::write(profiles_dir.join(format!("{name}.toml")), content)
            .expect("write hand-edited bad TOML");
        let err = store
            .load_profile(name)
            .expect_err("invalid numeric TOML must be rejected on load");
        assert!(
            matches!(err, ConfigError::Parse { ref profile, .. } if profile == name),
            "expected ConfigError::Parse for {name}, got {err:?}"
        );
    }
}
