# Phase 2: DPI-Aware Vision Pipeline, HUD Detectors & Offline Quest OCR - Pattern Map

**Mapped:** 2026-12-31
**Files analyzed:** 38
**Analogs found:** 32 / 38

## File Classification

| New/Modified File | Role | Data Flow | Closest Analog | Match Quality |
|-------------------|------|-----------|----------------|---------------|
| `Cargo.toml` *(modify)* | config | build-config | `Cargo.toml` | exact |
| `deny.toml` *(modify)* | config | policy-check | `deny.toml` | exact |
| `crates/prism-vision/Cargo.toml` *(modify)* | config | build-config | `crates/prism-sim-harness/Cargo.toml` | exact |
| `crates/prism-vision/src/lib.rs` *(modify)* | model / service | transform | `crates/prism-vision/src/lib.rs` | exact |
| `crates/prism-vision/src/profile.rs` | model / service | file-I/O | `crates/prism-core/src/config.rs` | role-match |
| `crates/prism-vision/src/viewport.rs` | utility | transform | `crates/prism-vision/src/lib.rs` | partial |
| `crates/prism-vision/src/color.rs` | utility | transform | — | none |
| `crates/prism-vision/src/detectors/mod.rs` | service | transform | `crates/prism-vision/src/lib.rs` | exact |
| `crates/prism-vision/src/detectors/anchors.rs` | service | transform | `crates/prism-vision/src/lib.rs` | role-match |
| `crates/prism-vision/src/detectors/pollen.rs` | service | transform | `crates/prism-vision/src/lib.rs` | role-match |
| `crates/prism-vision/src/detectors/hive.rs` | service | transform | `crates/prism-vision/src/lib.rs` | role-match |
| `crates/prism-vision/src/detectors/haste.rs` | service | transform | `crates/prism-vision/src/lib.rs` | role-match |
| `crates/prism-vision/src/detectors/death.rs` | service | transform | `crates/prism-vision/src/lib.rs` | role-match |
| `crates/prism-vision/src/detectors/disconnect.rs` | service | transform | `crates/prism-vision/src/lib.rs` | role-match |
| `crates/prism-vision/src/debounce.rs` | middleware / decorator | transform | `crates/prism-vision/src/lib.rs` | role-match |
| `crates/prism-vision/src/ocr/mod.rs` | service / port | transform | `crates/prism-ports/src/lib.rs` | role-match |
| `crates/prism-vision/src/ocr/model_loader.rs` | service | file-I/O | `crates/prism-core/src/config.rs` & `crates/prism-sim-harness/src/lib.rs` | partial |
| `crates/prism-vision/src/ocr/ocrs_recognizer.rs` | service | transform | — | none |
| `crates/prism-vision/src/ocr/dictionary.rs` | service | file-I/O & transform | `crates/prism-core/src/config.rs` | partial |
| `crates/prism-vision/src/quest_log.rs` | service | transform | — | none |
| `crates/prism-vision/src/perturb.rs` | utility | transform | `crates/prism-sim-harness/src/lib.rs` | partial |
| `crates/prism-vision/src/scrub.rs` | utility | file-I/O & transform | `crates/prism-sim-harness/src/bin/prism_sim.rs` | role-match |
| `crates/prism-core/src/input.rs` *(modify)* | service | event-driven | `crates/prism-core/src/input.rs` | exact |
| `crates/prism-core/src/engine.rs` *(modify)* | service | event-driven | `crates/prism-core/src/engine.rs` | exact |
| `crates/prism-core/src/lib.rs` *(modify)* | barrel | module-export | `crates/prism-core/src/lib.rs` | exact |
| `crates/prism-core/src/quest_scanner.rs` | service | event-driven | `crates/prism-core/src/engine.rs` & `crates/prism-core/src/input.rs` | role-match |
| `crates/prism-sim-harness/Cargo.toml` *(modify)* | config | build-config | `crates/prism-sim-harness/Cargo.toml` | exact |
| `crates/prism-sim-harness/src/lib.rs` *(modify)* | utility | event-driven | `crates/prism-sim-harness/src/lib.rs` | exact |
| `crates/prism-sim-harness/src/bin/prism_sim.rs` *(modify)* | controller (CLI) | file-I/O | `crates/prism-sim-harness/src/bin/prism_sim.rs` | exact |
| `crates/prism-sim-harness/tests/safety_boundaries.rs` *(modify)* | test | static-audit | `crates/prism-sim-harness/tests/safety_boundaries.rs` | exact |
| `crates/prism-sim-harness/tests/quest_log_scan.rs` | test | event-driven | `crates/prism-core/tests/engine_runner.rs` & `crates/prism-sim-harness/tests/trace_snapshots.rs` | role-match |
| `crates/prism-vision/tests/hud_fixtures.rs` | test | batch / file-I/O | `crates/prism-core/tests/config_store.rs` | partial |
| `crates/prism-vision/tests/perturbations.rs` | test | batch / transform | `crates/prism-vision/src/lib.rs` | partial |
| `crates/prism-vision/tests/quest_ocr_fixtures.rs` | test | batch / file-I/O | — | none |
| `src-tauri/tauri.conf.json` *(modify)* | config | bundle-config | `src-tauri/tauri.conf.json` | exact |
| `src-tauri/src/lib.rs` *(modify)* | service (host root) | file-I/O | `src-tauri/src/lib.rs` | exact |
| `data/models/*.rten` + `data/vision/default_profile.toml` + `data/dictionaries/bss_quests.toml` | config / assets | file-I/O | — | none |
| `tests/fixtures/` (`hud/`, `quest_logs/`, `fonts/`, `README.md`) | test fixtures | file-I/O | — | none |

---

## Pattern Assignments

### `Cargo.toml` & `crates/prism-vision/Cargo.toml` (config, build-config)

**Analogs:** `Cargo.toml`, `crates/prism-sim-harness/Cargo.toml`

**Workspace package, lints, and dependency centralization** (`Cargo.toml` lines 1-42):
```toml
[workspace]
resolver = "3"
members = ["crates/*", "src-tauri"]

[workspace.package]
version = "0.1.0"
edition = "2024"
license = "MIT"
rust-version = "1.88" # bump to "1.94" for rten 0.28.0

[workspace.lints.cargo]
unused_workspace_dependencies = "allow"

[workspace.lints.clippy]
unwrap_used = "deny"
disallowed_methods = "deny"
```

**Crate manifest pattern** (`crates/prism-vision/Cargo.toml` lines 1-13 & `crates/prism-sim-harness/Cargo.toml` lines 1-33):
```toml
[package]
name = "prism-vision"
version.workspace = true
edition.workspace = true
license.workspace = true
rust-version.workspace = true

[dependencies]
prism-ports = { workspace = true }
thiserror = { workspace = true }

[lints]
workspace = true
```
- **Apply to Phase 2:** Declare `image`, `imageproc`, `ocrs`, `rten`, `strsim`, and `ab_glyph` in root `[workspace.dependencies]` with explicit pinned versions and minimal features (no wildcards), reference `{ workspace = true }` in `crates/prism-vision/Cargo.toml`, preserve `[lints] workspace = true`, and add `[profile.dev.package.*] opt-level = 2` for `ocrs`/`rten*`/`image`/`imageproc`.

---

### `deny.toml` & `crates/prism-sim-harness/tests/safety_boundaries.rs` (config & test, policy-check / static-audit)

**Analogs:** `deny.toml`, `crates/prism-sim-harness/tests/safety_boundaries.rs`

**Crate wrapper isolation & v1 ML bans** (`deny.toml` lines 31-42):
```toml
    # v1 lightweight boundary: zero ML/AI/OpenCV crates in default builds (D-08)
    { crate = "ort", reason = "ML runtime forbidden in v1 default lightweight builds (D-08)" },
    { crate = "opencv", reason = "C++ OpenCV forbidden in v1 default lightweight builds (D-08)" },
    { crate = "candle-core", reason = "ML runtime forbidden in v1 default lightweight builds (D-08)" },
    { crate = "tch", reason = "LibTorch forbidden in v1 default lightweight builds (D-08)" },

    # Approved external Win32 crates strictly isolated to prism-platform-win32 (D-08).
    { crate = "windows", wrappers = ["prism-platform-win32", "tao", "tauri", "tauri-runtime", "tauri-runtime-wry", "webview2-com", "webview2-com-sys", "wry"] },
    { crate = "xcap", wrappers = ["prism-platform-win32"] },
    { crate = "windows-capture", wrappers = ["prism-platform-win32"] },
```

**Cross-layer wrapper verification & negative tests** (`crates/prism-sim-harness/tests/safety_boundaries.rs` lines 113-139, 558-590, 725-777):
```rust
const DENY_STRICT_WRAPPER_CRATES: &[&str] = &["xcap", "windows-capture"];
// ...
fn extract_deny_wrappers(bans_lines: &[String], target_crate: &str) -> Option<Vec<String>> {
    // Parses `{ crate = "<target>", wrappers = [...] }` from deny.toml [bans]
}
```
- **Apply to Phase 2:** Add `{ crate = "ocrs", wrappers = ["prism-vision"] }` and `{ crate = "rten", wrappers = ["prism-vision", "ocrs"] }` to `deny.toml`, mirror that exact wrapper check inside `evaluate_guardrail_configs()` + `valid_guardrail_fixtures()` in `safety_boundaries.rs`, and add negative tests proving `prism-core` or `prism-app` directly depending on `ocrs`/`rten` is rejected while `prism-vision` passes cleanly.

---

### `crates/prism-vision/src/lib.rs`, `viewport.rs`, `detectors/*.rs`, `debounce.rs` (model / service / decorator, transform)

**Analog:** `crates/prism-vision/src/lib.rs`

**Imports, `GameFacts` contract, `VisionError`, and `VisionPipeline` trait** (`crates/prism-vision/src/lib.rs` lines 1-69):
```rust
use prism_ports::FrameBuffer;
use thiserror::Error;

/// Structured perception snapshot extracted from a single `FrameBuffer`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GameFacts {
    pub bag_fill_pct: f32,
    pub is_converting: bool,
    pub hive_slot: Option<u8>,
    pub is_disconnected: bool,
    pub is_dead: bool,
    pub haste_stacks: u8,
    pub frame_timestamp_ms: u64,
}

/// Errors produced while validating or analyzing a `FrameBuffer`.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum VisionError {
    #[error("invalid frame dimensions: {width}x{height} (both dimensions must be non-zero)")]
    InvalidFrameDimensions { width: u32, height: u32 },
    #[error("invalid BGRA pixel buffer length: expected {expected} bytes, got {actual}")]
    InvalidPixelBufferLen { expected: usize, actual: usize },
}

/// Pure OS-agnostic perception pipeline converting a `FrameBuffer` into `GameFacts`.
pub trait VisionPipeline: Send {
    fn analyze(&mut self, frame: &FrameBuffer) -> Result<GameFacts, VisionError>;
}
```

**Overflow-safe BGRA validation pattern** (`crates/prism-vision/src/lib.rs` lines 40-62):
```rust
if frame.width == 0 || frame.height == 0 {
    return Err(VisionError::InvalidFrameDimensions {
        width: frame.width,
        height: frame.height,
    });
}

let expected = (frame.width as usize)
    .checked_mul(frame.height as usize)
    .and_then(|pixels| pixels.checked_mul(4))
    .ok_or(VisionError::InvalidFrameDimensions {
        width: frame.width,
        height: frame.height,
    })?;

if frame.bgra_pixels.len() != expected {
    return Err(VisionError::InvalidPixelBufferLen {
        expected,
        actual: frame.bgra_pixels.len(),
    });
}
```
- **Apply to Phase 2:**
  - Extract the `checked_mul` BGRA frame validation into a shared helper reused by both `StubVisionPipeline` and `DefaultVisionPipeline`.
  - Keep all 7 Phase 1 fields on `GameFacts` with identical names, types, and `Default` values so `prism-core::engine::select_gameplay_phase` and `prism-plugins-api::StubGatherStrategy` remain 100% source-compatible (D-10).
  - Never return `Err(VisionError)` for missing/occluded HUD anchors on valid frames — fall back to proportional DPI-scaled ROIs and set `hud_anchors_detected = false` with reduced confidences (D-12).
  - Implement `DebouncedVisionPipeline<P: VisionPipeline>: VisionPipeline` as a generic decorator with `pub fn reset(&mut self)` (D-11).

---

### `crates/prism-vision/src/profile.rs` & `crates/prism-vision/src/ocr/dictionary.rs` (model / service, file-I/O)

**Analog:** `crates/prism-core/src/config.rs`

**Symlink guard, bounded file read, schema version validation, and path-leak-free errors** (`crates/prism-core/src/config.rs` lines 31-35, 360-405, 560-590):
```rust
/// Maximum profile file size in bytes read into memory (`1 MiB`).
pub const MAX_PROFILE_FILE_BYTES: u64 = 1_048_576;

fn reject_if_symlink(path: &Path, profile_name: &str) -> Result<Option<Metadata>, ConfigError> {
    match fs::symlink_metadata(path) {
        Ok(meta) => {
            if meta.file_type().is_symlink() {
                return Err(ConfigError::SymlinkRejected {
                    profile: profile_name.to_owned(),
                });
            }
            Ok(Some(meta))
        }
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(None),
        Err(err) => Err(ConfigError::Io {
            action: "inspect profile metadata",
            kind: err.kind(),
        }),
    }
}
```
```rust
// Bounded read preventing OOM on oversized/special files:
let file = File::open(&target).map_err(|err| ConfigError::Io {
    action: "open profile file",
    kind: err.kind(),
})?;
let mut raw = String::new();
file.take(MAX_PROFILE_FILE_BYTES + 1)
    .read_to_string(&mut raw)
    .map_err(|err| ConfigError::Io {
        action: "read profile file",
        kind: err.kind(),
    })?;
if raw.len() as u64 > MAX_PROFILE_FILE_BYTES {
    return Err(ConfigError::FileTooLarge { ... });
}
```
- **Apply to Phase 2:** Use `include_str!("../../../data/vision/default_profile.toml")` and `include_str!("../../../data/dictionaries/bss_quests.toml")` for embedded defaults (D-09, D-16), and apply the exact same `symlink_metadata` + `File::take(MAX_VISION_TOML_BYTES + 1)` + `schema_version` + numeric bounds validation (`is_finite()`, `0.0..=1.0` normalized ROI bounds) for optional runtime override loading. Never embed raw `PathBuf` in `VisionError`.

---

### `crates/prism-vision/src/ocr/mod.rs` (service / port, transform)

**Analog:** `crates/prism-ports/src/lib.rs`

**Pure `Send + Sync` port trait convention** (`crates/prism-ports/src/lib.rs` lines 339-342):
```rust
/// 1. OS Screen Capture Port — produces DPI-normalized frame buffers.
pub trait ScreenCapture: Send + Sync {
    fn capture_client_frame(&self, window: WindowId) -> Result<FrameBuffer, CaptureError>;
}
```
- **Apply to Phase 2:** Define `pub trait TextRecognizer: Send + Sync` (returning `Result<Vec<RecognizedLine>, VisionError>`) alongside a deterministic `StubTextRecognizer` so `DefaultVisionPipeline` and `QuestLogStitcher` accept any `R: TextRecognizer` for fast unit tests and real `OcrsRecognizer` for integration tests (D-06).

---

### `crates/prism-vision/src/ocr/model_loader.rs` (service, file-I/O)

**Analogs:** `crates/prism-core/src/config.rs` (bounded safe file read), `crates/prism-sim-harness/src/lib.rs` (lowercase SHA-256 hex formatting)

**Deterministic lowercase SHA-256 hex formatting** (`crates/prism-sim-harness/src/lib.rs` lines 302-309):
```rust
fn finalize_sha256_hex(hasher: Sha256) -> String {
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(digest.len() * 2);
    for byte in digest {
        let _ = write!(&mut hex, "{byte:02x}");
    }
    hex
}
```
- **Apply to Phase 2:** Combine `config.rs`'s `symlink_metadata` + `File::take(MAX_MODEL_FILE_BYTES + 1)` (32 MiB cap) with `sha2::Sha256` verification on the exact in-memory `Vec<u8>` buffer before passing those same bytes to `rten::Model::load(bytes)` (zero TOCTOU) inside `OnceLock` lazy initialization (D-05, D-06).

---

### `crates/prism-vision/src/perturb.rs` (utility, transform)

**Analog:** `crates/prism-sim-harness/src/lib.rs`

**Deterministic `ChaCha8Rng` seeding** (`crates/prism-sim-harness/src/lib.rs` lines 20-21, 922-923):
```rust
use rand::{RngExt, SeedableRng};
use rand_chacha::ChaCha8Rng;
// ...
let mut rng = ChaCha8Rng::seed_from_u64(soak.seed);
```
- **Apply to Phase 2:** Note the workspace uses `rand 0.10.5` where `random_range` comes from `rand::RngExt` (not `rand::Rng`). Seed every perturbation transform (`PerturbationConfig`, brightness/contrast/night-tint, 2–4 px jitter, chat/leaderboard/banner occlusions) via `ChaCha8Rng::seed_from_u64(seed)` so CI runs are bit-exact across Linux and Windows (D-03).

---

### `crates/prism-vision/src/scrub.rs` & `crates/prism-sim-harness/src/bin/prism_sim.rs` (utility & CLI, file-I/O)

**Analog:** `crates/prism-sim-harness/src/bin/prism_sim.rs`

**Safe CLI output path validation (`..` & symlink rejection) + atomic write** (`crates/prism-sim-harness/src/bin/prism_sim.rs` lines 48-150):
```rust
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
    // ... fs::symlink_metadata check on both target path and parent directory ...
    Ok(path.to_path_buf())
}
```
- **Apply to Phase 2:** Reuse the exact `Component::ParentDir` + `symlink_metadata` + `NamedTempFile::new_in(parent)` atomic persist pattern for the PII username-zone scrubber helper/CLI (`scrub.rs` + CLI entry point) so contributor PNG screenshots are redacted safely without path traversal or partial writes (D-03).

---

### `crates/prism-core/src/input.rs` (service, event-driven)

**Analog:** `crates/prism-core/src/input.rs`

**Signal-checked input wrapper pattern** (`crates/prism-core/src/input.rs` lines 123-139, 174-198):
```rust
pub fn hold_key(
    &mut self,
    key: LogicalKey,
    duration: Duration,
    signal: &RunSignal,
) -> Result<StepOutcome, InputError> {
    if let Some(state) = signal.interrupted_state() {
        self.release_all_held();
        return Ok(StepOutcome::Interrupted(state));
    }

    self.key_down_tracked(key)?;
    let wait = self.clock.sleep_interruptible(duration, signal);
    let release_res = self.key_up_tracked(key);

    self.finish_interruptible_step(wait, release_res)
}
```
- **Apply to Phase 2:** Add `move_mouse_normalized(&mut self, x_norm: f32, y_norm: f32, signal: &RunSignal) -> Result<StepOutcome, InputError>` (validating `is_finite()` and `(0.0..=1.0).contains(...)`, matching `RecordingInputDriver` coordinate checks) and `scroll_mouse(&mut self, delta_notches: i32, signal: &RunSignal) -> Result<StepOutcome, InputError>` following the exact same pre-action `signal.interrupted_state()` -> `self.release_all_held()` guard.

---

### `crates/prism-core/src/engine.rs` & `crates/prism-core/src/lib.rs` (service & barrel, event-driven)

**Analog:** `crates/prism-core/src/engine.rs`

**Sanitized `VisionError` -> `IpcError` mapping** (`crates/prism-core/src/engine.rs` lines 88-97, 134-139):
```rust
fn vision_error_detail(err: &VisionError) -> String {
    match err {
        VisionError::InvalidFrameDimensions { width, height } => {
            format!("reason=invalid_frame_dimensions width={width} height={height}")
        }
        VisionError::InvalidPixelBufferLen { expected, actual } => {
            format!("reason=invalid_pixel_buffer_len expected={expected} actual={actual}")
        }
    }
}
```
- **Apply to Phase 2:** Extend `vision_error_detail()` exhaustively for all new Phase 2 `VisionError` variants (`ModelIntegrityMismatch`, `ModelLoadFailed`, `OcrFailed`, `InvalidProfile`, `InvalidDictionary`) emitting strictly sanitized static reason codes (NEVER host filesystem paths or raw `io::Error` messages). Keep `select_gameplay_phase` (lines 155-169) unchanged. Export `pub mod quest_scanner;` and its public symbols from `crates/prism-core/src/lib.rs` matching lines 4-18.

---

### `crates/prism-core/src/quest_scanner.rs` (service, event-driven)

**Analogs:** `crates/prism-core/src/engine.rs` (domain error + `ScreenCapture` coordination), `crates/prism-core/src/input.rs` (`SafeInputController` + `StepOutcome` handling)

**Error envelope & interruptible coordination pattern** (`crates/prism-core/src/engine.rs` lines 31-56):
```rust
#[derive(Debug, Error)]
pub enum EngineError {
    #[error("screen capture error: {0}")]
    Capture(#[from] CaptureError),
    #[error("vision pipeline error: {0}")]
    Vision(#[from] VisionError),
    #[error("input controller error: {0}")]
    Input(#[from] InputError),
}
```
- **Apply to Phase 2:** Build `QuestLogScanner` in `prism-core` owning no OS handles; accept `&mut SafeInputController<I, C>`, `&S` (`ScreenCapture`), `WindowId`, `&RunSignal`, and `&mut QuestLogStitcher<R>` (D-13). Define a typed `QuestScanError` (`Capture`, `Vision`, `Input`) and `QuestScanOutcome` (`Completed(ParsedQuestLog)` vs `Interrupted(SignalState)`). Check `StepOutcome::Interrupted(state)` after every `move_mouse_normalized`, `scroll_mouse`, and `wait` call so mid-scroll Stop/Pause/FocusLost exits immediately with zero stuck inputs and zero stray scrolls.

---

### `crates/prism-sim-harness/src/lib.rs` & `tests/quest_log_scan.rs` (utility & test, event-driven)

**Analogs:** `crates/prism-sim-harness/src/lib.rs`, `crates/prism-core/tests/engine_runner.rs`, `crates/prism-sim-harness/tests/trace_snapshots.rs`

**Shared-handle virtual `ScreenCapture` & `RecordingInputDriver` pattern** (`crates/prism-sim-harness/src/lib.rs` lines 473-511):
```rust
pub struct SyntheticCapture {
    clock: Arc<VirtualClock>,
    width: u32,
    height: u32,
    dpi_scale: f32,
}

impl ScreenCapture for SyntheticCapture {
    fn capture_client_frame(&self, _window: WindowId) -> Result<FrameBuffer, CaptureError> {
        let byte_len = (self.width as usize)
            .checked_mul(self.height as usize)
            .and_then(|pixels| pixels.checked_mul(4))
            .ok_or_else(|| {
                CaptureError::CaptureFailed("synthetic frame dimensions overflow".to_owned())
            })?;
        Ok(FrameBuffer {
            width: self.width,
            height: self.height,
            dpi_scale: self.dpi_scale,
            captured_at_ms: self.clock.now_ms(),
            bgra_pixels: vec![0u8; byte_len],
        })
    }
}
```

**Mid-action fault injection + zero-held-key assertion pattern** (`crates/prism-core/tests/safe_input.rs` lines 387-420):
```rust
clock.schedule_fault(120, fault_kind);
let outcome = controller.hold_key(LogicalKey::D, Duration::from_millis(300), &signal).unwrap();
assert_eq!(outcome, StepOutcome::Interrupted(expected_signal));
assert_eq!(controller.held_count(), 0);
assert!(handle.held_keys_is_empty());
```
- **Apply to Phase 2:** Build a virtual-scroll `ScreenCapture` + `InputDriver` fixture pair in `prism-sim-harness` (updating virtual scroll offset whenever `mouse_scroll(delta)` is recorded, clamped to `0..=max_scroll_px` so bottom plateau triggers naturally!) and verify `QuestLogScanner` + `QuestLogStitcher` end-to-end across full 8+ quest completion AND mid-scroll `FaultKind::Stop` / `Pause` / `FocusLost` interruptions.

---

### `src-tauri/tauri.conf.json` & `src-tauri/src/lib.rs` (config & host composition root, file-I/O)

**Analogs:** `src-tauri/tauri.conf.json`, `src-tauri/src/lib.rs`

**Bundle configuration** (`src-tauri/tauri.conf.json` lines 26-34):
```json
  "bundle": {
    "active": false,
    "icon": [
      "icons/32x32.png",
      "icons/128x128.png",
      "icons/icon.ico"
    ]
  }
```

**Pure-helper + Tauri `setup` resource resolution** (`src-tauri/src/lib.rs` lines 32-47, 94-121):
```rust
pub fn parse_launch_options<I, S>(args: I) -> LaunchOptions { ... }
// ...
.setup(move |app| {
    let config_store = ConfigStore::from_environment(None)
        .map_err(|err| -> Box<dyn std::error::Error> { Box::new(err) })?;
    // ...
})
```
- **Apply to Phase 2:** Add Tauri v2 object-map `"resources"` under `"bundle"` in `src-tauri/tauri.conf.json` (AFTER committing `data/models/*.rten`, `data/vision/default_profile.toml`, and `data/dictionaries/bss_quests.toml` so `tauri::generate_context!()` compiles cleanly). Add a pure, unit-testable `resolve_data_asset_dir(bundled_dir: Option<PathBuf>, dev_fallback: PathBuf) -> PathBuf` helper in `src-tauri/src/lib.rs` matching `parse_launch_options`'s unit-test style.

---

## Shared Patterns

### 1. Workspace Clippy & Pure-Crate Safety Rules
**Source:** `Cargo.toml` (lines 14-16), `clippy.toml`, `crates/prism-sim-harness/tests/safety_boundaries.rs` (lines 31-38, 99-111)
**Apply to:** Every new/modified Rust file in `prism-vision`, `prism-core`, `prism-sim-harness`, and `src-tauri`
- Zero `.unwrap()` in production `src/` code (`unwrap_used = "deny"`; tests may use `.unwrap()`/`.expect()` via `clippy.toml`).
- Zero `std::thread::sleep` anywhere (`disallowed_methods = "deny"`). Use `Clock::sleep_interruptible` / `SafeInputController::wait`.
- Zero `windows::`, `windows_sys::`, `winapi::`, or `tauri::` references inside any `PURE_CRATES` member (`prism-vision`, `prism-core`, `prism-sim-harness`).
- All arithmetic on pixel dimensions/buffer sizes uses `checked_mul` / `saturating_*` / explicit clamping.

### 2. Sanitized `thiserror` Domain Errors (Zero Host Path Leakage)
**Source:** `crates/prism-core/src/config.rs` (lines 60-110), `crates/prism-core/src/engine.rs` (lines 88-146)
**Apply to:** `crates/prism-vision/src/lib.rs` (`VisionError`), `crates/prism-vision/src/profile.rs`, `crates/prism-vision/src/ocr/model_loader.rs`, `crates/prism-core/src/quest_scanner.rs`
- Model every failure as a structured `thiserror::Error` enum with static reason codes or numeric metadata (`expected`/`actual`, `width`/`height`, `kind: ErrorKind`).
- Never embed raw `PathBuf`, username-bearing paths, or raw `std::io::Error` strings in `VisionError` variants propagated toward `IpcError`.

### 3. Bounded, Symlink-Safe File I/O & Atomic Persistence
**Source:** `crates/prism-core/src/config.rs` (lines 340-405, 560-576), `crates/prism-sim-harness/src/bin/prism_sim.rs` (lines 48-150)
**Apply to:** `profile.rs`, `ocr/dictionary.rs`, `ocr/model_loader.rs`, `scrub.rs`, and any CLI file writer
- Reject `Component::ParentDir` (`..`) on user-supplied output paths.
- Inspect `fs::symlink_metadata` before reading or writing to reject symlinks.
- Enforce hard byte ceilings with `File::take(MAX_BYTES + 1)` (`MAX_VISION_TOML_BYTES`, `MAX_MODEL_FILE_BYTES = 32 MiB`) before parsing or hashing.
- Write modified PNGs/JSONs via `NamedTempFile::new_in(parent)` + `sync_all()` + `persist()`.

### 4. Deterministic Seeded Randomness & SHA-256 Hashing
**Source:** `crates/prism-sim-harness/src/lib.rs` (lines 20-23, 302-309, 922)
**Apply to:** `crates/prism-vision/src/perturb.rs`, `crates/prism-vision/src/ocr/model_loader.rs`, `crates/prism-vision/tests/perturbations.rs`
- Use `rand_chacha::ChaCha8Rng::seed_from_u64(seed)` with `rand::RngExt` (`rand 0.10.5`).
- Format `sha2::Sha256` digests via lowercase `{byte:02x}` into a preallocated 64-byte `String` and compare against pinned compile-time constants.

### 5. Hexagonal Test Harness & Cross-OS Integration Tests
**Source:** `crates/prism-core/tests/engine_runner.rs` (lines 1-60), `crates/prism-sim-harness/tests/trace_snapshots.rs` (lines 1-40)
**Apply to:** `crates/prism-vision/tests/{hud_fixtures,perturbations,quest_ocr_fixtures}.rs`, `crates/prism-sim-harness/tests/quest_log_scan.rs`
- Resolve workspace fixture/data paths relative to `env!("CARGO_MANIFEST_DIR")` (just like `workspace_root_from_manifest()` in `safety_boundaries.rs` lines 694-700) so tests work identically on `ubuntu-latest` and `windows-latest` regardless of working directory.
- Keep all test assertions deterministic and free of wall-clock sleeps or OS fonts.

---

## No Analog Found

Files with no close match in the codebase (planner should follow `02-RESEARCH.md` patterns directly):

| File | Role | Data Flow | Reason |
|------|------|-----------|--------|
| `crates/prism-vision/src/color.rs` | utility | transform | First image/pixel HSV, luminance, scanline, and contrast/polarity preprocessing module in the repo. |
| `crates/prism-vision/src/ocr/ocrs_recognizer.rs` | service | transform | First `ocrs 0.14.0` + `rten 0.28.0` neural OCR integration (`OcrEngineParams` builder, `ImageSource`, `TextLine::bounding_rect`). |
| `crates/prism-vision/src/quest_log.rs` | service | transform | First 1D vertical NCC frame-strip stitcher, scroll-bottom plateau detector, visual green-bar completion cue correlator, and lossless `ParsedQuestLog` parser. |
| `crates/prism-vision/tests/quest_ocr_fixtures.rs` | test | batch / file-I/O | First real-model offline OCR & multi-frame scroll-stitching integration test suite. |
| `data/models/*.rten` + `data/vision/default_profile.toml` + `data/dictionaries/bss_quests.toml` | config / assets | file-I/O | First committed declarative vision profiles, BSS quest vocabulary dictionary, and bundled neural weights under `data/`. |
| `tests/fixtures/` (`hud/`, `quest_logs/`, `fonts/`, `README.md`) | test fixtures | file-I/O | First versioned PNG screenshot fixture corpus, typed TOML manifests, and committed Apache-2.0 font (`Roboto-Bold.ttf`) under `tests/fixtures/`. |

---

## Metadata

**Analog search scope:** `Cargo.toml`, `deny.toml`, `clippy.toml`, `crates/prism-vision/`, `crates/prism-ports/`, `crates/prism-core/`, `crates/prism-plugins-api/`, `crates/prism-sim-harness/`, `src-tauri/`
**Files scanned:** 19 tracked source/config/test files (verified via `git ls-files`)
**Pattern extraction date:** 2026-12-31
