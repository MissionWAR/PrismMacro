use std::fs;

use prism_protocol::{
    AppConfig, CURRENT_CONFIG_SCHEMA_VERSION, DEFAULT_GATHER_STRATEGY_ID, DEFAULT_PROFILE_NAME,
    EVENT_LOG, EVENT_SNAPSHOT, EngineSnapshot, GENERATED_TS_FILENAMES, GameplayPhase, IpcError,
    IpcErrorCode, LifecycleState, LogEvent, LogLevel, MAX_LOG_ENTRIES, MAX_SNAPSHOT_HZ,
    MacroCommand, RunMode, SNAPSHOT_MIN_INTERVAL_MS, export_all_ts_bindings,
    normalize_line_endings,
};
use tempfile::TempDir;

#[test]
fn protocol_constants_match_locked_contract() {
    assert_eq!(EVENT_SNAPSHOT, "prism://snapshot");
    assert_eq!(EVENT_LOG, "prism://log");
    assert_eq!(MAX_SNAPSHOT_HZ, 10);
    assert_eq!(SNAPSHOT_MIN_INTERVAL_MS, 100);
    assert_eq!(MAX_LOG_ENTRIES, 500);
    assert_eq!(CURRENT_CONFIG_SCHEMA_VERSION, 1);
    assert_eq!(DEFAULT_PROFILE_NAME, "default");
    assert_eq!(DEFAULT_GATHER_STRATEGY_ID, "stub.gather.v1");
    assert_eq!(
        GENERATED_TS_FILENAMES,
        &[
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
        ]
    );
    assert_eq!(normalize_line_endings("a\r\nb\r\nc\n"), "a\nb\nc\n");
}

#[test]
fn engine_snapshot_camelcase_json_wire_contract() {
    let idle_dry = EngineSnapshot::idle(RunMode::DryRun, "default");
    assert_eq!(idle_dry.lifecycle, LifecycleState::Idle);
    assert_eq!(idle_dry.phase, GameplayPhase::Idle);
    assert_eq!(idle_dry.run_mode, RunMode::DryRun);
    assert!(idle_dry.dry_run);
    assert_eq!(idle_dry.virtual_ms, 0);
    assert_eq!(idle_dry.tick_count, 0);
    assert_eq!(idle_dry.held_key_count, 0);
    assert_eq!(idle_dry.active_profile, "default");
    assert_eq!(idle_dry.active_strategy_id, "stub.gather.v1");

    let idle_live = EngineSnapshot::idle(RunMode::Live, "farm");
    assert!(!idle_live.dry_run);
    assert_eq!(idle_live.run_mode, RunMode::Live);
    assert_eq!(idle_live.active_profile, "farm");

    let active = EngineSnapshot {
        lifecycle: LifecycleState::Running,
        phase: GameplayPhase::Gathering,
        run_mode: RunMode::DryRun,
        dry_run: true,
        virtual_ms: 12_345,
        tick_count: 99,
        held_key_count: 2,
        active_profile: "pine".to_owned(),
        active_strategy_id: "stub.gather.v1".to_owned(),
    };

    let json_value = serde_json::to_value(&active).expect("serialize EngineSnapshot");
    let obj = json_value.as_object().expect("EngineSnapshot JSON object");
    assert_eq!(
        obj.get("lifecycle").and_then(|v| v.as_str()),
        Some("Running")
    );
    assert_eq!(obj.get("phase").and_then(|v| v.as_str()), Some("Gathering"));
    assert_eq!(obj.get("runMode").and_then(|v| v.as_str()), Some("DryRun"));
    assert_eq!(obj.get("dryRun").and_then(|v| v.as_bool()), Some(true));
    assert_eq!(obj.get("virtualMs").and_then(|v| v.as_u64()), Some(12_345));
    assert_eq!(obj.get("tickCount").and_then(|v| v.as_u64()), Some(99));
    assert_eq!(obj.get("heldKeyCount").and_then(|v| v.as_u64()), Some(2));
    assert_eq!(
        obj.get("activeProfile").and_then(|v| v.as_str()),
        Some("pine")
    );
    assert_eq!(
        obj.get("activeStrategyId").and_then(|v| v.as_str()),
        Some("stub.gather.v1")
    );
    assert!(obj.get("run_mode").is_none(), "expected camelCase keys");

    let round_trip: EngineSnapshot =
        serde_json::from_value(json_value).expect("deserialize EngineSnapshot");
    assert_eq!(round_trip, active);
}

#[test]
fn ipc_error_and_error_code_envelope_contract() {
    let cases = [
        (IpcErrorCode::InvalidState, "INVALID_STATE"),
        (IpcErrorCode::InvalidProfileName, "INVALID_PROFILE_NAME"),
        (IpcErrorCode::ProfileNotFound, "PROFILE_NOT_FOUND"),
        (IpcErrorCode::ConfigIoError, "CONFIG_IO_ERROR"),
        (IpcErrorCode::ConfigParseError, "CONFIG_PARSE_ERROR"),
        (IpcErrorCode::UnsupportedInPhase, "UNSUPPORTED_IN_PHASE"),
        (IpcErrorCode::BackendUnavailable, "BACKEND_UNAVAILABLE"),
        (IpcErrorCode::InternalError, "INTERNAL_ERROR"),
    ];

    for (code, expected) in cases {
        assert_eq!(code.to_string(), expected);
        let serialized = serde_json::to_value(code).expect("serialize IpcErrorCode");
        assert_eq!(serialized.as_str(), Some(expected));
        let deserialized: IpcErrorCode =
            serde_json::from_value(serialized).expect("deserialize IpcErrorCode");
        assert_eq!(deserialized, code);
    }

    let err = IpcError::new(
        IpcErrorCode::InvalidProfileName,
        "Profile name contains unsupported characters",
    )
    .with_details("Only ASCII letters, digits, '-' and '_' are allowed.");
    assert_eq!(
        err.to_string(),
        "INVALID_PROFILE_NAME: Profile name contains unsupported characters"
    );

    let serialized = serde_json::to_value(&err).expect("serialize IpcError");
    let round_trip: IpcError = serde_json::from_value(serialized).expect("deserialize IpcError");
    assert_eq!(round_trip, err);

    let without_details: IpcError = serde_json::from_str(
        r#"{"code":"BACKEND_UNAVAILABLE","message":"Engine supervisor is not connected"}"#,
    )
    .expect("deserialize IpcError without details");
    assert_eq!(without_details.code, IpcErrorCode::BackendUnavailable);
    assert_eq!(without_details.details, None);
}

#[test]
fn log_event_and_log_level_wire_contract() {
    let levels = [
        (LogLevel::Trace, "Trace"),
        (LogLevel::Debug, "Debug"),
        (LogLevel::Info, "Info"),
        (LogLevel::Warn, "Warn"),
        (LogLevel::Error, "Error"),
    ];
    for (level, expected) in levels {
        let value = serde_json::to_value(level).expect("serialize LogLevel");
        assert_eq!(value.as_str(), Some(expected));
    }

    let event = LogEvent::new(
        42_000,
        LogLevel::Warn,
        "prism_core::engine",
        "Focus lost; releasing held keys",
    );
    let json_value = serde_json::to_value(&event).expect("serialize LogEvent");
    let obj = json_value.as_object().expect("LogEvent JSON object");
    assert_eq!(
        obj.get("timestampMs").and_then(|v| v.as_u64()),
        Some(42_000)
    );
    assert_eq!(obj.get("level").and_then(|v| v.as_str()), Some("Warn"));
    assert_eq!(
        obj.get("target").and_then(|v| v.as_str()),
        Some("prism_core::engine")
    );
    assert_eq!(
        obj.get("message").and_then(|v| v.as_str()),
        Some("Focus lost; releasing held keys")
    );
    assert!(obj.get("timestamp_ms").is_none(), "expected camelCase keys");

    let round_trip: LogEvent = serde_json::from_value(json_value).expect("deserialize LogEvent");
    assert_eq!(round_trip, event);
}

#[test]
fn app_config_json_and_toml_forward_compatible_contract() {
    let defaults = AppConfig::default();
    assert_eq!(defaults.schema_version, 1);
    assert_eq!(defaults.profile_name, "default");
    assert_eq!(defaults.base_movespeed, 28.0);
    assert_eq!(defaults.hive_slot, None);
    assert_eq!(defaults.gather_strategy_id, "stub.gather.v1");
    assert!(defaults.auto_pause_on_focus_loss);
    assert_eq!(defaults.max_log_entries, 500);

    let custom = AppConfig {
        schema_version: 1,
        profile_name: "pine-tree".to_owned(),
        base_movespeed: 31.5,
        hive_slot: Some(3),
        gather_strategy_id: "stub.gather.v1".to_owned(),
        auto_pause_on_focus_loss: false,
        max_log_entries: 250,
    };

    let json_value = serde_json::to_value(&custom).expect("serialize AppConfig JSON");
    assert_eq!(
        json_value.get("profileName").and_then(|v| v.as_str()),
        Some("pine-tree")
    );
    let json_round_trip: AppConfig =
        serde_json::from_value(json_value).expect("deserialize AppConfig JSON");
    assert_eq!(json_round_trip, custom);

    let toml_text = toml::to_string_pretty(&custom).expect("serialize AppConfig TOML");
    let toml_round_trip: AppConfig =
        toml::from_str(&toml_text).expect("deserialize AppConfig TOML");
    assert_eq!(toml_round_trip, custom);

    let from_empty: AppConfig = toml::from_str("").expect("deserialize empty TOML with defaults");
    assert_eq!(from_empty, defaults);

    let from_future: AppConfig = toml::from_str(
        r#"
profileName = "future-profile"
futureExperimentalFlag = true
"#,
    )
    .expect("deserialize TOML with unknown future key");
    assert_eq!(from_future.profile_name, "future-profile");
    assert_eq!(from_future.schema_version, 1);
    assert_eq!(from_future.base_movespeed, 28.0);
    assert!(from_future.auto_pause_on_focus_loss);
    assert_eq!(from_future.max_log_entries, 500);
}

#[test]
fn macro_command_adjacently_tagged_strict_contract() {
    let start_json = serde_json::to_string(&MacroCommand::Start).expect("serialize Start");
    assert_eq!(start_json, r#"{"kind":"start"}"#);

    let update_cmd = MacroCommand::UpdateConfig(AppConfig::default());
    let update_value = serde_json::to_value(&update_cmd).expect("serialize UpdateConfig");
    let update_obj = update_value.as_object().expect("UpdateConfig JSON object");
    assert_eq!(
        update_obj.get("kind").and_then(|v| v.as_str()),
        Some("updateConfig")
    );
    assert!(
        update_obj
            .get("payload")
            .and_then(|v| v.as_object())
            .is_some(),
        "UpdateConfig must carry payload object"
    );

    let all_variants = [
        MacroCommand::Start,
        MacroCommand::Pause,
        MacroCommand::Resume,
        MacroCommand::Stop,
        update_cmd,
    ];
    for variant in all_variants {
        let encoded = serde_json::to_string(&variant).expect("encode MacroCommand");
        let decoded: MacroCommand = serde_json::from_str(&encoded).expect("decode MacroCommand");
        assert_eq!(decoded, variant);
    }

    let unexpected_field =
        serde_json::from_str::<MacroCommand>(r#"{"kind":"start","unexpected":123}"#);
    assert!(
        unexpected_field.is_err(),
        "MacroCommand must reject unknown top-level fields"
    );
}

#[test]
fn export_all_ts_bindings_writes_ten_number_typed_files_to_tempdir() {
    let temp = TempDir::new().expect("create tempdir");
    export_all_ts_bindings(temp.path()).expect("export ts bindings");

    let mut actual_files: Vec<String> = fs::read_dir(temp.path())
        .expect("read tempdir")
        .map(|entry| {
            entry
                .expect("dir entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    actual_files.sort();

    let expected_files: Vec<String> = GENERATED_TS_FILENAMES
        .iter()
        .map(|name| (*name).to_owned())
        .collect();
    assert_eq!(actual_files, expected_files);
    assert_eq!(actual_files.len(), 10);

    for filename in &actual_files {
        let raw = fs::read_to_string(temp.path().join(filename)).expect("read generated ts");
        assert!(
            !raw.contains("bigint"),
            "generated {filename} must not contain bigint:\n{raw}"
        );
    }

    let snapshot_ts =
        fs::read_to_string(temp.path().join("EngineSnapshot.ts")).expect("read EngineSnapshot.ts");
    assert!(
        snapshot_ts.contains("virtualMs: number"),
        "EngineSnapshot.ts missing virtualMs: number:\n{snapshot_ts}"
    );
    assert!(
        snapshot_ts.contains("tickCount: number"),
        "EngineSnapshot.ts missing tickCount: number:\n{snapshot_ts}"
    );

    let error_code_ts =
        fs::read_to_string(temp.path().join("IpcErrorCode.ts")).expect("read IpcErrorCode.ts");
    assert!(
        error_code_ts.contains("\"INVALID_PROFILE_NAME\""),
        "IpcErrorCode.ts missing INVALID_PROFILE_NAME:\n{error_code_ts}"
    );

    let command_ts =
        fs::read_to_string(temp.path().join("MacroCommand.ts")).expect("read MacroCommand.ts");
    assert!(
        command_ts.contains("\"kind\": \"updateConfig\""),
        "MacroCommand.ts missing adjacently tagged updateConfig:\n{command_ts}"
    );
}
