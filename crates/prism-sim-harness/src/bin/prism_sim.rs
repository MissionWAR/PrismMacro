use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::Parser;
use prism_protocol::AppConfig;
use prism_sim_harness::{DEFAULT_SOAK_SEED, SimScenario};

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

fn validate_output_path(path: &Path) -> Result<PathBuf, String> {
    Ok(path.to_path_buf())
}

fn write_report_atomically(_path: &Path, _json: &str) -> Result<(), String> {
    Err("write_report_atomically not yet implemented".to_owned())
}

fn load_cli_config(_profile: Option<&str>, _config_dir: Option<&Path>) -> Result<AppConfig, String> {
    Ok(AppConfig::default())
}

fn execute_cli(_args: &CliArgs) -> Result<Option<String>, String> {
    Err("execute_cli not yet implemented".to_owned())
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
    use prism_sim_harness::{MAX_SIM_DURATION_MS, MAX_SIM_TICKS, ScenarioReport};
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

        // Invalid profile name must be rejected via prism_core::validate_profile_name
        let bad_profile = load_cli_config(Some("../bad"), None);
        assert!(
            bad_profile.is_err(),
            "expected ../bad profile name to be rejected"
        );

        // Excessive duration_ms must be rejected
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

        // Excessive max_ticks must be rejected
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
        assert!(stdout.is_none(), "writing to --output should not echo stdout");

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
}
