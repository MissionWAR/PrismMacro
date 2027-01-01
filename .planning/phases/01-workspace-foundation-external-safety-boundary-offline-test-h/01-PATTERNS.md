# Phase 01: Workspace Foundation, External Safety Boundary & Offline Test Harness - Pattern Map

**Mapped:** 2026-12-30
**Files analyzed:** 49
**Analogs found:** 0 / 49 *(greenfield repository — no application source code exists yet; canonical patterns extracted from tracked Phase 1 research, UI contract, architecture spec, and project-local skill rules)*

> **Greenfield Note:** `git ls-files` confirms this repository currently contains only planning artifacts (`.planning/`), project-local agent skills (`.agents/skills/`), `GEMINI.md`, `README.md`, and `skills-lock.json`. Zero Rust crates, Tauri host files, or React/TypeScript files exist on disk yet. Every Phase 1 file is classified below with its closest tracked blueprint/skill reference and concrete code excerpts so the planner can emit copy-ready, convention-aligned tasks from Wave 1 onward.

## File Classification

| New/Modified File | Role | Data Flow | Closest Analog | Match Quality |
|-------------------|------|-----------|----------------|---------------|
| `Cargo.toml` | config | batch | none (blueprint: `01-RESEARCH.md` lines 651–654) | none (greenfield) |
| `.cargo/config.toml` | config | transform | none (blueprint: `01-RESEARCH.md` lines 570–575) | none (greenfield) |
| `clippy.toml` | config | batch | none (blueprint: `01-RESEARCH.md` lines 641–648) | none (greenfield) |
| `deny.toml` | config | batch | none (blueprint: `01-RESEARCH.md` lines 595–637) | none (greenfield) |
| `.gitattributes` | config | file-I/O | none (blueprint: `01-RESEARCH.md` lines 441–446) | none (greenfield) |
| `.github/workflows/ci.yml` | config | batch | none (blueprint: `01-CONTEXT.md` D-05/D-07, `01-RESEARCH.md` lines 459–463) | none (greenfield) |
| `package.json` | config | batch | none (blueprint: `01-RESEARCH.md` lines 206–215) | none (greenfield) |
| `vite.config.ts` | config | batch | none (blueprint: `01-RESEARCH.md` lines 295–298) | none (greenfield) |
| `vitest.config.ts` | config | batch | none (blueprint: `01-RESEARCH.md` lines 296, 783–788) | none (greenfield) |
| `tsconfig.json` / `tsconfig.app.json` / `tsconfig.node.json` | config | batch | none (blueprint: `01-RESEARCH.md` lines 297, 742) | none (greenfield) |
| `components.json` | config | batch | none (blueprint: `01-RESEARCH.md` lines 215, 725; `01-UI-SPEC.md` lines 20–24) | none (greenfield) |
| `index.html` | config | render | none (blueprint: `01-UI-SPEC.md` line 105) | none (greenfield) |
| `data/.gitkeep` & `tests/fixtures/.gitkeep` | config | file-I/O | none (blueprint: `01-CONTEXT.md` D-02) | none (greenfield) |
| `crates/prism-protocol/Cargo.toml` & `src/lib.rs` | model | transform | none (blueprint: `01-RESEARCH.md` lines 578–590) | none (greenfield) |
| `crates/prism-protocol/tests/ts_drift.rs` | test | file-I/O | none (blueprint: `01-RESEARCH.md` lines 397, 441–446, 578–590) | none (greenfield) |
| `crates/prism-ports/Cargo.toml` & `src/lib.rs` | model | event-driven | none (blueprint: `.planning/research/ARCHITECTURE.md` lines 95–151) | none (greenfield) |
| `crates/prism-plugins-api/Cargo.toml` & `src/lib.rs` | service | transform | none (blueprint: `01-RESEARCH.md` lines 369–373; `ARCHITECTURE.md` lines 371–384) | none (greenfield) |
| `crates/prism-vision/Cargo.toml` & `src/lib.rs` | service | transform | none (blueprint: `01-RESEARCH.md` lines 107, 304) | none (greenfield) |
| `crates/prism-core/Cargo.toml` & `src/lib.rs` | service | event-driven | none (blueprint: `01-RESEARCH.md` lines 105, 305) | none (greenfield) |
| `crates/prism-core/src/input.rs` | service | event-driven | none (blueprint: `01-RESEARCH.md` lines 482–566) | none (greenfield) |
| `crates/prism-core/src/config.rs` | service | CRUD | none (blueprint: `01-RESEARCH.md` lines 376–382) | none (greenfield) |
| `crates/prism-core/src/engine.rs` | service | event-driven | none (blueprint: `ARCHITECTURE.md` lines 346–367; `01-RESEARCH.md` lines 305, 373) | none (greenfield) |
| `crates/prism-platform-win32/Cargo.toml` & `src/lib.rs` | provider | event-driven | none (blueprint: `01-RESEARCH.md` lines 108, 306) | none (greenfield) |
| `crates/prism-sim-harness/Cargo.toml` & `src/lib.rs` | service | batch | none (blueprint: `01-RESEARCH.md` lines 360–367) | none (greenfield) |
| `crates/prism-sim-harness/src/bin/prism_sim.rs` | controller | batch | none (blueprint: `01-CONTEXT.md` D-09; `01-RESEARCH.md` lines 307, 811) | none (greenfield) |
| `crates/prism-sim-harness/tests/safety_boundaries.rs` | test | file-I/O | none (blueprint: `01-RESEARCH.md` lines 347–356, 427–432) | none (greenfield) |
| `crates/prism-sim-harness/tests/trace_snapshots.rs` | test | transform | none (blueprint: `01-CONTEXT.md` D-11; `01-RESEARCH.md` lines 809) | none (greenfield) |
| `crates/prism-sim-harness/tests/soak_12h.rs` | test | batch | none (blueprint: `01-CONTEXT.md` D-10/D-11; `01-RESEARCH.md` lines 360–367, 810) | none (greenfield) |
| `src-tauri/Cargo.toml` & `build.rs` | config | batch | none (blueprint: `01-RESEARCH.md` lines 309–310) | none (greenfield) |
| `src-tauri/tauri.conf.json` | config | batch | none (blueprint: `01-CONTEXT.md` D-01; `01-RESEARCH.md` lines 311, 728; `01-UI-SPEC.md` line 74) | none (greenfield) |
| `src-tauri/capabilities/default.json` | config | request-response | none (blueprint: `01-RESEARCH.md` lines 313, 839) | none (greenfield) |
| `src-tauri/icons/{32x32.png,128x128.png,icon.ico}` | config | file-I/O | none (blueprint: `01-RESEARCH.md` lines 449–455) | none (greenfield) |
| `src-tauri/src/main.rs` & `src/lib.rs` | provider | event-driven | none (blueprint: `01-RESEARCH.md` lines 695–720) | none (greenfield) |
| `src-tauri/src/supervisor.rs` | service | streaming | none (blueprint: `01-CONTEXT.md` D-15; `01-RESEARCH.md` lines 318, 386–390) | none (greenfield) |
| `src-tauri/src/commands.rs` | controller | request-response | none (blueprint: `01-CONTEXT.md` D-15; `01-RESEARCH.md` lines 319, 386, 713–716) | none (greenfield) |
| `src/types/generated/*.ts` | model | transform | none (blueprint: `01-CONTEXT.md` D-04; `01-RESEARCH.md` lines 328, 434–446) | none (greenfield) |
| `src/lib/utils.ts` | utility | transform | none (skill ref: `.agents/skills/shadcn/rules/styling.md` lines 134–148) | none (greenfield) |
| `src/lib/ipc.ts` | service | request-response | none (blueprint: `01-CONTEXT.md` D-15; `01-RESEARCH.md` lines 325, 384–392) | none (greenfield) |
| `src/store/macroStore.ts` | store | event-driven | none (blueprint: `01-RESEARCH.md` lines 327, 392; `01-UI-SPEC.md` lines 159–162) | none (greenfield) |
| `src/index.css` | config | render | none (blueprint: `01-UI-SPEC.md` lines 105–123) | none (greenfield) |
| `src/main.tsx` | provider | render | none (blueprint: `01-RESEARCH.md` line 321) | none (greenfield) |
| `src/components/ui/{button,badge,card,separator,scroll-area,alert,empty}.tsx` | component | render | none (skill ref: `.agents/skills/shadcn/rules/base-vs-radix.md`, `composition.md`) | none (greenfield) |
| `src/App.tsx` | component | event-driven | none (blueprint: `01-UI-SPEC.md` lines 131–171) | none (greenfield) |
| `src/components/SidebarNav.tsx` | component | request-response | none (blueprint: `01-UI-SPEC.md` lines 149–150; `.agents/skills/shadcn/rules/icons.md`) | none (greenfield) |
| `src/components/ControlBar.tsx` | component | request-response | none (blueprint: `01-UI-SPEC.md` lines 151–158; `.agents/skills/shadcn/rules/icons.md`) | none (greenfield) |
| `src/components/StatusSummary.tsx` | component | streaming | none (blueprint: `01-UI-SPEC.md` lines 95–101, 146, 200–206) | none (greenfield) |
| `src/components/LogStream.tsx` | component | streaming | none (blueprint: `01-UI-SPEC.md` lines 147, 179–180, 200–206; `.agents/skills/shadcn/rules/composition.md` lines 69–82) | none (greenfield) |
| `src/components/IpcErrorAlert.tsx` & `DeferredSectionCard.tsx` | component | render | none (blueprint: `01-UI-SPEC.md` lines 163, 169, 181–183; `.agents/skills/shadcn/rules/composition.md` lines 57–64, 145–157) | none (greenfield) |
| `src/test/setup.ts` | test | config | none (blueprint: `01-RESEARCH.md` lines 657–677) | none (greenfield) |
| `src/test/ipc.test.ts` | test | request-response | none (blueprint: `01-RESEARCH.md` lines 336, 680–693, 813) | none (greenfield) |
| `src/test/App.test.tsx` | test | event-driven | none (blueprint: `01-RESEARCH.md` lines 680–693, 814; `01-UI-SPEC.md` lines 200–207) | none (greenfield) |

## Pattern Assignments

Because no application source files exist yet, each assignment below extracts the exact, concrete blueprint code and conventions from tracked project research and project-local skill files.

### Workspace Guardrails: `Cargo.toml`, `.cargo/config.toml`, `clippy.toml`, `deny.toml`, `.gitattributes`, `.github/workflows/ci.yml` (config, batch)

**Tracked Blueprint Sources:**
- `01-RESEARCH.md` lines 441–463, 570–575, 595–654
- `01-CONTEXT.md` D-01, D-04, D-05, D-06, D-07, D-08

**Workspace lints & Clippy config** (`01-RESEARCH.md` lines 641–654):
```toml
# clippy.toml
allow-unwrap-in-tests = true
allow-expect-in-tests = true

disallowed-methods = [
    { path = "std::thread::sleep", reason = "Use Clock::sleep_interruptible via SafeInputController so Pause/Stop never hangs or leaks held keys." },
]
```
```toml
# Root Cargo.toml
[workspace.lints.clippy]
unwrap_used = "deny"
disallowed_methods = "deny"
```
Every member crate's `Cargo.toml` must inherit `[lints] workspace = true`.

**`ts-rs` environment config** (`01-RESEARCH.md` lines 570–575):
```toml
# .cargo/config.toml
[env]
TS_RS_EXPORT_DIR = { value = "src/types/generated", relative = true }
TS_RS_LARGE_INT = "number"
```

**`deny.toml` v2 schema with `wrappers` isolation** (`01-RESEARCH.md` lines 595–637):
```toml
[graph]
targets = ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"]
all-features = false

[bans]
multiple-versions = "warn"
wildcards = "deny"
deny = [
    { crate = "rdev", reason = "Uses WH_KEYBOARD_LL global hooks (violates FOUND-01)" },
    { crate = "enigo", reason = "Lacks explicit hardware scan-code control required by Roblox" },
    { crate = "interception", reason = "Kernel input driver violates 100% external boundary (FOUND-01)" },
    { crate = "read-process-memory", reason = "Memory reading violates FOUND-01" },
    { crate = "dll-syringe", reason = "DLL injection violates FOUND-01" },
    { crate = "ort", reason = "ML runtime forbidden in v1 default builds" },
    { crate = "opencv", reason = "C++ OpenCV forbidden in v1 lightweight builds" },
    { crate = "windows", wrappers = ["prism-platform-win32"] },
    { crate = "xcap", wrappers = ["prism-platform-win32"] },
    { crate = "windows-capture", wrappers = ["prism-platform-win32"] },
]
```

**Dual-OS CI rule** (`01-RESEARCH.md` lines 459–463):
- `ubuntu-latest`: run pure crates explicitly (`cargo test -p prism-protocol -p prism-ports -p prism-plugins-api -p prism-vision -p prism-core -p prism-sim-harness` + matching `cargo clippy --all-targets -- -D warnings`), `EmbarkStudios/cargo-deny-action@v2`, and `pnpm install --frozen-lockfile && pnpm typecheck && pnpm test --run && pnpm build`. Do **not** run bare `cargo test --workspace` on Ubuntu (`src-tauri` needs Linux GTK/WebKit headers).
- `windows-latest`: run `pnpm build` first (creates `dist/` required by `tauri::generate_context!()`), then `cargo test --workspace && cargo clippy --workspace --all-targets -- -D warnings`.

---

### `crates/prism-protocol/src/lib.rs` & `tests/ts_drift.rs` (model & test, transform / file-I/O)

**Tracked Blueprint Sources:**
- `01-RESEARCH.md` lines 384–397, 434–446, 578–590
- `01-CONTEXT.md` D-04, D-15

**Core DTO & Export Pattern** (`01-RESEARCH.md` lines 578–590):
```rust
use std::path::Path;
use ts_rs::{Config, ExportError, TS};

pub fn export_all_ts_bindings(out_dir: &Path) -> Result<(), ExportError> {
    let cfg = Config::from_env().with_out_dir(out_dir);
    EngineSnapshot::export_all(&cfg)?;
    IpcError::export_all(&cfg)?;
    LogEvent::export_all(&cfg)?;
    AppConfig::export_all(&cfg)?;
    Ok(())
}
```

**Drift Test Pattern (`tests/ts_drift.rs`):**
- Export all DTOs into a `tempfile::TempDir` via `export_all_ts_bindings(temp.path())`.
- If `std::env::var("UPDATE_TS_BINDINGS").as_deref() == Ok("1")`, copy generated files into `<workspace_root>/src/types/generated/`.
- Otherwise compare file set and contents against committed `<workspace_root>/src/types/generated/*.ts` after normalizing `\r\n` → `\n` (prevents Windows CRLF CI flakes). Never silently overwrite committed bindings during normal `cargo test`.

---

### `crates/prism-ports/src/lib.rs` (model/interface, event-driven)

**Tracked Blueprint Source:** `.planning/research/ARCHITECTURE.md` lines 95–151

**Six Pure Port Traits Pattern:**
```rust
pub trait ScreenCapture: Send + Sync {
    fn capture_client_frame(&self, window: WindowId) -> Result<FrameBuffer, CaptureError>;
}

pub trait InputDriver: Send {
    fn key_down(&mut self, key: LogicalKey) -> Result<(), InputError>;
    fn key_up(&mut self, key: LogicalKey) -> Result<(), InputError>;
    fn mouse_move_normalized(&mut self, x_norm: f32, y_norm: f32) -> Result<(), InputError>;
    fn mouse_move_relative(&mut self, dx: i32, dy: i32) -> Result<(), InputError>;
    fn mouse_down(&mut self, button: MouseButton) -> Result<(), InputError>;
    fn mouse_up(&mut self, button: MouseButton) -> Result<(), InputError>;
    fn mouse_scroll(&mut self, delta_notches: i32) -> Result<(), InputError>;
}

pub trait WindowManager: Send + Sync {
    fn find_game_window(&self) -> Result<Option<WindowInfo>, WindowError>;
    fn focus_window(&self, id: WindowId) -> Result<(), WindowError>;
    fn is_foreground(&self, id: WindowId) -> Result<bool, WindowError>;
}

pub trait Clock: Send + Sync {
    fn now_ms(&self) -> u64;
    fn sleep_interruptible(&self, duration: Duration, signal: &RunSignal) -> WaitOutcome;
}

pub trait HotkeyProvider: Send {
    fn register(&mut self, bindings: HotkeyConfig) -> Result<HotkeyReceiver, HotkeyError>;
}

pub trait GameLauncher: Send + Sync {
    fn launch_roblox_uri(&self, uri: &str) -> Result<(), LaunchError>;
    fn is_roblox_running(&self) -> bool;
    fn close_roblox_gracefully(&self) -> Result<(), LaunchError>;
}
```
Include `WaitOutcome::{Completed, Paused, Stopped, FocusLost}` and lock-free `AtomicU8`/`Condvar`-backed `RunSignal` so `prism-ports` remains pure and zero-tokio.

---

### `crates/prism-plugins-api/src/lib.rs` & `crates/prism-vision/src/lib.rs` (service, transform)

**Tracked Blueprint Sources:**
- `01-RESEARCH.md` lines 369–373
- `.planning/research/ARCHITECTURE.md` lines 371–384

**Versioned Plugin Seam Pattern (Zero `InputDriver` Access):**
```rust
pub const PLUGIN_API_VERSION: u32 = 1;

pub trait GatherStrategy: Send {
    fn id(&self) -> &'static str;
    fn api_version(&self) -> u32 { PLUGIN_API_VERSION }
    fn on_enter_field(&mut self, field_id: &str);
    /// Returns bounded data intents only (e.g. <= 500ms); never owns InputDriver.
    fn next_step(&mut self, frame: Option<&FrameBuffer>, facts: &GameFacts) -> StrategyAction;
}

pub trait VisionExtension: Send {
    fn id(&self) -> &'static str;
    fn api_version(&self) -> u32 { PLUGIN_API_VERSION }
    fn analyze_extension(&mut self, frame: &FrameBuffer) -> Vec<ExtensionSignal>;
}
```
Ship `StubGatherStrategy` (zero per-step allocations, bounded deterministic key-hold cycle) and `StubVisionPipeline` (pure `GameFacts` struct) with zero ML/AI/Win32 dependencies.

---

### `crates/prism-core/src/{input.rs,config.rs,engine.rs}` (service, event-driven & CRUD)

**Tracked Blueprint Sources:**
- `01-RESEARCH.md` lines 376–382, 482–566
- `01-CONTEXT.md` D-10, D-12, D-14

**`SafeInputController` RAII Pattern (`crates/prism-core/src/input.rs`, `01-RESEARCH.md` lines 482–566):**
```rust
pub struct SafeInputController<I: InputDriver, C: Clock> {
    driver: I,
    clock: C,
    held_keys: Vec<LogicalKey>,
    held_buttons: Vec<MouseButton>,
}

impl<I: InputDriver, C: Clock> SafeInputController<I, C> {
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
        match wait {
            WaitOutcome::Completed => { release_res?; Ok(StepOutcome::Completed) }
            WaitOutcome::Paused => { self.release_all_held(); release_res?; Ok(StepOutcome::Interrupted(SignalState::Paused)) }
            WaitOutcome::Stopped => { self.release_all_held(); release_res?; Ok(StepOutcome::Interrupted(SignalState::Stopped)) }
            WaitOutcome::FocusLost => { self.release_all_held(); release_res?; Ok(StepOutcome::Interrupted(SignalState::FocusLost)) }
        }
    }

    pub fn release_all_held(&mut self) {
        while let Some(key) = self.held_keys.pop() { let _ = self.driver.key_up(key); }
        while let Some(btn) = self.held_buttons.pop() { let _ = self.driver.mouse_up(btn); }
    }
}

impl<I: InputDriver, C: Clock> Drop for SafeInputController<I, C> {
    fn drop(&mut self) { self.release_all_held(); }
}
```

**Atomic TOML `ConfigStore` Pattern (`crates/prism-core/src/config.rs`, `01-RESEARCH.md` lines 376–382, 845):**
- Precedence: (1) explicit override dir → (2) `<exe_dir>/portable/profiles/` if `<exe_dir>/portable.flag` exists → (3) `%APPDATA%/PrismMacro/profiles/` (Linux fallback: `$XDG_CONFIG_HOME/PrismMacro/profiles/` or `$HOME/.config/PrismMacro/profiles/`).
- Validate profile name strictly (`^[A-Za-z0-9_-]{1,64}$`, reject `..`, `/`, `\`, NUL).
- Write atomically via `tempfile::NamedTempFile::new_in(&profiles_dir)` → write `toml::to_string_pretty(&cfg)` → `as_file().sync_all()` → `.persist(&target_path)`.

---

### `crates/prism-sim-harness/src/{lib.rs,bin/prism_sim.rs}` & `tests/{safety_boundaries.rs,trace_snapshots.rs,soak_12h.rs}` (service/CLI/test, batch & file-I/O)

**Tracked Blueprint Sources:**
- `01-RESEARCH.md` lines 347–367, 427–432, 804–811
- `01-CONTEXT.md` D-06, D-08, D-09, D-10, D-11

**Shared-Handle Recording Pattern (`RecordingInputDriver`):**
- Keep `Vec<RecordedInputEvent>` (`{ virtual_ms: u64, action: RecordedAction }`) and active held-key ledger inside `Arc<Mutex<RecorderState>>`.
- Expose `driver.handle() -> RecorderHandle` before transferring ownership into `SafeInputController` so `std::panic::catch_unwind` chaos tests can assert `handle.held_keys().is_empty()` and verify LIFO `KeyUp` events after an unwind.

**Fault-Injecting `VirtualClock` Pattern:**
- Maintain `now_ms: AtomicU64` + interior-mutable sorted `VecDeque<ScheduledFault>`.
- In `sleep_interruptible(duration, signal)`: if a scheduled fault falls in `[t0, t0 + d]`, advance to `t_fault`, mutate `signal` (`request_stop` / `request_pause` / `notify_focus_lost`) or `panic!("injected chaos panic")`, and return the corresponding `WaitOutcome`.

**Layer 1 Safety Boundary Test (`tests/safety_boundaries.rs`):**
- Inspect `cargo_metadata::MetadataCommand::new().exec()` in 3 distinct scopes (avoiding transitive `windows-sys` false positives from `tempfile`/`tokio` on Windows):
  1. Pure crates (`prism-core`, `prism-vision`, `prism-ports`, `prism-protocol`, `prism-plugins-api`): zero **direct** deps on `windows`, `windows-sys`, `windows-core`, `winapi`, `xcap`, `windows-capture`, `tauri*`, `wry`, `tao`, `global-hotkey`.
  2. Pure crates: zero **transitive** deps on `tauri`, `tauri-runtime`, `wry`, `tao`, `xcap`, `windows-capture`, `global-hotkey`.
  3. Repo-wide default graph: zero direct OR transitive deps on banned hook/memory/injection/driver crates (`rdev`, `device_query`, `enigo`, `inputbot`, `interception`, `read-process-memory`, `process-memory`, `dll-syringe`, `retour`, `detour`, `minhook`, `winhook`) or v1-forbidden ML/CV crates (`ort`, `opencv`, `candle-core`, `candle-nn`, `tch`).
- Scan all `crates/**/src/**/*.rs` and `src-tauri/src/**/*.rs` for banned Win32 exploitation/hook tokens (`SetWindowsHookEx`, `WH_KEYBOARD_LL`, `WH_MOUSE_LL`, `ReadProcessMemory`, `WriteProcessMemory`, `OpenProcess`, `VirtualAllocEx`, `CreateRemoteThread`, `LoadLibrary`, `NtReadVirtualMemory`, `interception_create_context`), plus `windows::`, `windows_sys::`, `winapi::`, `tauri::` inside the 5 pure crates.

---

### `src-tauri/src/{main.rs,lib.rs,supervisor.rs,commands.rs}` & `tauri.conf.json` / `capabilities/default.json` (provider/service/controller, event-driven & request-response)

**Tracked Blueprint Sources:**
- `01-RESEARCH.md` lines 311–319, 384–390, 449–470, 695–720
- `01-CONTEXT.md` D-01, D-09, D-15

**Composition Root Pattern (`src-tauri/src/lib.rs`, `01-RESEARCH.md` lines 695–720):**
```rust
use tauri::{Emitter, Manager};

pub fn run() {
    let dry_run = std::env::args().any(|arg| arg == "--dry-run");
    let mut builder = tauri::Builder::default();

    #[cfg(desktop)]
    if !dry_run {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }));
    }

    builder = builder.plugin(tauri_plugin_log::Builder::new().build());

    builder
        .setup(move |app| {
            // Register MacroSupervisor managed state (SimAdapter under --dry-run, Win32Stub otherwise)
            let _ = app.handle();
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
        .run(tauri::generate_context!())
        .expect("error while running Prism Macro");
}
```
- **Event emission rule:** Use `app.emit("prism://snapshot", &snapshot)` (throttled `<= 10 Hz` / `>= 100ms` during active ticks, immediate on lifecycle state transitions) and `app.emit("prism://log", &log_event)`. Never use `app.emit_to` (unsupported by `@tauri-apps/api/mocks`).
- **Command error contract:** Every `#[tauri::command]` returns `Result<T, IpcError>`.
- **Capabilities (`src-tauri/capabilities/default.json`):** Least-privilege `["core:default", "log:default"]` only.

---

### `src/lib/ipc.ts` & `src/store/macroStore.ts` (service & store, request-response / event-driven)

**Tracked Blueprint Sources:**
- `01-RESEARCH.md` lines 325–327, 384–392
- `01-UI-SPEC.md` lines 159–162
- `.agents/skills/vercel-react-best-practices/rules/rerender-derived-state.md` lines 1–29

**IPC Boundary Pattern (`src/lib/ipc.ts`):**
- Sole file importing `invoke` from `@tauri-apps/api/core` and `listen` from `@tauri-apps/api/event`.
- All DTO types imported strictly from `@/types/generated/*` (`EngineSnapshot`, `IpcError`, `LogEvent`, `AppConfig`).
- Export typed functions (`getSnapshot`, `startMacro`, `pauseMacro`, `resumeMacro`, `stopMacro`, `listProfiles`, `loadProfile`, `saveProfile`) and event subscription helpers (`onSnapshot`, `onLog`) targeting `"prism://snapshot"` and `"prism://log"`.
- Normalize rejected invoke errors into typed `IpcError` (`{ code, message, details }`) so components never parse raw unknown throws.

**Zustand Store Pattern (`src/store/macroStore.ts`):**
- Holds `snapshot: EngineSnapshot | null`, `hydrated: boolean`, `activeSection: NavSection`, `logs: LogEvent[]`, `lastError: IpcError | null`.
- Enforce FIFO cap `MAX_LOG_ENTRIES = 500` on `appendLog`.
- Components subscribe with narrow atomic selectors (`useMacroStore((s) => s.activeSection)`, `useMacroStore((s) => s.snapshot?.lifecycle)`) so `<= 10 Hz` snapshot updates do not re-render `SidebarNav` or inactive views.

---

### Frontend Shell Components: `src/App.tsx`, `src/components/{SidebarNav,ControlBar,StatusSummary,LogStream,IpcErrorAlert,DeferredSectionCard}.tsx`, `src/components/ui/*.tsx` (component, render / event-driven)

**Tracked Skill & Contract Sources:**
- `01-UI-SPEC.md` lines 35–190
- `.agents/skills/shadcn/rules/base-vs-radix.md` lines 33–73
- `.agents/skills/shadcn/rules/composition.md` lines 57–83, 145–157, 214–222
- `.agents/skills/shadcn/rules/styling.md` lines 25–148
- `.agents/skills/shadcn/rules/icons.md` lines 14–99

**Base UI Composition Pattern (`.agents/skills/shadcn/rules/base-vs-radix.md` lines 40–66):**
```tsx
// Use Base UI `render` prop — NEVER Radix `asChild`.
// Add `nativeButton={false}` when rendering a non-button element.
<Button render={<a href="/docs" />} nativeButton={false}>
  Read the docs
</Button>
```

**Button Icon Pattern (`.agents/skills/shadcn/rules/icons.md` lines 26–37):**
```tsx
// Pass data-icon="inline-start" — NO manual size-4 / w-4 h-4 classes inside shadcn components.
<Button>
  <PlayIcon data-icon="inline-start" />
  Start Macro
</Button>
```

**Composition Primitives Pattern (`.agents/skills/shadcn/rules/composition.md` lines 59–82, 149–156, 218–221):**
```tsx
// Error callout -> Alert (with role="alert" / aria-live="polite" + accessible dismiss)
<Alert variant="destructive" role="alert" aria-live="polite">
  <AlertTitle>{error.code}: {error.message}</AlertTitle>
  <AlertDescription>Check that the Prism Macro backend is running, then retry the action.</AlertDescription>
</Alert>

// Empty log state -> Empty
<Empty>
  <EmptyHeader>
    <EmptyMedia variant="icon"><TerminalIcon /></EmptyMedia>
    <EmptyTitle>No activity logged yet</EmptyTitle>
    <EmptyDescription>Select Start Macro to begin a dry-run session and stream live engine events here.</EmptyDescription>
  </EmptyHeader>
</Empty>

// Cards -> full CardHeader/CardTitle/CardDescription/CardContent; dividers -> <Separator />; pills -> <Badge>
```

**Styling Conventions (`.agents/skills/shadcn/rules/styling.md` lines 34–148):**
- Semantic color tokens only (`bg-background`, `bg-card`, `bg-primary`, `text-muted-foreground`, `text-destructive`) — zero raw Tailwind palette classes (`bg-amber-500`, `text-gray-400`) and zero manual `dark:` overrides.
- Layout with `flex` / `flex-col` + `gap-*` — never `space-x-*` / `space-y-*`.
- Conditional classes via `cn()` (`@/lib/utils`).
- Tabular numeric alignment (`tabular-nums`) on `virtual_ms`, `tick_count`, log timestamps, and `N / 500` counter.

---

### Frontend Tests: `src/test/{setup.ts,ipc.test.ts,App.test.tsx}` (test, config / request-response / event-driven)

**Tracked Blueprint Source:** `01-RESEARCH.md` lines 657–693

**Vitest + `jsdom` WebCrypto Shim & `mockIPC` Pattern (`01-RESEARCH.md` lines 657–693):**
```typescript
// src/test/setup.ts
import "@testing-library/jest-dom/vitest";
import { randomFillSync } from "node:crypto";
import { afterEach, beforeAll } from "vitest";
import { cleanup } from "@testing-library/react";
import { clearMocks } from "@tauri-apps/api/mocks";

beforeAll(() => {
  Object.defineProperty(window, "crypto", {
    configurable: true,
    value: {
      getRandomValues: <T extends ArrayBufferView>(buffer: T): T => {
        randomFillSync(buffer as NodeJS.ArrayBufferView);
        return buffer;
      },
    },
  });
});

afterEach(() => {
  cleanup();
  clearMocks();
});
```
```typescript
// Usage in ipc.test.ts / App.test.tsx
mockIPC((cmd, args) => { /* return typed EngineSnapshot / null / throw IpcError */ }, { shouldMockEvents: true });
await emit("prism://snapshot", snapshotPayload);
await emit("prism://log", logPayload);
```

## Shared Patterns

### 1. External Safety & Workspace Lint Policy (`FOUND-01`)
**Source:** `01-RESEARCH.md` lines 347–356, 595–654 (`clippy.toml`, `deny.toml`, `safety_boundaries.rs`)
**Apply to:** All 7 `crates/prism-*` crates and `src-tauri/`
- Every crate `Cargo.toml` sets `[lints] workspace = true` inheriting `unwrap_used = "deny"` and `disallowed_methods = "deny"` (`std::thread::sleep` banned in production code; allowed in tests via `allow-unwrap-in-tests = true`).
- Pure crates (`prism-protocol`, `prism-ports`, `prism-plugins-api`, `prism-vision`, `prism-core`) never import Win32, Tauri, or ML/CV crates.
- Only `prism-platform-win32` may depend on approved external Win32 crates (`windows`, later `xcap`/`windows-capture`), enforced via `deny.toml` `wrappers = ["prism-platform-win32"]`.

### 2. Single-Writer RAII Input Safety (`FOUND-02`)
**Source:** `01-RESEARCH.md` lines 482–566 (`SafeInputController`)
**Apply to:** `crates/prism-core`, `crates/prism-plugins-api`, `crates/prism-sim-harness`
- `SafeInputController` is the sole owner of `InputDriver`; plugins (`GatherStrategy`) return pure bounded `StrategyAction` intents only.
- All waits use `Clock::sleep_interruptible(duration, signal)`; every `Pause`, `Stop`, `FocusLost`, error, or panic unwind triggers LIFO `release_all_held()` (including inside `impl Drop`).

### 3. Structured Rust ↔ TypeScript IPC Contract (`FOUND-04`)
**Source:** `01-CONTEXT.md` D-04, D-15; `01-RESEARCH.md` lines 384–392, 570–590
**Apply to:** `crates/prism-protocol`, `src-tauri/src/{commands.rs,supervisor.rs}`, `src/types/generated/`, `src/lib/ipc.ts`, `src/test/{ipc,App}.test.ts`
- All DTOs derive `Serialize, Deserialize, TS` with `TS_RS_LARGE_INT = "number"` and live in `src/types/generated/` (verified by CRLF-normalized drift test).
- All Tauri commands return `Result<T, IpcError>` (`{ code, message, details }`).
- All backend broadcasts use `app.emit("prism://snapshot", ...)` (`<= 10 Hz`) and `app.emit("prism://log", ...)` — never `emit_to`.
- All frontend Tauri calls funnel exclusively through `src/lib/ipc.ts`.

### 4. shadcn/ui Base UI + Dark-Mode Semantic Styling
**Source:** `01-UI-SPEC.md` lines 105–171; `.agents/skills/shadcn/rules/{base-vs-radix,composition,styling,icons}.md`
**Apply to:** `src/index.css`, `src/App.tsx`, `src/components/*.tsx`, `src/components/ui/*.tsx`
- Base UI `render` prop (never Radix `asChild`), `data-icon="inline-start"` on button icons (no manual `size-4`), `flex`/`gap-*` (no `space-x-*`/`space-y-*`), `cn()` for conditional classes, semantic CSS tokens only (no raw palette colors or manual `dark:` classes), and full `Card`/`Alert`/`Empty`/`Separator`/`Badge`/`ScrollArea` composition.

## No Analog Found

This is a greenfield Phase 1 workspace; **all 49 files** listed in `## File Classification` have no existing source-code analog on disk yet. Planners should follow the concrete verified blueprints in `## Pattern Assignments` above alongside `01-RESEARCH.md`, `01-UI-SPEC.md`, and `.agents/skills/shadcn/rules/*.md`.

| File Group | Role | Data Flow | Reason |
|------------|------|-----------|--------|
| Root workspace & CI configs (`Cargo.toml`, `.cargo/config.toml`, `clippy.toml`, `deny.toml`, `.gitattributes`, `.github/workflows/ci.yml`, `package.json`, `vite.config.ts`, `vitest.config.ts`, `tsconfig*.json`, `components.json`, `index.html`) | config | batch / file-I/O | Greenfield repo — establishes Phase 1 workspace, 3-layer safety guardrails, and dual-OS CI from scratch |
| Pure Rust crates (`prism-protocol`, `prism-ports`, `prism-plugins-api`, `prism-vision`, `prism-core`) | model / service | event-driven / transform / CRUD | Greenfield repo — establishes Hexagonal ports, RAII `SafeInputController`, `ConfigStore`, and plugin seam |
| Platform stub & offline sim (`prism-platform-win32`, `prism-sim-harness`, `prism-sim` CLI, boundary/snapshot/12h soak tests) | provider / service / controller / test | batch / event-driven / file-I/O | Greenfield repo — establishes Win32 isolation boundary and 3-surface offline simulator |
| Tauri v2 host (`src-tauri/*`) | provider / service / controller / config | event-driven / streaming / request-response | Greenfield repo — establishes `--dry-run` composition root, `<= 10 Hz` supervisor, and `Result<T, IpcError>` commands |
| React 19 / Tailwind v4 / shadcn Base UI shell & Vitest suite (`src/*`) | component / service / store / model / test | render / request-response / streaming / event-driven | Greenfield repo — establishes 7-section dark shell, `src/lib/ipc.ts`, Zustand ring buffer, and `mockIPC` test harness |

## Metadata

**Analog search scope:** Full git-tracked repository (`git ls-files` — 122 tracked files: `.planning/`, `.agents/skills/`, `GEMINI.md`, `README.md`, `skills-lock.json`; 0 existing source files)
**Files scanned:** 12 tracked documents & project skill rule files (`01-CONTEXT.md`, `01-RESEARCH.md`, `01-UI-SPEC.md`, `01-VALIDATION.md`, `ARCHITECTURE.md`, 4 `shadcn` rule files, 2 `vercel-react-best-practices` rule files, `git ls-files`)
**Pattern extraction date:** 2026-12-30
