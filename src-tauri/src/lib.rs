//! Tauri v2 desktop composition root for Prism Macro (`com.prismmacro.app`).

pub mod commands;
pub mod supervisor;

use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

use prism_core::ConfigStore;
use prism_protocol::{EVENT_LOG, EVENT_SNAPSHOT, EngineSnapshot, LogEvent, LogLevel, RunMode};
use tauri::{AppHandle, Emitter, Manager};

use crate::supervisor::{MacroSupervisor, TelemetrySink};

const LOG_TARGET_APP: &str = "prism_app";

/// Bundled resource subdirectory containing verified offline `ocrs`/`rten` neural models (`D-05`).
pub const RESOURCE_SUBDIR_MODELS: &str = "models";
/// Bundled resource subdirectory containing declarative vision profiles (`D-05`, `D-09`).
pub const RESOURCE_SUBDIR_VISION: &str = "vision";
/// Bundled resource subdirectory containing canonical BSS quest dictionaries (`D-05`, `D-16`).
pub const RESOURCE_SUBDIR_DICTIONARIES: &str = "dictionaries";

/// Filename of the committed `ocrs` text detection model inside [`RESOURCE_SUBDIR_MODELS`].
pub const DETECTION_MODEL_FILENAME: &str = "text-detection.rten";
/// Filename of the committed `ocrs` text recognition model inside [`RESOURCE_SUBDIR_MODELS`].
pub const RECOGNITION_MODEL_FILENAME: &str = "text-recognition.rten";
/// Filename of the committed default vision profile inside [`RESOURCE_SUBDIR_VISION`].
pub const DEFAULT_VISION_PROFILE_FILENAME: &str = "default_profile.toml";
/// Filename of the committed canonical BSS quest dictionary inside [`RESOURCE_SUBDIR_DICTIONARIES`].
pub const QUEST_DICTIONARY_FILENAME: &str = "bss_quests.toml";

/// Resolved runtime filesystem directories for Prism Macro's external data assets (`D-05`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataAssetPaths {
    pub models_dir: PathBuf,
    pub vision_dir: PathBuf,
    pub dictionaries_dir: PathBuf,
}

impl DataAssetPaths {
    /// Returns the resolved path to `text-detection.rten`.
    pub fn detection_model_path(&self) -> PathBuf {
        self.models_dir.join(DETECTION_MODEL_FILENAME)
    }

    /// Returns the resolved path to `text-recognition.rten`.
    pub fn recognition_model_path(&self) -> PathBuf {
        self.models_dir.join(RECOGNITION_MODEL_FILENAME)
    }

    /// Returns the resolved path to `default_profile.toml`.
    pub fn default_vision_profile_path(&self) -> PathBuf {
        self.vision_dir.join(DEFAULT_VISION_PROFILE_FILENAME)
    }

    /// Returns the resolved path to `bss_quests.toml`.
    pub fn quest_dictionary_path(&self) -> PathBuf {
        self.dictionaries_dir.join(QUEST_DICTIONARY_FILENAME)
    }
}

fn is_safe_existing_dir(path: &Path) -> bool {
    fs::symlink_metadata(path)
        .map(|meta| !meta.file_type().is_symlink() && meta.is_dir())
        .unwrap_or(false)
}

fn is_safe_regular_asset_file(dir: &Path, filename: &str) -> bool {
    if filename.is_empty() {
        return false;
    }
    let mut components = Path::new(filename).components();
    match (components.next(), components.next()) {
        (Some(Component::Normal(_)), None) => {}
        _ => return false,
    }
    fs::symlink_metadata(dir.join(filename))
        .map(|meta| !meta.file_type().is_symlink() && meta.is_file())
        .unwrap_or(false)
}

fn has_required_assets(dir: &Path, required_files: &[&str]) -> bool {
    is_safe_existing_dir(dir)
        && required_files
            .iter()
            .all(|name| is_safe_regular_asset_file(dir, name))
}

/// Resolves an external data asset directory with symlink-safe validation (`D-05`, `T-02-10`).
///
/// Prefers `bundled_dir` when it is an existing non-symlink directory containing every entry in
/// `required_files` as a regular non-symlink file; otherwise falls back to `dev_fallback` when
/// complete, then to an existing non-symlink `bundled_dir`, and finally to `dev_fallback`.
pub fn resolve_data_asset_dir(
    bundled_dir: Option<PathBuf>,
    dev_fallback: PathBuf,
    required_files: &[&str],
) -> PathBuf {
    if let Some(dir) = bundled_dir.as_ref()
        && has_required_assets(dir, required_files)
    {
        return dir.clone();
    }

    if has_required_assets(&dev_fallback, required_files) {
        return dev_fallback;
    }

    if let Some(dir) = bundled_dir
        && is_safe_existing_dir(&dir)
    {
        return dir;
    }

    dev_fallback
}

/// Returns the repository `data/` directory relative to `src-tauri` for dev and CI runs.
pub fn workspace_dev_data_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("data")
}

/// Resolves all external runtime data asset directories (`models/`, `vision/`, `dictionaries/`).
pub fn resolve_runtime_data_assets(
    bundled_resource_root: Option<PathBuf>,
    dev_data_root: PathBuf,
) -> DataAssetPaths {
    let bundled_models = bundled_resource_root
        .as_ref()
        .map(|root| root.join(RESOURCE_SUBDIR_MODELS));
    let bundled_vision = bundled_resource_root
        .as_ref()
        .map(|root| root.join(RESOURCE_SUBDIR_VISION));
    let bundled_dictionaries = bundled_resource_root
        .as_ref()
        .map(|root| root.join(RESOURCE_SUBDIR_DICTIONARIES));

    DataAssetPaths {
        models_dir: resolve_data_asset_dir(
            bundled_models,
            dev_data_root.join(RESOURCE_SUBDIR_MODELS),
            &[DETECTION_MODEL_FILENAME, RECOGNITION_MODEL_FILENAME],
        ),
        vision_dir: resolve_data_asset_dir(
            bundled_vision,
            dev_data_root.join(RESOURCE_SUBDIR_VISION),
            &[DEFAULT_VISION_PROFILE_FILENAME],
        ),
        dictionaries_dir: resolve_data_asset_dir(
            bundled_dictionaries,
            dev_data_root.join(RESOURCE_SUBDIR_DICTIONARIES),
            &[QUEST_DICTIONARY_FILENAME],
        ),
    }
}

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

/// Production [`TelemetrySink`] broadcasting `prism://snapshot` and `prism://log` via `app.emit`.
pub struct TauriTelemetrySink {
    app: AppHandle,
}

impl TauriTelemetrySink {
    /// Creates a new [`TauriTelemetrySink`] bound to the given Tauri [`AppHandle`].
    pub fn new(app: AppHandle) -> Self {
        Self { app }
    }
}

impl TelemetrySink for TauriTelemetrySink {
    fn emit_snapshot(&self, snapshot: &EngineSnapshot) {
        if let Err(err) = self.app.emit(EVENT_SNAPSHOT, snapshot) {
            tracing::warn!(error = %err, "failed to emit prism://snapshot");
        }
    }

    fn emit_log(&self, event: &LogEvent) {
        if let Err(err) = self.app.emit(EVENT_LOG, event) {
            tracing::warn!(error = %err, "failed to emit prism://log");
        }
    }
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
            let bundled_root = app.path().resource_dir().ok();
            let data_assets = resolve_runtime_data_assets(bundled_root, workspace_dev_data_root());
            let models_ready = has_required_assets(
                &data_assets.models_dir,
                &[DETECTION_MODEL_FILENAME, RECOGNITION_MODEL_FILENAME],
            );
            let vision_profile_ready = has_required_assets(
                &data_assets.vision_dir,
                &[DEFAULT_VISION_PROFILE_FILENAME],
            );
            let quest_dictionary_ready = has_required_assets(
                &data_assets.dictionaries_dir,
                &[QUEST_DICTIONARY_FILENAME],
            );
            app.manage(data_assets);
            tracing::info!(
                models_ready,
                vision_profile_ready,
                quest_dictionary_ready,
                "resolved runtime data asset availability"
            );

            let config_store = ConfigStore::from_environment(None)
                .map_err(|err| -> Box<dyn std::error::Error> { Box::new(err) })?;
            let sink = Arc::new(TauriTelemetrySink::new(app.handle().clone()));
            let run_mode = options.run_mode();
            let supervisor = MacroSupervisor::new(
                run_mode,
                config_store,
                Arc::clone(&sink) as Arc<dyn TelemetrySink>,
            )
            .map_err(|err| -> Box<dyn std::error::Error> { Box::new(err) })?;

            app.manage(supervisor);

            let mode_label = match run_mode {
                RunMode::DryRun => "Dry-Run",
                RunMode::Live => "Live (Phase 1 Stub)",
            };
            sink.emit_log(&LogEvent::new(
                0,
                LogLevel::Info,
                LOG_TARGET_APP,
                format!("Prism Macro initialized in {mode_label} mode."),
            ));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_snapshot,
            commands::start_macro,
            commands::pause_macro,
            commands::resume_macro,
            commands::stop_macro,
            commands::list_profiles,
            commands::load_profile,
            commands::save_profile,
        ])
        .run(tauri::generate_context!());

    if let Err(err) = result {
        tracing::error!(error = %err, "error while running Prism Macro");
        eprintln!("error while running Prism Macro: {err}");
    }
}

#[cfg(test)]
mod tests {
    use std::io::ErrorKind;

    use tempfile::TempDir;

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

    #[test]
    fn resolve_data_asset_dir_prefers_complete_bundled_dir_over_dev_fallback() {
        let sandbox = TempDir::new().expect("create tempdir");
        let bundled = sandbox.path().join("bundled_models");
        let dev = sandbox.path().join("dev_models");
        fs::create_dir_all(&bundled).expect("create bundled dir");
        fs::create_dir_all(&dev).expect("create dev dir");

        for dir in [&bundled, &dev] {
            fs::write(dir.join(DETECTION_MODEL_FILENAME), b"det").expect("write det");
            fs::write(dir.join(RECOGNITION_MODEL_FILENAME), b"rec").expect("write rec");
        }

        let resolved = resolve_data_asset_dir(
            Some(bundled.clone()),
            dev,
            &[DETECTION_MODEL_FILENAME, RECOGNITION_MODEL_FILENAME],
        );
        assert_eq!(resolved, bundled);
    }

    #[test]
    fn resolve_data_asset_dir_falls_back_to_dev_when_bundled_missing_or_incomplete() {
        let sandbox = TempDir::new().expect("create tempdir");
        let dev = sandbox.path().join("dev_models");
        fs::create_dir_all(&dev).expect("create dev dir");
        fs::write(dev.join(DETECTION_MODEL_FILENAME), b"det").expect("write dev det");
        fs::write(dev.join(RECOGNITION_MODEL_FILENAME), b"rec").expect("write dev rec");

        // 1. None bundled_dir -> dev_fallback
        let resolved_none = resolve_data_asset_dir(
            None,
            dev.clone(),
            &[DETECTION_MODEL_FILENAME, RECOGNITION_MODEL_FILENAME],
        );
        assert_eq!(resolved_none, dev);

        // 2. Non-existent bundled_dir -> dev_fallback
        let missing = sandbox.path().join("does_not_exist");
        let resolved_missing = resolve_data_asset_dir(
            Some(missing),
            dev.clone(),
            &[DETECTION_MODEL_FILENAME, RECOGNITION_MODEL_FILENAME],
        );
        assert_eq!(resolved_missing, dev);

        // 3. Partial bundled_dir (missing text-recognition.rten) -> dev_fallback
        let partial = sandbox.path().join("partial_models");
        fs::create_dir_all(&partial).expect("create partial dir");
        fs::write(partial.join(DETECTION_MODEL_FILENAME), b"det").expect("write partial det");
        let resolved_partial = resolve_data_asset_dir(
            Some(partial),
            dev.clone(),
            &[DETECTION_MODEL_FILENAME, RECOGNITION_MODEL_FILENAME],
        );
        assert_eq!(resolved_partial, dev);
    }

    #[test]
    fn resolve_data_asset_dir_rejects_symlinked_bundled_dir_and_files() {
        let sandbox = TempDir::new().expect("create tempdir");
        let dev = sandbox.path().join("dev_models");
        fs::create_dir_all(&dev).expect("create dev dir");
        fs::write(dev.join(DETECTION_MODEL_FILENAME), b"det").expect("write dev det");
        fs::write(dev.join(RECOGNITION_MODEL_FILENAME), b"rec").expect("write dev rec");

        // Unconditionally verify traversal and nested filenames never satisfy has_required_assets.
        let escape_file = sandbox.path().join("escape.rten");
        fs::write(&escape_file, b"outside").expect("write escape file");
        assert!(!has_required_assets(&dev, &["../escape.rten"]));
        assert!(!has_required_assets(&dev, &[""]));
        assert!(!has_required_assets(&dev, &["."]));
        assert!(!has_required_assets(&dev, &["sub/text-detection.rten"]));

        // Symlinked file inside bundled directory must be rejected in favor of dev_fallback.
        let bundled_with_linked_file = sandbox.path().join("bundled_linked_file");
        fs::create_dir_all(&bundled_with_linked_file).expect("create bundled_linked_file");
        fs::write(
            bundled_with_linked_file.join(DETECTION_MODEL_FILENAME),
            b"det",
        )
        .expect("write bundled det");
        let linked_rec = bundled_with_linked_file.join(RECOGNITION_MODEL_FILENAME);

        #[cfg(unix)]
        let file_symlink_created = {
            std::os::unix::fs::symlink(&escape_file, &linked_rec)
                .expect("create unix file symlink");
            true
        };
        #[cfg(windows)]
        let file_symlink_created = match std::os::windows::fs::symlink_file(&escape_file, &linked_rec)
        {
            Ok(()) => true,
            Err(err)
                if err.kind() == ErrorKind::PermissionDenied
                    || err.raw_os_error() == Some(1314) =>
            {
                // Unprivileged Windows host without Developer Mode cannot create file symlinks.
                false
            }
            Err(err) => panic!("unexpected error creating Windows file symlink: {err}"),
        };

        if file_symlink_created {
            let resolved = resolve_data_asset_dir(
                Some(bundled_with_linked_file),
                dev.clone(),
                &[DETECTION_MODEL_FILENAME, RECOGNITION_MODEL_FILENAME],
            );
            assert_eq!(
                resolved, dev,
                "bundled dir containing a symlinked asset file must fall back to dev"
            );
        }

        // Symlinked bundled directory itself must be rejected in favor of dev_fallback.
        let external_target_dir = sandbox.path().join("external_target_dir");
        fs::create_dir_all(&external_target_dir).expect("create external_target_dir");
        fs::write(external_target_dir.join(DETECTION_MODEL_FILENAME), b"det")
            .expect("write external det");
        fs::write(external_target_dir.join(RECOGNITION_MODEL_FILENAME), b"rec")
            .expect("write external rec");
        let linked_dir = sandbox.path().join("bundled_linked_dir");

        #[cfg(unix)]
        let dir_symlink_created = {
            std::os::unix::fs::symlink(&external_target_dir, &linked_dir)
                .expect("create unix dir symlink");
            true
        };
        #[cfg(windows)]
        let dir_symlink_created =
            match std::os::windows::fs::symlink_dir(&external_target_dir, &linked_dir) {
                Ok(()) => true,
                Err(err)
                    if err.kind() == ErrorKind::PermissionDenied
                        || err.raw_os_error() == Some(1314) =>
                {
                    false
                }
                Err(err) => panic!("unexpected error creating Windows dir symlink: {err}"),
            };

        if dir_symlink_created {
            assert!(!is_safe_existing_dir(&linked_dir));
            let resolved = resolve_data_asset_dir(
                Some(linked_dir),
                dev.clone(),
                &[DETECTION_MODEL_FILENAME, RECOGNITION_MODEL_FILENAME],
            );
            assert_eq!(
                resolved, dev,
                "symlinked bundled directory must fall back to dev"
            );
        }
    }

    #[test]
    fn resolve_runtime_data_assets_locates_committed_workspace_assets_and_matches_tauri_conf() {
        let conf_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tauri.conf.json");
        let raw_conf = fs::read_to_string(&conf_path).expect("read src-tauri/tauri.conf.json");
        let parsed: serde_json::Value =
            serde_json::from_str(&raw_conf).expect("parse tauri.conf.json");

        let resources = parsed
            .get("bundle")
            .and_then(|bundle| bundle.get("resources"))
            .and_then(|res| res.as_object())
            .expect("bundle.resources must be a Tauri v2 object map");

        let expected_mappings = [
            (
                "../data/models/text-detection.rten",
                "models/text-detection.rten",
            ),
            (
                "../data/models/text-recognition.rten",
                "models/text-recognition.rten",
            ),
            (
                "../data/vision/default_profile.toml",
                "vision/default_profile.toml",
            ),
            (
                "../data/dictionaries/bss_quests.toml",
                "dictionaries/bss_quests.toml",
            ),
        ];

        assert_eq!(
            resources.len(),
            expected_mappings.len(),
            "bundle.resources should contain exactly the 4 Wave 1 assets"
        );
        for (src, dest) in expected_mappings {
            assert_eq!(
                resources.get(src).and_then(|v| v.as_str()),
                Some(dest),
                "expected bundle.resources mapping '{src}' -> '{dest}'"
            );
        }

        let assets = resolve_runtime_data_assets(None, workspace_dev_data_root());
        for path in [
            assets.detection_model_path(),
            assets.recognition_model_path(),
            assets.default_vision_profile_path(),
            assets.quest_dictionary_path(),
        ] {
            let meta = fs::symlink_metadata(&path)
                .unwrap_or_else(|err| panic!("expected committed asset {:?}: {err}", path));
            assert!(
                !meta.file_type().is_symlink() && meta.is_file(),
                "expected committed asset {:?} to be a regular non-symlink file",
                path
            );
            assert!(
                meta.len() > 0,
                "expected committed asset {:?} to be non-empty",
                path
            );
        }
    }
}
