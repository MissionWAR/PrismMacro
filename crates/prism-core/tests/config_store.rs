use std::fs;
use std::path::PathBuf;

use prism_core::{
    APP_DATA_DIR_NAME, ConfigError, MAX_PROFILE_NAME_LEN, PORTABLE_DIR_NAME,
    PORTABLE_FLAG_FILENAME, PROFILES_SUBDIR_NAME, ProfileRootInputs, StorageMode,
    resolve_profiles_dir, validate_profile_name,
};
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
