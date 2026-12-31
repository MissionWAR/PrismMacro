//! Tauri v2 IPC command handlers matching `src/lib/ipc.ts` 1:1 (`D-14`, `D-15`, `FOUND-04`).
//!
//! Every `#[tauri::command]` delegates to a testable `handle_*` helper taking `&MacroSupervisor`
//! and returns a structured `Result<T, IpcError>` with zero host filesystem path leakage.

use prism_protocol::{AppConfig, EngineSnapshot, IpcError, IpcErrorCode};
use tauri::State;

use crate::supervisor::MacroSupervisor;

/// Core handler backing the `get_snapshot` Tauri command.
pub fn handle_get_snapshot(_supervisor: &MacroSupervisor) -> Result<EngineSnapshot, IpcError> {
    Err(IpcError::new(
        IpcErrorCode::InternalError,
        "command not yet implemented",
    ))
}

/// Core handler backing the `start_macro` Tauri command.
pub fn handle_start_macro(_supervisor: &MacroSupervisor) -> Result<EngineSnapshot, IpcError> {
    Err(IpcError::new(
        IpcErrorCode::InternalError,
        "command not yet implemented",
    ))
}

/// Core handler backing the `pause_macro` Tauri command.
pub fn handle_pause_macro(_supervisor: &MacroSupervisor) -> Result<EngineSnapshot, IpcError> {
    Err(IpcError::new(
        IpcErrorCode::InternalError,
        "command not yet implemented",
    ))
}

/// Core handler backing the `resume_macro` Tauri command.
pub fn handle_resume_macro(_supervisor: &MacroSupervisor) -> Result<EngineSnapshot, IpcError> {
    Err(IpcError::new(
        IpcErrorCode::InternalError,
        "command not yet implemented",
    ))
}

/// Core handler backing the `stop_macro` Tauri command.
pub fn handle_stop_macro(_supervisor: &MacroSupervisor) -> Result<EngineSnapshot, IpcError> {
    Err(IpcError::new(
        IpcErrorCode::InternalError,
        "command not yet implemented",
    ))
}

/// Core handler backing the `list_profiles` Tauri command.
pub fn handle_list_profiles(_supervisor: &MacroSupervisor) -> Result<Vec<String>, IpcError> {
    Err(IpcError::new(
        IpcErrorCode::InternalError,
        "command not yet implemented",
    ))
}

/// Core handler backing the `load_profile` Tauri command.
pub fn handle_load_profile(
    _supervisor: &MacroSupervisor,
    _name: &str,
) -> Result<AppConfig, IpcError> {
    Err(IpcError::new(
        IpcErrorCode::InternalError,
        "command not yet implemented",
    ))
}

/// Core handler backing the `save_profile` Tauri command.
pub fn handle_save_profile(
    _supervisor: &MacroSupervisor,
    _name: &str,
    _config: &AppConfig,
) -> Result<(), IpcError> {
    Err(IpcError::new(
        IpcErrorCode::InternalError,
        "command not yet implemented",
    ))
}

/// Returns the latest immutable [`EngineSnapshot`].
#[tauri::command]
pub fn get_snapshot(state: State<'_, MacroSupervisor>) -> Result<EngineSnapshot, IpcError> {
    handle_get_snapshot(&state)
}

/// Starts the macro engine (`Idle -> Running`).
#[tauri::command]
pub fn start_macro(state: State<'_, MacroSupervisor>) -> Result<EngineSnapshot, IpcError> {
    handle_start_macro(&state)
}

/// Pauses the macro engine (`Running -> Paused`) and releases all held inputs.
#[tauri::command]
pub fn pause_macro(state: State<'_, MacroSupervisor>) -> Result<EngineSnapshot, IpcError> {
    handle_pause_macro(&state)
}

/// Resumes the macro engine (`Paused -> Running`).
#[tauri::command]
pub fn resume_macro(state: State<'_, MacroSupervisor>) -> Result<EngineSnapshot, IpcError> {
    handle_resume_macro(&state)
}

/// Stops the macro engine (`* -> Idle`) and releases all held inputs immediately.
#[tauri::command]
pub fn stop_macro(state: State<'_, MacroSupervisor>) -> Result<EngineSnapshot, IpcError> {
    handle_stop_macro(&state)
}

/// Lists all saved profile names sorted ascending.
#[tauri::command]
pub fn list_profiles(state: State<'_, MacroSupervisor>) -> Result<Vec<String>, IpcError> {
    handle_list_profiles(&state)
}

/// Loads a validated profile configuration and applies it to the active engine.
#[tauri::command]
pub fn load_profile(
    state: State<'_, MacroSupervisor>,
    name: String,
) -> Result<AppConfig, IpcError> {
    handle_load_profile(&state, &name)
}

/// Atomically saves a validated profile configuration without exposing host paths.
#[tauri::command]
pub fn save_profile(
    state: State<'_, MacroSupervisor>,
    name: String,
    config: AppConfig,
) -> Result<(), IpcError> {
    handle_save_profile(&state, &name, &config)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;
    use std::sync::Arc;

    use prism_core::ConfigStore;
    use prism_protocol::{LifecycleState, LogEvent, RunMode};
    use tempfile::TempDir;

    use super::*;
    use crate::supervisor::TelemetrySink;
    use crate::{parse_launch_options, should_enable_single_instance};

    struct NoopTelemetrySink;

    impl TelemetrySink for NoopTelemetrySink {
        fn emit_snapshot(&self, _snapshot: &EngineSnapshot) {}
        fn emit_log(&self, _event: &LogEvent) {}
    }

    fn assert_no_host_path_leak(err: &IpcError, temp_dir: &str) {
        let mut combined = err.message.clone();
        if let Some(details) = &err.details {
            combined.push(' ');
            combined.push_str(details);
        }
        assert!(
            !combined.contains(temp_dir),
            "IpcError leaked host temp dir path: {combined}"
        );
        assert!(
            !combined.contains(":\\") && !combined.contains("/tmp/") && !combined.contains("\\Users\\"),
            "IpcError leaked raw filesystem path: {combined}"
        );
    }

    #[test]
    fn commands_delegate_all_8_handlers_and_return_ipc_error() {
        let temp = TempDir::new().unwrap();
        let temp_str = temp.path().to_string_lossy().into_owned();
        let store = ConfigStore::with_dir(temp.path().to_path_buf());
        let supervisor =
            MacroSupervisor::new(RunMode::DryRun, store, Arc::new(NoopTelemetrySink)).unwrap();

        let snap = handle_get_snapshot(&supervisor).unwrap();
        assert_eq!(snap.lifecycle, LifecycleState::Idle);
        assert!(snap.dry_run);

        let err_pause_idle = handle_pause_macro(&supervisor).unwrap_err();
        assert_eq!(err_pause_idle.code, IpcErrorCode::InvalidState);
        assert_no_host_path_leak(&err_pause_idle, &temp_str);

        let started = handle_start_macro(&supervisor).unwrap();
        assert_eq!(started.lifecycle, LifecycleState::Running);

        let paused = handle_pause_macro(&supervisor).unwrap();
        assert_eq!(paused.lifecycle, LifecycleState::Paused);
        assert_eq!(paused.held_key_count, 0);

        let resumed = handle_resume_macro(&supervisor).unwrap();
        assert_eq!(resumed.lifecycle, LifecycleState::Running);

        let stopped = handle_stop_macro(&supervisor).unwrap();
        assert_eq!(stopped.lifecycle, LifecycleState::Idle);
        assert_eq!(stopped.held_key_count, 0);

        assert_eq!(handle_list_profiles(&supervisor).unwrap(), Vec::<String>::new());

        let mut cfg = AppConfig::default();
        cfg.base_movespeed = 31.25;
        handle_save_profile(&supervisor, "red_hive", &cfg).unwrap();
        assert_eq!(
            handle_list_profiles(&supervisor).unwrap(),
            vec!["red_hive".to_owned()]
        );

        let loaded = handle_load_profile(&supervisor, "red_hive").unwrap();
        assert_eq!(loaded.profile_name, "red_hive");
        assert_eq!(loaded.base_movespeed, 31.25);

        let err_invalid = handle_load_profile(&supervisor, "../secret").unwrap_err();
        assert_eq!(err_invalid.code, IpcErrorCode::InvalidProfileName);
        assert_no_host_path_leak(&err_invalid, &temp_str);

        let err_missing = handle_load_profile(&supervisor, "does_not_exist").unwrap_err();
        assert_eq!(err_missing.code, IpcErrorCode::ProfileNotFound);
        assert_no_host_path_leak(&err_missing, &temp_str);
    }

    #[test]
    fn ipc_contract_parity_with_frontend_src_lib_ipc_ts() {
        let tauri_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let workspace_root = tauri_dir
            .parent()
            .expect("src-tauri must live under workspace root");

        let ipc_ts = fs::read_to_string(workspace_root.join("src/lib/ipc.ts")).unwrap();
        let commands_rs = fs::read_to_string(tauri_dir.join("src/commands.rs")).unwrap();
        let lib_rs = fs::read_to_string(tauri_dir.join("src/lib.rs")).unwrap();
        let supervisor_rs = fs::read_to_string(tauri_dir.join("src/supervisor.rs")).unwrap();
        let cap_json: serde_json::Value = serde_json::from_str(
            &fs::read_to_string(tauri_dir.join("capabilities/default.json")).unwrap(),
        )
        .unwrap();
        let conf_json: serde_json::Value = serde_json::from_str(
            &fs::read_to_string(tauri_dir.join("tauri.conf.json")).unwrap(),
        )
        .unwrap();

        let expected_commands = [
            "get_snapshot",
            "start_macro",
            "pause_macro",
            "resume_macro",
            "stop_macro",
            "list_profiles",
            "load_profile",
            "save_profile",
        ];

        for cmd in expected_commands {
            assert!(
                ipc_ts.contains(&format!("\"{cmd}\"")),
                "src/lib/ipc.ts missing command \"{cmd}\""
            );
            assert!(
                commands_rs.contains(&format!("pub fn {cmd}(")),
                "src-tauri/src/commands.rs missing #[tauri::command] pub fn {cmd}"
            );
            assert!(
                lib_rs.contains(&format!("commands::{cmd}")),
                "src-tauri/src/lib.rs missing commands::{cmd} in invoke_handler"
            );
        }

        // Broadcast via app.emit ONLY; never emit_to or emit_filter (D-15).
        assert!(
            lib_rs.contains(".emit(EVENT_SNAPSHOT"),
            "src-tauri/src/lib.rs must broadcast EVENT_SNAPSHOT via .emit(...)"
        );
        assert!(
            lib_rs.contains(".emit(EVENT_LOG"),
            "src-tauri/src/lib.rs must broadcast EVENT_LOG via .emit(...)"
        );
        assert!(
            !lib_rs.contains("emit_to") && !lib_rs.contains("emit_filter"),
            "src-tauri/src/lib.rs must not use emit_to or emit_filter"
        );
        assert!(
            !supervisor_rs.contains("emit_to") && !supervisor_rs.contains("emit_filter"),
            "src-tauri/src/supervisor.rs must not use emit_to or emit_filter"
        );

        // Least-privilege capabilities (T-01-19).
        assert_eq!(cap_json["windows"], serde_json::json!(["main"]));
        assert_eq!(
            cap_json["permissions"],
            serde_json::json!(["core:default", "log:default"])
        );

        // Bundle identifier and strict CSP (D-01, T-01-19).
        assert_eq!(conf_json["identifier"], "com.prismmacro.app");
        assert_eq!(conf_json["productName"], "Prism Macro");
        let csp = conf_json["app"]["security"]["csp"]
            .as_str()
            .expect("tauri.conf.json must define a non-null CSP string");
        assert!(csp.contains("default-src 'self'"));
        assert!(!csp.contains("unsafe-eval"));
    }

    #[test]
    fn dry_run_flag_controls_run_mode_and_single_instance_guard() {
        let dry = parse_launch_options(["prism-app", "--dry-run"]);
        assert!(dry.dry_run);
        assert_eq!(dry.run_mode(), RunMode::DryRun);
        assert!(!should_enable_single_instance(&dry));

        let live = parse_launch_options(["prism-app"]);
        assert!(!live.dry_run);
        assert_eq!(live.run_mode(), RunMode::Live);
        assert!(should_enable_single_instance(&live));
    }
}
