---
phase: 01-workspace-foundation-external-safety-boundary-offline-test-h
plan: "09"
subsystem: tauri-host
tags: [rust, tauri-v2, prism-app, ipc, supervisor, dry-run, throttle, csp, capabilities, tdd]

# Dependency graph
requires:
  - phase: 01-workspace-foundation-external-safety-boundary-offline-test-h
    provides: Atomic TOML ConfigStore inside pure prism-core (01-06), dark-mode React 19 desktop shell and Vite dist/ bundle with typed src/lib/ipc.ts contract (01-05, 01-07), and pure prism-sim-harness DryRunBundle streaming factory (01-08)
provides:
  - Workspace-integrated Tauri v2 desktop composition root (src-tauri/, package prism-app, lib prism_app_lib) inheriting [workspace.lints.clippy] (unwrap_used = deny, disallowed_methods = deny) with audited Tauri v2 crates (tauri 2.13.1, tauri-build 2.8.1, tauri-plugin-single-instance 2.5.5, tauri-plugin-log 2.10.2) and zero direct Win32 or banned crates
  - Locked src-tauri/tauri.conf.json (com.prismmacro.app, Prism Macro, 1024x680 / min 800x560, pnpm dev/build, http://localhost:1420, ../dist, strict self-only CSP free of unsafe-eval), least-privilege src-tauri/capabilities/default.json (["core:default", "log:default"] scoped strictly to ["main"]), and valid placeholder icons (32x32.png, 128x128.png, icon.ico)
  - Strict exact-token --dry-run CLI launch parser (LaunchOptions, parse_launch_options, should_enable_single_instance) bypassing tauri-plugin-single-instance on --dry-run while enforcing single-instance window focus recovery on default desktop launches
  - MacroSupervisor with TelemetrySink decoupling, <= 10 Hz SnapshotThrottle (immediate lifecycle-transition emission), streaming zero-retention DryRunBundle (--dry-run) and safe offline Win32AdapterStub (default Live Phase 1 stub), Condvar-paced worker loop (zero std::thread::sleep), race-safe pause/stop RunSignal interrupts, ConfigStore profile CRUD, and RAII Drop shutdown
  - All 8 #[tauri::command] IPC handlers in src-tauri/src/commands.rs (get_snapshot, start_macro, pause_macro, resume_macro, stop_macro, list_profiles, load_profile, save_profile) with 1:1 parity against src/lib/ipc.ts, Result<T, IpcError> envelopes, zero host filesystem path leakage, and TauriTelemetrySink broadcasting solely via app.emit
  - 10 offline unit/contract tests in prism-app (80 total workspace Rust tests + 29 Vitest frontend tests) passing with zero Clippy warnings
affects:
  - 01-10-PLAN.md
  - phase-05-win32-capture-input
  - phase-07-ui-polish
  - phase-08-installer-updater

# Actuals (#2632) & Plan Commit Ledger (#3968)
actuals:
  tokens: 34000
  basis: touched
  tasks: 3
  commits: 5
plan_head_before: 90cc87fc026d6475ce6a074f95c4de7e9cfca1e7
plan_head_after: 305192c8d67c5a25ee1cd9616a4854048b2da417

# Tech tracking
tech-stack:
  added:
    - tauri@2.13.1
    - tauri-build@2.8.1
    - tauri-plugin-single-instance@2.5.5
    - tauri-plugin-log@2.10.2
  patterns:
    - TelemetrySink trait abstraction decoupling MacroSupervisor broadcast logic from tauri::AppHandle so <= 10 Hz throttling, immediate lifecycle emits, Win32AdapterStub auto-pause, ConfigStore CRUD, and Drop key release verify headlessly without WebView2
    - Atomic is_running compare_exchange claim-before-signal in pause_macro so calling pause while Idle/Paused never mutates RunSignal while active Running pauses wake Condvar immediately and accept worker-synchronized Paused cleanly without racing non-idempotent MacroCommand::Pause
    - Condvar::wait_timeout worker pacing (DRY_RUN_TICK_PACE_MS = 100ms) with lock released before sink emission, ensuring zero std::thread::sleep usage and instant wake on Pause/Stop/Drop
    - Testable non-tauri::State delegate helpers (handle_get_snapshot..handle_save_profile) paired with static disk-level parity assertions against src/lib/ipc.ts, capabilities/default.json, and tauri.conf.json

key-files:
  created:
    - src-tauri/Cargo.toml
    - src-tauri/build.rs
    - src-tauri/tauri.conf.json
    - src-tauri/capabilities/default.json
    - src-tauri/icons/32x32.png
    - src-tauri/icons/128x128.png
    - src-tauri/icons/icon.ico
    - src-tauri/src/main.rs
    - src-tauri/src/lib.rs
    - src-tauri/src/supervisor.rs
    - src-tauri/src/commands.rs
  modified:
    - Cargo.toml
    - Cargo.lock
    - .gitignore

key-decisions:
  - "Added src-tauri/gen/schemas/ to .gitignore because tauri_build::build() regenerates desktop/windows ACL schema files at build time"
  - "Wrapped LiveStubEngine and DryRunBundle in Box variants inside SupervisorEngine and passed Arc::new(Win32AdapterStub::new()) to SafeInputController::new for Phase 1 safe offline Live mode"
  - "Used StubGatherStrategy::new().id() ('stub.gather.v1') in MacroSupervisor dry-run verification to match the canonical strategy identifier established in prism-plugins-api (Plan 01-03)"
  - "Removed the temporary Task 1 tracer #[tauri::command] fn get_snapshot from src-tauri/src/lib.rs before introducing commands::get_snapshot so Tauri v2's crate-root __cmd__get_snapshot macro never collides"

patterns-established:
  - "Composition Root Boundary (FOUND-01, D-01, D-02, D-08): src-tauri/ depends strictly on official Tauri v2 crates and internal workspace crates with zero direct windows/xcap/windows-capture imports, zero unsafe, zero unwrap/expect, and zero std::thread::sleep"
  - "Broadcast-Only Event Contract (D-15): TauriTelemetrySink emits exclusively via app.emit(EVENT_SNAPSHOT / EVENT_LOG, ...) with zero emit_to or emit_filter calls, preserving full compatibility with @tauri-apps/api/mocks"
  - "1:1 IPC Wire Parity Gate (FOUND-04): commands::tests mechanically verifies all 8 command names across src/lib/ipc.ts, src-tauri/src/commands.rs, and src-tauri/src/lib.rs plus least-privilege capabilities and strict CSP on every cargo test run"

requirements-completed:
  - FOUND-01
  - FOUND-02
  - FOUND-04

coverage:
  - id: D1
    description: "Workspace integration of src-tauri (prism-app / prism_app_lib), locked com.prismmacro.app tauri.conf.json with strict self-only CSP and 1024x680 (min 800x560) geometry, least-privilege capabilities/default.json (core:default, log:default on main), valid PNG/ICO placeholder icons, and zero direct Win32/banned dependencies"
    requirement: FOUND-01
    verification:
      - kind: other
        ref: "Node config & icon integrity check (tauri-config-and-icons-verified) + source audit (SOURCE_AUDIT_CLEAN)"
        status: pass
      - kind: unit
        ref: "src-tauri/src/commands.rs#tests::ipc_contract_parity_with_frontend_src_lib_ipc_ts"
        status: pass
      - kind: other
        ref: "cargo clippy --workspace --all-targets -- -D warnings && cargo fmt --check"
        status: pass
    human_judgment: false
  - id: D2
    description: "Launch flag parsing (--dry-run exact token), single-instance bypass under --dry-run, MacroSupervisor with streaming zero-retention DryRunBundle, safe offline Win32AdapterStub live stub, <= 10 Hz SnapshotThrottle with immediate lifecycle emission, Condvar worker pacing, ConfigStore profile CRUD, and RAII Drop held-key cleanup"
    requirement: FOUND-02
    verification:
      - kind: unit
        ref: "src-tauri/src/lib.rs#tests::parse_launch_options_defaults_to_live_with_single_instance"
        status: pass
      - kind: unit
        ref: "src-tauri/src/lib.rs#tests::parse_launch_options_enables_dry_run_and_disables_single_instance"
        status: pass
      - kind: unit
        ref: "src-tauri/src/supervisor.rs#tests::snapshot_throttle_enforces_10hz_and_emits_lifecycle_transitions_immediately"
        status: pass
      - kind: integration
        ref: "src-tauri/src/supervisor.rs#tests::supervisor_dry_run_streams_snapshots_and_logs_with_zero_stuck_keys"
        status: pass
      - kind: integration
        ref: "src-tauri/src/supervisor.rs#tests::supervisor_live_stub_mode_is_safe_offline_with_zero_real_input"
        status: pass
      - kind: integration
        ref: "src-tauri/src/supervisor.rs#tests::supervisor_profile_crud_validates_names_and_updates_active_profile"
        status: pass
      - kind: integration
        ref: "src-tauri/src/supervisor.rs#tests::supervisor_drop_stops_worker_and_releases_all_keys_cleanly"
        status: pass
    human_judgment: false
  - id: D3
    description: "All 8 #[tauri::command] handlers matching src/lib/ipc.ts 1:1 with Result<T, IpcError>, zero host filesystem path leakage, TauriTelemetrySink broadcasting solely via app.emit, and full workspace + frontend regression verification"
    requirement: FOUND-04
    verification:
      - kind: integration
        ref: "src-tauri/src/commands.rs#tests::commands_delegate_all_8_handlers_and_return_ipc_error"
        status: pass
      - kind: unit
        ref: "src-tauri/src/commands.rs#tests::dry_run_flag_controls_run_mode_and_single_instance_guard"
        status: pass
      - kind: integration
        ref: "pnpm.cmd test --run && pnpm.cmd build && cargo test --workspace"
        status: pass
    human_judgment: false
  - id: D4
    description: "Visual layout and live dry-run spot-check in pnpm tauri dev -- --dry-run (Windows WebView2) confirming 1024x680 (min 800x560) window geometry, zero clipping, stable tabular-nums width during <= 10 Hz prism://snapshot updates, working Start/Pause/Resume/Stop controls, and dark-mode contrast/scrollbars"
    requirement: FOUND-04
    verification: []
    human_judgment: true
    rationale: "Headless cargo test and Vitest mockIPC verify the full Rust/TypeScript wire contract, throttling, and DOM structure offline, while physical Windows WebView2 window rendering, scrollbar styling, and live 10 Hz tabular-nums visual stability require interactive human visual spot-check under pnpm tauri dev -- --dry-run."

# Metrics
duration: 16min
completed: 2026-12-31
status: complete
---

# Phase 01 Plan 09: Tauri v2 Desktop Composition Root (`src-tauri`), `MacroSupervisor`, and 1:1 IPC Commands Summary

**Wired the Tauri v2 desktop composition root (`src-tauri/`, `com.prismmacro.app`) to the React 19 `dist/` bundle, streaming zero-retention `prism-sim-harness` (`--dry-run`), safe offline `Win32AdapterStub` (default live stub), `<= 10 Hz` `SnapshotThrottle`, atomic TOML `ConfigStore`, and all 8 `Result<T, IpcError>` IPC commands matching `src/lib/ipc.ts` 1:1, passing all 80 workspace Rust tests, 29 Vitest frontend tests, and strict workspace Clippy checks with zero warnings.**

## Performance

- **Duration:** 16 min
- **Started:** 2026-12-31T00:19:50Z
- **Completed:** 2026-12-31T00:35:30Z
- **Tasks:** 3
- **Files modified:** 14 (11 created, 3 modified)

## TDD Execution Audit (Tracer + RED -> GREEN)

- **Task 1 Tracer (`3f73a19`):** Added `"src-tauri"` to root `Cargo.toml`, created `src-tauri/Cargo.toml` pinning audited official Tauri v2 crates (`tauri 2.13.1`, `tauri-build 2.8.1`, `tauri-plugin-single-instance 2.5.5`, `tauri-plugin-log 2.10.2`), `src-tauri/build.rs`, `src-tauri/tauri.conf.json` (`com.prismmacro.app`, `Prism Macro`, `1024×680` / min `800×560`, strict self-only CSP), least-privilege `src-tauri/capabilities/default.json`, valid binary dark/honey-amber placeholder icons (`32x32.png`, `128x128.png`, `icon.ico`), `src-tauri/src/main.rs`, and the compiling tracer `src-tauri/src/lib.rs`. Verified `tauri-config-and-icons-verified`, `pnpm.cmd build`, and `cargo test -p prism-app --lib` (2/2 passed).
- **Task 2 RED (`50d1eda`):** Authored compiling `src-tauri/src/supervisor.rs` skeleton exporting `DRY_RUN_TICK_PACE_MS`, `TelemetrySink`, `SnapshotThrottle`, and `MacroSupervisor` plus all 5 headless TDD tests using `RecordingTelemetrySink` (Condvar-synchronized, zero `std::thread::sleep`) and isolated `TempDir` `ConfigStore` fixtures. Verified `cargo test -p prism-app supervisor::tests` compiled cleanly and failed intentionally on all 5 assertions (`0 passed; 5 failed`, exit code `101`); captured evidence in gitignored `.gsd/tdd-evidence/01-09/task2-red.log`.
- **Task 2 GREEN (`80d0f26`):** Implemented `SnapshotThrottle`, `SupervisorEngine` (`DryRun` streaming `build_dry_run_runner_with_retention(config, false)` and `Live` `Win32AdapterStub`), `Condvar`-paced background worker loop, race-safe atomic `is_running` `pause_macro`, immediate emergency `stop_macro`, `ConfigStore` profile CRUD discarding `PathBuf`, and RAII `Drop` cleanup. Verified 5/5 tests passed in `0.12s`.
- **Task 3 RED (`28496f9`):** Created `src-tauri/src/commands.rs` with compiling stubs for all 8 `#[tauri::command]` handlers and delegate helpers (`handle_get_snapshot`..`handle_save_profile`) plus 3 contract/parity tests (8-command delegation + path-leak guard, static parity against `src/lib/ipc.ts` + `capabilities/default.json` + `tauri.conf.json` + zero-`emit_to` check, and `--dry-run` single-instance guard). Verified `cargo test -p prism-app commands::tests` compiled cleanly and failed intentionally on the 2 unimplemented contract tests (`1 passed; 2 failed`, exit code `101`); captured evidence in gitignored `.gsd/tdd-evidence/01-09/task3-red.log`.
- **Task 3 GREEN (`305192c`):** Wired all 8 `#[tauri::command]` handlers in `src-tauri/src/commands.rs`, finalized `src-tauri/src/lib.rs` with `TauriTelemetrySink` (`app.emit` ONLY), `ConfigStore::from_environment(None)`, `MacroSupervisor` managed state, startup mode log event, and `tauri::generate_handler![...]`. Resolved 2 test-only `clippy::field_reassign_with_default` lints, formatted via `cargo fmt`, audited production code (`SOURCE_AUDIT_CLEAN`), and verified full `pnpm.cmd test --run` (29/29), `pnpm.cmd build`, `cargo fmt --check`, `cargo test --workspace` (80/80), and `cargo clippy --workspace --all-targets -- -D warnings` (0 warnings).

## Exported `prism-app` (`prism_app_lib`) Surface

- **Constants:** `supervisor::DRY_RUN_TICK_PACE_MS` (`100`)
- **Types & Traits:** `LaunchOptions`, `TauriTelemetrySink`, `supervisor::TelemetrySink`, `supervisor::SnapshotThrottle`, `supervisor::MacroSupervisor`
- **Functions:** `run`, `parse_launch_options`, `should_enable_single_instance`
- **Tauri IPC Commands (`Result<T, IpcError>`):** `commands::get_snapshot`, `commands::start_macro`, `commands::pause_macro`, `commands::resume_macro`, `commands::stop_macro`, `commands::list_profiles`, `commands::load_profile`, `commands::save_profile`

## Task Commits

Each task/TDD phase was committed atomically:

1. **Task 1 (Tracer): Tauri v2 workspace member, CSP, capabilities, icons, and host tracer** - `3f73a19` (`feat(01-09): wire Tauri v2 workspace member, strict CSP, capabilities, icons, and host tracer`)
2. **Task 2 (RED): Failing `MacroSupervisor` throttle, dry-run, and `ConfigStore` tests** - `50d1eda` (`test(01-09): add failing MacroSupervisor throttle, dry-run, and ConfigStore tests`)
3. **Task 2 (GREEN): `MacroSupervisor` with `<= 10 Hz` throttle, dry-run wiring, and `ConfigStore`** - `80d0f26` (`feat(01-09): implement MacroSupervisor with <=10Hz throttle, dry-run wiring, and ConfigStore`)
4. **Task 3 (RED): Failing Tauri IPC command and frontend contract parity tests** - `28496f9` (`test(01-09): add failing Tauri IPC command and frontend contract parity tests`)
5. **Task 3 (GREEN): Wire all 8 Tauri IPC commands, `TauriTelemetrySink`, and `--dry-run` host** - `305192c` (`feat(01-09): wire all 8 Tauri IPC commands, TauriTelemetrySink, and --dry-run host`)

## Files Created/Modified

- `Cargo.toml` — Added `"src-tauri"` to `[workspace] members`.
- `Cargo.lock` — Resolved audited Tauri v2 dependency graph (`tauri 2.13.1`, `tauri-build 2.8.1`, `tauri-plugin-single-instance 2.5.5`, `tauri-plugin-log 2.10.2`).
- `.gitignore` — Added `src-tauri/gen/schemas/` to ignore build-time generated Tauri ACL schemas.
- `src-tauri/Cargo.toml` — `prism-app` (`prism_app_lib`) manifest inheriting `[lints] workspace = true` and internal workspace crates with zero direct Win32 or banned crates.
- `src-tauri/build.rs` — Standard `tauri_build::build()` build script.
- `src-tauri/tauri.conf.json` — Locked `com.prismmacro.app`, `Prism Macro`, `1024×680` (`min 800×560`), `pnpm dev`/`pnpm build`, `http://localhost:1420`, `../dist`, strict self-only CSP, and icon list.
- `src-tauri/capabilities/default.json` — Least-privilege `["core:default", "log:default"]` scoped solely to `["main"]`.
- `src-tauri/icons/{32x32.png, 128x128.png, icon.ico}` — Valid minimal dark `#111318` / honey-amber `#E5A93B` placeholder RGBA PNG and Windows ICO icons.
- `src-tauri/src/main.rs` — Windows GUI subsystem entry point calling `prism_app_lib::run()`.
- `src-tauri/src/lib.rs` — Composition root with `LaunchOptions`, conditional `tauri-plugin-single-instance`, `tauri-plugin-log`, `TauriTelemetrySink` (`app.emit` only), `MacroSupervisor` managed state, and 8-command `invoke_handler`.
- `src-tauri/src/supervisor.rs` — `MacroSupervisor`, `TelemetrySink`, `SnapshotThrottle`, `DRY_RUN_TICK_PACE_MS`, streaming `DryRunBundle` & `Win32AdapterStub` engines, `Condvar` pacing, `ConfigStore` CRUD, and RAII `Drop` cleanup.
- `src-tauri/src/commands.rs` — All 8 `#[tauri::command]` handlers, testable `handle_*` delegates, and frontend/backend parity tests.

## Decisions Made

- Ignored `src-tauri/gen/schemas/` in `.gitignore` so `tauri_build::build()`'s auto-generated ACL schema manifests never dirty the git working tree across builds.
- Boxed both `SupervisorEngine` variants (`DryRun(Box<DryRunBundle>)` and `Live(Box<LiveStubEngine>)`) and wrapped `Win32AdapterStub::new()` in `Arc` for `SafeInputController::new` to match `prism-core`'s exact constructor signature cleanly.
- Verified `active_strategy_id` against `StubGatherStrategy::new().id()` (`"stub.gather.v1"`) rather than `prism_protocol::DEFAULT_GATHER_STRATEGY_ID`, preserving the locked `prism-plugins-api` identifier from Plan `01-03`.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 2 - Missing Critical] Added `src-tauri/gen/schemas/` to `.gitignore`**
- **Found during:** Task 1 (`cargo test -p prism-app --lib`)
- **Issue:** `tauri_build::build()` generates `src-tauri/gen/schemas/{acl-manifests,capabilities,desktop-schema,windows-schema}.json` during compilation, leaving untracked generated files in `git status`.
- **Fix:** Added `src-tauri/gen/schemas/` under `# Tauri` in `.gitignore`.
- **Files modified:** `.gitignore`
- **Verification:** `git status --short` stays clean after repeated `cargo test` and `cargo clippy` builds.
- **Committed in:** `3f73a19`

**2. [Rule 2 - Missing Critical] Staged updated `Cargo.lock` alongside `Cargo.toml` and `src-tauri/Cargo.toml`**
- **Found during:** Task 1 (`cargo test -p prism-app --lib`)
- **Issue:** Adding `src-tauri` to workspace members resolved Tauri v2 dependencies in tracked `Cargo.lock`.
- **Fix:** Committed `Cargo.lock` atomically in Task 1 (`3f73a19`).
- **Files modified:** `Cargo.lock`
- **Verification:** Deterministic lockfile tracked cleanly in git.
- **Committed in:** `3f73a19`

**3. [Rule 1 - Bug] Removed temporary Task 1 tracer `#[tauri::command] fn get_snapshot` from `src-tauri/src/lib.rs` prior to Task 3 RED**
- **Found during:** Task 3 RED (`cargo test -p prism-app commands::tests`)
- **Issue:** Tauri v2's `#[tauri::command]` exports a crate-root macro (`__cmd__get_snapshot`), causing E0255 collision when both the Task 1 tracer in `lib.rs` and `commands::get_snapshot` existed simultaneously.
- **Fix:** Removed the temporary tracer function from `lib.rs` in Task 3 RED (`28496f9`), allowing the RED test suite to compile cleanly and fail strictly on planned contract assertions.
- **Files modified:** `src-tauri/src/lib.rs`
- **Verification:** Task 3 RED compiled with 0 errors and failed on assertions (`1 passed; 2 failed`); Task 3 GREEN passed 10/10 tests.
- **Committed in:** `28496f9`

---

**Total deviations:** 3 auto-fixed (`.gitignore` for build-time Tauri schemas, `Cargo.lock` tracking, tracer command deduplication)
**Impact on plan:** Zero scope creep; all locked decisions (`D-01`, `D-02`, `D-03`, `D-06`, `D-08`, `D-09`, `D-13`, `D-14`, `D-15`) and exact audited Tauri v2 crate versions (`2.13.1` / `2.8.1` / `2.5.5` / `2.10.2`) preserved verbatim.

## Visual Backstop Status (`verification: backstop`)

- **Interactive Windows WebView2 check (`D4`):** Pending human visual spot-check via `pnpm tauri dev -- --dry-run` (verifying `1024×680` / min `800×560` native window layout, zero clipping, live Start/Pause/Resume/Stop controls, stable `tabular-nums` width at `<= 10 Hz`, and dark-mode contrast/scrollbars). All automated Rust (`80/80`) and Vitest `mockIPC` (`29/29`) checks passed headlessly.

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

- **Wave 7 Plan `01-10` (3-Layer External Safety Boundary & Dual-OS CI):** Full workspace including `src-tauri/` compiles and passes all 80 tests and strict Clippy lints (`unwrap_used = deny`, `disallowed_methods = deny`) with zero direct Win32/banned dependencies in `src-tauri/Cargo.toml` and `SOURCE_AUDIT_CLEAN` production Rust files, ready for Layer 1 `safety_boundaries.rs`, `deny.toml` (`cargo-deny`), and `.github/workflows/ci.yml`.

## Self-Check: PASSED

- Verified all 11 created files (`src-tauri/Cargo.toml`, `src-tauri/build.rs`, `src-tauri/tauri.conf.json`, `src-tauri/capabilities/default.json`, `src-tauri/icons/{32x32.png, 128x128.png, icon.ico}`, `src-tauri/src/{main.rs, lib.rs, supervisor.rs, commands.rs}`) and 3 modified files (`Cargo.toml`, `Cargo.lock`, `.gitignore`) exist on disk.
- Verified all 5 atomic commits (`3f73a19`, `50d1eda`, `80d0f26`, `28496f9`, `305192c`) exist on branch `gsd/phase-01-workspace-foundation-external-safety-boundary-offline-test-h`, with every `feat(01-09):` TDD implementation commit descending from a `test(01-09):` RED commit.
- Verified Node config/icon check (`tauri-config-and-icons-verified`), static source audit (`SOURCE_AUDIT_CLEAN`), `cargo fmt --check`, `pnpm.cmd test --run` (`29/29` passed), `pnpm.cmd build`, `cargo test --workspace` (`80/80` passed across all 8 workspace crates including `10/10` in `prism-app`), and `cargo clippy --workspace --all-targets -- -D warnings` (0 warnings) all exited 0.

---
*Phase: 01-workspace-foundation-external-safety-boundary-offline-test-h*
*Completed: 2026-12-31*
