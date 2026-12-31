//! Tauri v2 desktop composition root for Prism Macro (`com.prismmacro.app`).

pub mod supervisor;

use prism_protocol::{DEFAULT_PROFILE_NAME, EngineSnapshot, IpcError, RunMode};
use tauri::Manager;

/// Parsed process launch flags controlling dry-run simulation and single-instance locking.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LaunchOptions {
    pub dry_run: bool,
}

impl LaunchOptions {
    /// Returns the execution [`RunMode`] selected by the launch options.
    pub const fn run_mode(&self) -> RunMode {
        if self.dry_run {
            RunMode::DryRun
        } else {
            RunMode::Live
        }
    }
}

/// Parses launch arguments strictly by exact `--dry-run` token equality (`D-09`).
pub fn parse_launch_options<I, S>(args: I) -> LaunchOptions
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let dry_run = args.into_iter().any(|arg| arg.as_ref() == "--dry-run");
    LaunchOptions { dry_run }
}

/// Returns `true` when `tauri-plugin-single-instance` should guard desktop launches.
///
/// Always returns `false` under `--dry-run` so automated and concurrent offline sessions never
/// collide with an open desktop instance (`D-09`).
pub const fn should_enable_single_instance(options: &LaunchOptions) -> bool {
    !options.dry_run
}

#[tauri::command]
fn get_snapshot(state: tauri::State<'_, LaunchOptions>) -> Result<EngineSnapshot, IpcError> {
    Ok(EngineSnapshot::idle(state.run_mode(), DEFAULT_PROFILE_NAME))
}

/// Launches the Prism Macro Tauri v2 desktop application.
pub fn run() {
    let options = parse_launch_options(std::env::args());
    let mut builder = tauri::Builder::default();

    #[cfg(desktop)]
    if should_enable_single_instance(&options) {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }));
    }

    builder = builder.plugin(tauri_plugin_log::Builder::new().build());

    let result = builder
        .setup(move |app| {
            app.manage(options);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![get_snapshot])
        .run(tauri::generate_context!());

    if let Err(err) = result {
        tracing::error!(error = %err, "error while running Prism Macro");
        eprintln!("error while running Prism Macro: {err}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_launch_options_defaults_to_live_with_single_instance() {
        let empty: [&str; 0] = [];
        let opts = parse_launch_options(empty);
        assert!(!opts.dry_run);
        assert_eq!(opts.run_mode(), RunMode::Live);
        assert!(should_enable_single_instance(&opts));

        let non_matching = parse_launch_options(["prism-app", "--dry-run=true", "--other"]);
        assert!(!non_matching.dry_run);
        assert_eq!(non_matching.run_mode(), RunMode::Live);
        assert!(should_enable_single_instance(&non_matching));
    }

    #[test]
    fn parse_launch_options_enables_dry_run_and_disables_single_instance() {
        let opts = parse_launch_options(["prism-app", "--dry-run"]);
        assert!(opts.dry_run);
        assert_eq!(opts.run_mode(), RunMode::DryRun);
        assert!(!should_enable_single_instance(&opts));
    }
}
