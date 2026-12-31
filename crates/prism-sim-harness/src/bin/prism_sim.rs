use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Component, Path, PathBuf};
use std::process::ExitCode;

use clap::Parser;
use prism_core::{ConfigStore, validate_profile_name};
use prism_protocol::{AppConfig, LifecycleState};
use prism_sim_harness::{
    DEFAULT_SOAK_SEED, MAX_SIM_DURATION_MS, MAX_SIM_TICKS, ScenarioReport, SimScenario, SoakConfig,
    run_chaos_soak, run_named_scenario,
};
use tempfile::NamedTempFile;

/// CLI arguments for the deterministic offline Prism Macro simulator (`prism-sim`).
#[derive(Debug, Parser)]
#[command(
    name = "prism-sim",
    about = "Deterministic offline simulator for Prism Macro"
)]
struct CliArgs {
    /// Named deterministic scenario to execute.
    #[arg(long, value_enum, default_value_t = SimScenario::QuickGather)]
    scenario: SimScenario,

    /// Deterministic PRNG seed for reproducible chaos soak traces.
    #[arg(long, default_value_t = DEFAULT_SOAK_SEED)]
    seed: u64,

    /// Optional virtual duration bound in milliseconds (`1..=86_400_000`).
    #[arg(long)]
    duration_ms: Option<u64>,

    /// Optional maximum tick bound (`1..=1_000_000`).
    #[arg(long)]
    max_ticks: Option<u64>,

    /// Optional profile name validated via `prism_core::validate_profile_name`.
    #[arg(long)]
    profile: Option<String>,

    /// Optional configuration directory override passed to `prism_core::ConfigStore`.
    #[arg(long)]
    config_dir: Option<PathBuf>,

    /// Optional JSON timeline output path (must not contain `..` or target a symlink).
    #[arg(long)]
    output: Option<PathBuf>,
}

fn reject_symlink_flag(is_symlink: bool, role: &str) -> Result<(), String> {
    if is_symlink {
        return Err(format!(
            "refusing to write to symlinked {role} path for safety"
        ));
    }
    Ok(())
}

fn validate_output_path(path: &Path) -> Result<PathBuf, String> {
    if path.as_os_str().is_empty() {
        return Err("output path must not be empty".to_owned());
    }

    if path
        .components()
        .any(|component| matches!(component, Component::ParentDir))
    {
        return Err("output path must not contain parent-directory traversal ('..')".to_owned());
    }

    let Some(file_name) = path.file_name() else {
        return Err("output path must include a valid file name".to_owned());
    };
    if file_name.is_empty() {
        return Err("output path file name must not be empty".to_owned());
    }

    match fs::symlink_metadata(path) {
        Ok(meta) => {
            reject_symlink_flag(meta.file_type().is_symlink(), "output")?;
            if meta.is_dir() {
                return Err("output path must reference a file, not a directory".to_owned());
            }
        }
        Err(err) if err.kind() == ErrorKind::NotFound => {}
        Err(err) => {
            return Err(format!(
                "unable to inspect output path metadata ({:?})",
                err.kind()
            ));
        }
    }

    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        match fs::symlink_metadata(parent) {
            Ok(meta) => reject_symlink_flag(meta.file_type().is_symlink(), "output parent")?,
            Err(err) if err.kind() == ErrorKind::NotFound => {}
            Err(err) => {
                return Err(format!(
                    "unable to inspect output parent metadata ({:?})",
                    err.kind()
                ));
            }
        }
    }

    Ok(path.to_path_buf())
}

fn write_report_atomically(path: &Path, json: &str) -> Result<(), String> {
    let validated = validate_output_path(path)?;
    let parent = match validated.parent() {
        Some(dir) if !dir.as_os_str().is_empty() => dir,
        _ => Path::new("."),
    };

    fs::create_dir_all(parent).map_err(|err| {
        format!(
            "failed to prepare output parent directory ({:?})",
            err.kind()
        )
    })?;

    if let Ok(meta) = fs::symlink_metadata(parent) {
        reject_symlink_flag(meta.file_type().is_symlink(), "output parent")?;
    }

    let mut tmp = NamedTempFile::new_in(parent).map_err(|err| {
        format!(
            "failed to create temporary output file in target directory ({:?})",
            err.kind()
        )
    })?;
    tmp.write_all(json.as_bytes())
        .map_err(|err| format!("failed to write temporary output file ({:?})", err.kind()))?;
    if !json.ends_with('\n') {
        tmp.write_all(b"\n")
            .map_err(|err| format!("failed to write trailing newline ({:?})", err.kind()))?;
    }
    tmp.flush()
        .map_err(|err| format!("failed to flush temporary output file ({:?})", err.kind()))?;
    tmp.as_file()
        .sync_all()
        .map_err(|err| format!("failed to sync temporary output file ({:?})", err.kind()))?;

    tmp.persist(&validated).map_err(|err| {
        format!(
            "failed to atomically persist output file ({:?})",
            err.error.kind()
        )
    })?;

    Ok(())
}

fn load_cli_config(profile: Option<&str>, config_dir: Option<&Path>) -> Result<AppConfig, String> {
    let Some(name) = profile else {
        return Ok(AppConfig::default());
    };

    validate_profile_name(name).map_err(|err| err.to_string())?;
    let store = ConfigStore::from_environment(config_dir.map(Path::to_path_buf))
        .map_err(|err| err.to_string())?;
    store.load_or_default(name).map_err(|err| err.to_string())
}

fn execute_cli(args: &CliArgs) -> Result<Option<String>, String> {
    if let Some(duration_ms) = args.duration_ms
        && (duration_ms == 0 || duration_ms > MAX_SIM_DURATION_MS)
    {
        return Err(format!(
            "duration-ms {duration_ms} is outside permitted bounds 1..={MAX_SIM_DURATION_MS}"
        ));
    }

    if let Some(max_ticks) = args.max_ticks
        && (max_ticks == 0 || max_ticks > MAX_SIM_TICKS)
    {
        return Err(format!(
            "max-ticks {max_ticks} is outside permitted bounds 1..={MAX_SIM_TICKS}"
        ));
    }

    let config = load_cli_config(args.profile.as_deref(), args.config_dir.as_deref())?;
    let report = if args.scenario == SimScenario::ChaosSoak && args.max_ticks.is_some() {
        let soak = run_chaos_soak(SoakConfig {
            seed: args.seed,
            duration_ms: args.duration_ms.unwrap_or(60_000),
            max_ticks: args.max_ticks.unwrap_or(MAX_SIM_TICKS),
            config,
            ..SoakConfig::default()
        })
        .map_err(|err| err.to_string())?;
        ScenarioReport {
            scenario: SimScenario::ChaosSoak,
            seed: soak.seed,
            final_lifecycle: LifecycleState::Idle,
            final_virtual_ms: soak.final_virtual_ms,
            tick_count: soak.tick_count,
            total_events: soak.total_events,
            final_held_keys: soak.final_held_keys,
            peak_held_keys: soak.peak_held_keys,
            trace_sha256: soak.trace_sha256,
            timeline: Vec::new(),
        }
    } else {
        run_named_scenario(args.scenario, config, args.seed, args.duration_ms)
            .map_err(|err| err.to_string())?
    };
    let json = serde_json::to_string_pretty(&report)
        .map_err(|err| format!("failed to serialize scenario report: {err}"))?;

    if let Some(output_path) = args.output.as_deref() {
        write_report_atomically(output_path, &json)?;
        Ok(None)
    } else {
        Ok(Some(json))
    }
}

fn main() -> ExitCode {
    let args = CliArgs::parse();
    match execute_cli(&args) {
        Ok(Some(json)) => {
            println!("{json}");
            ExitCode::SUCCESS
        }
        Ok(None) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("prism-sim error: {err}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use prism_core::ConfigStore;
    use tempfile::TempDir;

    use super::*;

    #[test]
    fn prism_sim_cli_rejects_traversal_output_and_invalid_profile_and_bounds() {
        // Path traversal on --output must be rejected
        let traversal = validate_output_path(Path::new("../escape.json"));
        assert!(
            traversal.is_err(),
            "expected ../escape.json to be rejected by ParentDir guard"
        );

        let nested_traversal = validate_output_path(Path::new("reports/../escape.json"));
        assert!(
            nested_traversal.is_err(),
            "expected nested ParentDir traversal to be rejected"
        );

        let empty_output = validate_output_path(Path::new(""));
        assert!(empty_output.is_err(), "expected empty output path to fail");

        // Direct symlink guard check works on every OS regardless of privilege level
        assert!(reject_symlink_flag(true, "output").is_err());
        assert!(reject_symlink_flag(false, "output").is_ok());

        // Invalid profile name must be rejected via prism_core::validate_profile_name
        let bad_profile = load_cli_config(Some("../bad"), None);
        assert!(
            bad_profile.is_err(),
            "expected ../bad profile name to be rejected"
        );

        // Zero and excessive duration_ms must be rejected
        let args_zero_duration = CliArgs::try_parse_from([
            "prism-sim",
            "--scenario",
            "quick-gather",
            "--duration-ms",
            "0",
        ])
        .unwrap();
        assert!(execute_cli(&args_zero_duration).is_err());

        let args_bad_duration = CliArgs::try_parse_from([
            "prism-sim",
            "--scenario",
            "quick-gather",
            "--duration-ms",
            &(MAX_SIM_DURATION_MS + 1).to_string(),
        ])
        .unwrap();
        assert!(
            execute_cli(&args_bad_duration).is_err(),
            "expected duration_ms > MAX_SIM_DURATION_MS to be rejected"
        );

        // Zero and excessive max_ticks must be rejected
        let args_zero_ticks = CliArgs::try_parse_from([
            "prism-sim",
            "--scenario",
            "quick-gather",
            "--max-ticks",
            "0",
        ])
        .unwrap();
        assert!(execute_cli(&args_zero_ticks).is_err());

        let args_bad_ticks = CliArgs::try_parse_from([
            "prism-sim",
            "--scenario",
            "quick-gather",
            "--max-ticks",
            &(MAX_SIM_TICKS + 1).to_string(),
        ])
        .unwrap();
        assert!(
            execute_cli(&args_bad_ticks).is_err(),
            "expected max_ticks > MAX_SIM_TICKS to be rejected"
        );

        // Valid atomic --output write leaves zero leftover temp files and parses back cleanly
        let dir = TempDir::new().unwrap();
        let out_path = dir.path().join("timeline.json");
        let args_ok = CliArgs::try_parse_from([
            "prism-sim",
            "--scenario",
            "quick-gather",
            "--output",
            out_path.to_str().unwrap(),
        ])
        .unwrap();
        let stdout = execute_cli(&args_ok).expect("valid --output invocation should succeed");
        assert!(
            stdout.is_none(),
            "writing to --output should not echo stdout"
        );

        let written = fs::read_to_string(&out_path).expect("timeline.json should exist");
        let parsed: ScenarioReport =
            serde_json::from_str(&written).expect("timeline.json should contain valid JSON");
        assert_eq!(parsed.scenario, SimScenario::QuickGather);
        assert_eq!(parsed.final_held_keys, 0);

        let entries: Vec<_> = fs::read_dir(dir.path())
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert_eq!(entries.len(), 1, "expected zero leftover temp files");
    }

    #[test]
    fn prism_sim_cli_rejects_symlink_output_and_loads_validated_profile() {
        let dir = TempDir::new().unwrap();

        // Save a real profile via ConfigStore and load it through CLI helper
        let store = ConfigStore::with_dir(dir.path().join("profiles"));
        let custom_cfg = AppConfig {
            profile_name: "farm_v1".to_owned(),
            base_movespeed: 31.5,
            ..AppConfig::default()
        };
        store.save_profile("farm_v1", &custom_cfg).unwrap();

        let loaded = load_cli_config(Some("farm_v1"), Some(store.profiles_dir()))
            .expect("valid profile should load via ConfigStore");
        assert_eq!(loaded.profile_name, "farm_v1");
        assert_eq!(loaded.base_movespeed, 31.5);

        // Symlink guard: test real OS symlink when host allows symlink creation
        let real_target = dir.path().join("real.json");
        fs::write(&real_target, "{}").unwrap();
        let symlink_path = dir.path().join("link.json");

        #[cfg(unix)]
        let created = std::os::unix::fs::symlink(&real_target, &symlink_path).is_ok();
        #[cfg(windows)]
        let created = std::os::windows::fs::symlink_file(&real_target, &symlink_path).is_ok();

        if created {
            let res = validate_output_path(&symlink_path);
            assert!(res.is_err(), "expected symlink output path to be rejected");
        }
    }

    #[test]
    fn prism_sim_cli_chaos_soak_honors_max_ticks_and_duration_ms() {
        let args = CliArgs::try_parse_from([
            "prism-sim",
            "--scenario",
            "chaos-soak",
            "--duration-ms",
            "10000",
            "--max-ticks",
            "25",
        ])
        .unwrap();
        let json = execute_cli(&args)
            .expect("chaos-soak CLI invocation should succeed")
            .expect("expected stdout JSON when --output is omitted");
        let parsed: ScenarioReport = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.scenario, SimScenario::ChaosSoak);
        assert_eq!(parsed.tick_count, 25);
        assert_eq!(parsed.final_held_keys, 0);
        assert_eq!(parsed.trace_sha256.len(), 64);
    }
}
