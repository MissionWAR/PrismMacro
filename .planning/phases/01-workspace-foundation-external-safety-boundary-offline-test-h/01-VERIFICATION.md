---
phase: 01-workspace-foundation-external-safety-boundary-offline-test-h
verified: 2026-12-31T00:54:00Z
status: human_needed
score: 13/14 must-haves verified
covered_files:
  - .cargo/config.toml
  - .gitattributes
  - .github/workflows/ci.yml
  - .gitignore
  - .planning/phases/01-workspace-foundation-external-safety-boundary-offline-test-h/01-01-PLAN.md
  - .planning/phases/01-workspace-foundation-external-safety-boundary-offline-test-h/01-01-SUMMARY.md
  - .planning/phases/01-workspace-foundation-external-safety-boundary-offline-test-h/01-02-PLAN.md
  - .planning/phases/01-workspace-foundation-external-safety-boundary-offline-test-h/01-02-SUMMARY.md
  - .planning/phases/01-workspace-foundation-external-safety-boundary-offline-test-h/01-03-PLAN.md
  - .planning/phases/01-workspace-foundation-external-safety-boundary-offline-test-h/01-03-SUMMARY.md
  - .planning/phases/01-workspace-foundation-external-safety-boundary-offline-test-h/01-04-PLAN.md
  - .planning/phases/01-workspace-foundation-external-safety-boundary-offline-test-h/01-04-SUMMARY.md
  - .planning/phases/01-workspace-foundation-external-safety-boundary-offline-test-h/01-05-PLAN.md
  - .planning/phases/01-workspace-foundation-external-safety-boundary-offline-test-h/01-05-SUMMARY.md
  - .planning/phases/01-workspace-foundation-external-safety-boundary-offline-test-h/01-06-PLAN.md
  - .planning/phases/01-workspace-foundation-external-safety-boundary-offline-test-h/01-06-SUMMARY.md
  - .planning/phases/01-workspace-foundation-external-safety-boundary-offline-test-h/01-07-PLAN.md
  - .planning/phases/01-workspace-foundation-external-safety-boundary-offline-test-h/01-07-SUMMARY.md
  - .planning/phases/01-workspace-foundation-external-safety-boundary-offline-test-h/01-08-PLAN.md
  - .planning/phases/01-workspace-foundation-external-safety-boundary-offline-test-h/01-08-SUMMARY.md
  - .planning/phases/01-workspace-foundation-external-safety-boundary-offline-test-h/01-09-PLAN.md
  - .planning/phases/01-workspace-foundation-external-safety-boundary-offline-test-h/01-09-SUMMARY.md
  - .planning/phases/01-workspace-foundation-external-safety-boundary-offline-test-h/01-10-PLAN.md
  - .planning/phases/01-workspace-foundation-external-safety-boundary-offline-test-h/01-10-SUMMARY.md
  - Cargo.lock
  - Cargo.toml
  - clippy.toml
  - components.json
  - crates/prism-core/Cargo.toml
  - crates/prism-core/src/config.rs
  - crates/prism-core/src/engine.rs
  - crates/prism-core/src/input.rs
  - crates/prism-core/src/lib.rs
  - crates/prism-core/tests/config_store.rs
  - crates/prism-core/tests/engine_runner.rs
  - crates/prism-core/tests/safe_input.rs
  - crates/prism-platform-win32/Cargo.toml
  - crates/prism-platform-win32/src/lib.rs
  - crates/prism-plugins-api/Cargo.toml
  - crates/prism-plugins-api/src/lib.rs
  - crates/prism-ports/Cargo.toml
  - crates/prism-ports/src/lib.rs
  - crates/prism-protocol/Cargo.toml
  - crates/prism-protocol/src/lib.rs
  - crates/prism-protocol/tests/protocol_contract.rs
  - crates/prism-protocol/tests/ts_drift.rs
  - crates/prism-sim-harness/Cargo.toml
  - crates/prism-sim-harness/src/bin/prism_sim.rs
  - crates/prism-sim-harness/src/lib.rs
  - crates/prism-sim-harness/tests/safety_boundaries.rs
  - crates/prism-sim-harness/tests/snapshots/trace_snapshots__focus_loss.snap
  - crates/prism-sim-harness/tests/snapshots/trace_snapshots__mid_hold_stop.snap
  - crates/prism-sim-harness/tests/snapshots/trace_snapshots__pause_resume.snap
  - crates/prism-sim-harness/tests/snapshots/trace_snapshots__quick_gather.snap
  - crates/prism-sim-harness/tests/soak_12h.rs
  - crates/prism-sim-harness/tests/trace_snapshots.rs
  - crates/prism-vision/Cargo.toml
  - crates/prism-vision/src/lib.rs
  - data/.gitkeep
  - deny.toml
  - index.html
  - package.json
  - pnpm-lock.yaml
  - src-tauri/Cargo.toml
  - src-tauri/build.rs
  - src-tauri/capabilities/default.json
  - src-tauri/icons/128x128.png
  - src-tauri/icons/32x32.png
  - src-tauri/icons/icon.ico
  - src-tauri/src/commands.rs
  - src-tauri/src/lib.rs
  - src-tauri/src/main.rs
  - src-tauri/src/supervisor.rs
  - src-tauri/tauri.conf.json
  - src/App.tsx
  - src/components/ControlBar.tsx
  - src/components/DeferredSectionCard.tsx
  - src/components/IpcErrorAlert.tsx
  - src/components/LogStream.tsx
  - src/components/SidebarNav.tsx
  - src/components/StatusSummary.tsx
  - src/components/ui/alert.tsx
  - src/components/ui/badge.tsx
  - src/components/ui/button.tsx
  - src/components/ui/card.tsx
  - src/components/ui/empty.tsx
  - src/components/ui/scroll-area.tsx
  - src/components/ui/separator.tsx
  - src/index.css
  - src/lib/ipc.ts
  - src/lib/utils.ts
  - src/main.tsx
  - src/store/macroStore.ts
  - src/test/App.test.tsx
  - src/test/ipc.test.ts
  - src/test/setup.ts
  - src/test/smoke.test.tsx
  - src/types/generated/AppConfig.ts
  - src/types/generated/EngineSnapshot.ts
  - src/types/generated/GameplayPhase.ts
  - src/types/generated/IpcError.ts
  - src/types/generated/IpcErrorCode.ts
  - src/types/generated/LifecycleState.ts
  - src/types/generated/LogEvent.ts
  - src/types/generated/LogLevel.ts
  - src/types/generated/MacroCommand.ts
  - src/types/generated/RunMode.ts
  - tests/fixtures/.gitkeep
  - tsconfig.app.json
  - tsconfig.json
  - tsconfig.node.json
  - vite.config.ts
  - vitest.config.ts
covered_digest: "v5:sha256:509f5464caf5b30c3580e9c44302f5ed8e9b9fde9bca04dcdb4b3030827b932c"
behavior_unverified: 0
overrides_applied: 0
human_verification:
  - test: "Launch `pnpm tauri dev -- --dry-run` on Windows, resize the native Prism Macro WebView2 window between default `1024x680` and minimum `800x560`, click Start Macro / Pause Macro / Resume Macro / Stop Macro, and inspect all 7 sidebar sections (`Dashboard`, `Gather`, `Quests`, `Recovery`, `Calibration`, `Logs`, `Settings`)."
    expected: "Native dark-mode WebView2 window (`#111318` canvas, `#181B22` sidebar/cards, `#E5A93B` warm honey-amber primary CTA/active indicator, `#F05D5E` destructive Stop button) opens without single-instance collision, shows `Dry-Run` badge, updates `Engine Snapshot` (`Lifecycle`, `Phase`, `Virtual Time`, `Ticks`) at `<= 10 Hz` with stable `tabular-nums` alignment and zero horizontal clipping at `800x560`, streams formatted monospace events into `Live Log Stream` with dark scrollbars, transitions Start -> Pause -> Resume -> Stop cleanly, and displays deferred Phase 7 cards cleanly while keeping header transport controls live."
    why_human: "Declared `verification: backstop` truth in `01-UI-SPEC.md`, `01-07-PLAN.md`, `01-09-PLAN.md`, and `01-09-SUMMARY.md` (`D4`): headless Vitest `jsdom` and Rust `cargo test` verify DOM structure, ARIA roles, IPC parity, and `<= 10 Hz` throttling, but physical Windows WebView2 window geometry, `800x560` visual non-clipping, live `tabular-nums` pixel stability, and dark-mode contrast/scrollbars require direct human visual observation."
---

# Phase 01: Workspace Foundation, External Safety Boundary & Offline Test Harness Verification Report

**Phase Goal:** Establish a strictly isolated Hexagonal Cargo workspace and Tauri v2 desktop shell where external-only safety boundaries, zero-stuck-key input control, 12-hour virtual-clock dry-runs, and headless UI/IPC contracts verify completely offline without launching Roblox.
**Verified:** 2026-12-31T00:54:00Z
**Status:** human_needed
**Re-verification:** No — initial verification

> **Note on `ROADMAP.md` crate naming (`bss-*` → `prism-*`):** `ROADMAP.md` Success Criterion #1 uses the early `bss-core` / `bss-vision` working names, which were formally renamed to `prism-*` (`prism-core`, `prism-vision`, `prism-ports`, `prism-protocol`, `prism-plugins-api`, `prism-platform-win32`, `prism-sim-harness`, `prism-app`) by locked decision `D-01` in `01-CONTEXT.md`. All verification checks below evaluate the canonical `prism-*` workspace crates.

## Goal Achievement

### Observable Truths

| # | Truth | Status | Evidence |
| --- | --- | --- | --- |
| 1 | **[ROADMAP SC #1 / FOUND-01]** Automated workspace boundary checks verify pure crates (`prism-core`, `prism-vision`, `prism-ports`, `prism-protocol`, `prism-plugins-api`, `prism-sim-harness`) compile with zero Win32 or Tauri UI imports and block memory-reading, DLL-injection, global-hook, kernel-driver, and v1 ML/CV crates/APIs repository-wide across all 3 guardrail layers | ✓ VERIFIED | `cargo test -p prism-sim-harness --test safety_boundaries` passed 7/7 (4 negative synthetic-violation tests + 3 live 8-member workspace audits scanning `crates/` & `src-tauri/`); `cargo clippy --workspace --all-targets -- -D warnings` passed 0 warnings enforcing `unwrap_used = "deny"` and `clippy.toml` `std::thread::sleep` ban; `deny.toml` v2 isolates `windows`/`xcap`/`windows-capture` via `wrappers = ["prism-platform-win32"]` and bans prohibited crates; `.github/workflows/ci.yml` enforces all 3 layers on dual `ubuntu-latest` + `windows-latest` runners. |
| 2 | **[ROADMAP SC #2 / FOUND-02]** Running `cargo test` executes offline unit tests, state-machine transitions, and a 12-hour `VirtualClock` dry-run soak test through `SafeInputController` with zero stuck keys across normal stops, pauses, focus loss, and simulated panics without launching Roblox | ✓ VERIFIED | `cargo test --workspace` passed 87/87 across all 8 workspace crates offline: `safe_input` (7/7), `engine_runner` (10/10), `config_store` (15/15), `trace_snapshots` (4/4), `soak_12h` (3/3 executing `43_200_000 ms` with `>= 10` each of mid-hold `Stop`, `Pause`, `FocusLost`, and caught `SimulatedPanic` unwinds, 0 stuck keys, and deterministic SHA-256 verification). |
| 3 | **[ROADMAP SC #3 / FOUND-04]** Running the frontend test suite renders desktop shell views and verifies typed IPC commands and event streams headlessly via `mockIPC` without launching the native backend or Roblox | ✓ VERIFIED | `pnpm.cmd typecheck` exited 0; `pnpm.cmd test --run` passed 29/29 across `src/test/smoke.test.tsx` (6), `src/test/ipc.test.ts` (13), and `src/test/App.test.tsx` (10) using Vitest `jsdom`, `randomFillSync` WebCrypto shim, and `mockIPC(..., { shouldMockEvents: true })`; `pnpm.cmd build` emitted `dist/index.html` cleanly. |
| 4 | **[ROADMAP SC #4 / D-12]** The `GatherStrategy` (and `VisionExtension`) plugin trait boundary compiles cleanly with zero ML/AI runtime allocations or binaries in v1 lightweight mode and never exposes `InputDriver` directly | ✓ VERIFIED | `crates/prism-plugins-api/src/lib.rs` defines `PLUGIN_API_VERSION = 1`, `MAX_STRATEGY_STEP_MS = 500`, `GatherStrategy`, `VisionExtension`, `StrategyAction`, and zero-allocation `StubGatherStrategy` with zero `InputDriver` references; wired through `prism-core::EngineRunner`, `prism-sim-harness` 12-hour soak, and `src-tauri::MacroSupervisor`; `ort`/`opencv`/`candle-core`/`tch` banned in `safety_boundaries.rs` and `deny.toml`. |
| 5 | **[Plan 01-01]** Hexagonal workspace spine (`Cargo.toml`, `prism-ports`, `prism-vision`, `prism-plugins-api`, `prism-platform-win32`), `.cargo/config.toml`, `clippy.toml`, `deny.toml`, `.gitattributes`, `data/`, and `tests/fixtures/` implement `D-01`/`D-02`/`D-06`/`D-08` cleanly offline | ✓ VERIFIED | All 9 artifacts exist and pass `verify.artifacts` (9/9) and `verify.key-links` (4/4); `prism-platform-win32::Win32AdapterStub` implements all 6 `prism-ports` traits safely offline (`win32_stub_implements_all_six_ports_safely_offline` + `win32_foundation_bindings_link_on_windows` passed). |
| 6 | **[Plan 01-02]** `pnpm` toolchain (`pnpm-lock.yaml`, `packageManager`), Vite 8, React 19, Tailwind v4 dark OKLCH theme (`index.html`, `src/index.css`), `shadcn/ui` Base UI (`base-nova`) 7 primitives, and Vitest `jsdom`/`mockIPC` harness pass offline with zero external CDN URLs | ✓ VERIFIED | All 20 artifacts pass `verify.artifacts` (20/20) and `verify.key-links` (4/4); `smoke.test.tsx` (6/6) verifies `cn()`, all 7 Base UI primitives (zero `@radix-ui/*`), WebCrypto shim, `mockIPC`, `clearMocks()`, and zero `http://`/`https://` URLs in `index.html` / `src/index.css`. |
| 7 | **[Plan 01-03]** `prism-protocol` exports all 10 shared IPC DTOs (`EngineSnapshot`, `IpcError`, `IpcErrorCode`, `LogEvent`, `LogLevel`, `AppConfig`, `MacroCommand`, `LifecycleState`, `GameplayPhase`, `RunMode`) into `src/types/generated/` with `TS_RS_LARGE_INT = "number"` and CRLF-normalized `ts_bindings_are_up_to_date` drift enforcement | ✓ VERIFIED | `protocol_contract` (7/7) and `ts_drift` (6/6 including `ts_bindings_are_up_to_date` 1/1 and 5 negative comparator tests) pass without mutating tracked files; all 10 `src/types/generated/*.ts` files exist with LF endings and zero `bigint` occurrences. |
| 8 | **[Plan 01-04]** `prism-core` `SafeInputController` (sole private `InputDriver` owner, LIFO ledgers, `Clock::sleep_interruptible`, `MAX_STRATEGY_STEP_MS` clamping, `Drop` cleanup) and hierarchical `EngineRunner` FSM pass all interruption, focus-loss, ABI-version, and panic-unwind invariants | ✓ VERIFIED | Direct code inspection of `crates/prism-core/src/{input.rs,engine.rs}` confirms private `driver`, LIFO `release_all_held()` in `impl Drop`, duration clamping, fail-closed `WindowManager` guard, and sanitized `EngineError -> IpcError`; `safe_input` (7/7) and `engine_runner` (10/10) pass. |
| 9 | **[Plan 01-05]** `src/lib/ipc.ts` is the sole frontend `@tauri-apps/api/*` wrapper returning discriminated `IpcResult<T>`, and `src/store/macroStore.ts` enforces 500-entry FIFO log eviction, StrictMode teardown, emergency-unblocked `stop()`, and atomic selector re-render isolation | ✓ VERIFIED | Direct inspection of `src/lib/ipc.ts` and `src/store/macroStore.ts` confirms strict `@/types/generated/*` imports, closed 8-code `IPC_ERROR_CODES` sanitization, client-side `PROFILE_NAME_REGEX` guard, `allowConcurrent: true` on `stop()`, `disposed` StrictMode guard, and 500-entry FIFO cap; `src/test/ipc.test.ts` passes 13/13. |
| 10 | **[Plan 01-06]** `prism-core::ConfigStore` enforces 3-tier `Override` > `portable.flag` `./portable/profiles/` > `%APPDATA%/PrismMacro/profiles/` precedence, strict profile-name & Windows DOS reserved-name rejection, symlink/1 MiB guards, atomic `NamedTempFile::new_in` + `sync_all` + `persist`, and path-free `IpcError` conversion | ✓ VERIFIED | Direct inspection of `crates/prism-core/src/config.rs` and `cargo test -p prism-core config_store` (15/15 passed) verify all precedence, validation, atomic overwrite, symlink, size, schema, and path-sanitization invariants without touching `%APPDATA%`. |
| 11 | **[Plan 01-07]** Dark-mode 7-section desktop shell (`main.tsx`, `App.tsx`, `SidebarNav`, `ControlBar`, `StatusSummary`, `LogStream`, `IpcErrorAlert`, `DeferredSectionCard`) covers all 8 explicit `01-UI-SPEC.md` UI Considerations states (`empty`, `loading`, `error`, `populated`, `partial`, `overflow`, `zero-one-many`, `long-text`), XSS-safe text rendering, and 10 Hz `SidebarNav`/`ControlBar` re-render isolation | ✓ VERIFIED | Direct inspection of `src/App.tsx` and all 6 components confirms atomic selectors, zero direct `@tauri-apps/api` imports, zero Radix `asChild`, zero raw palette classes, zero `dangerouslySetInnerHTML`, and immediate `Stop Macro` dispatch; `src/test/App.test.tsx` passes 10/10. |
| 12 | **[Plan 01-08]** `prism-sim-harness` delivers fault-injecting `VirtualClock`, shared-handle `RecordingInputDriver` (streaming + retained SHA-256 parity), `DryRunBundle`, 4 committed `insta` golden snapshots (`quick-gather`, `pause-resume`, `focus-loss`, `mid-hold-stop`), hardened `prism-sim` CLI, and seeded 12-hour `ChaCha8Rng` chaos soak | ✓ VERIFIED | `prism-sim-harness` lib (5/5), `prism-sim` CLI unit tests (3/3), `trace_snapshots` (4/4 with 4 committed `.snap` files and 0 `.snap.new`), `soak_12h` (3/3), and live CLI smoke `cargo run -p prism-sim-harness --bin prism-sim -- --scenario quick-gather` (`finalHeldKeys: 0`, `finalVirtualMs: 1800`, 16 events) all pass. |
| 13 | **[Plan 01-09 & 01-10]** Tauri v2 host (`src-tauri/`, `com.prismmacro.app`, strict CSP, least-privilege `capabilities/default.json`, valid PNG/ICO icons, `--dry-run` single-instance bypass, `<= 10 Hz` `MacroSupervisor` + `Win32AdapterStub`, 8 `Result<T, IpcError>` commands matching `src/lib/ipc.ts` 1:1) and dual-OS `.github/workflows/ci.yml` compile and pass all offline contract tests | ✓ VERIFIED | `prism-app` passes 10/10 tests (`commands::tests::ipc_contract_parity_with_frontend_src_lib_ipc_ts`, `commands_delegate_all_8_handlers_and_return_ipc_error`, `supervisor::tests` 5/5, launch flag tests 3/3); direct inspection of `.github/workflows/ci.yml` confirms `contents: read`, pinned official actions, `ubuntu-latest` 6-crate pure isolation + `cargo-deny-action@v2`, and `windows-latest` `pnpm build` before `cargo test --workspace`. |
| 14 | **[Plans 01-07 & 01-09 `verification: backstop`]** Visual layout and interactive live dry-run spot-check in `pnpm tauri dev -- --dry-run` (Windows WebView2) confirms `1024×680` (min `800×560`) window geometry, zero clipping across `E1`–`E6`, stable `tabular-nums` width during `<= 10 Hz` `prism://snapshot` updates, working transport controls, and dark-mode contrast/scrollbars | ⚠️ INSUFFICIENT_SPEC (backstop) | Declared `verification: backstop` truth (`01-UI-SPEC.md`, `01-07-PLAN.md`, `01-09-PLAN.md`, `01-09-SUMMARY.md` `D4`). Headless Vitest `jsdom` and Rust `cargo test` cannot observe physical Windows WebView2 rendering; abstained per `gsd-verifier` Step 3 (5b) and routed to Human Verification below. |

**Score:** 13/14 truths verified (0 present, behavior-unverified; 1 `verification: backstop` visual check routed to human verification)

### Required Artifacts

All 88 plan-declared `must_haves.artifacts` across Plans `01-01` through `01-10` passed `gsd-tools query verify.artifacts` (`all_passed: true`, exit 0 on all 10 plans) and were verified at Level 1 (exists), Level 2 (substantive), Level 3 (wired), and Level 4 (data flowing for UI components):

| Artifact Group | Expected | Status | Details |
| --- | --- | --- | --- |
| Root workspace & safety guardrails (`Cargo.toml`, `.cargo/config.toml`, `clippy.toml`, `deny.toml`, `.gitattributes`, `data/.gitkeep`, `tests/fixtures/.gitkeep`) | Edition 2024 8-member workspace, `unwrap_used = "deny"`, `std::thread::sleep` ban, `deny.toml` v2 wrappers/bans, `TS_RS_LARGE_INT = "number"`, LF normalization | ✓ VERIFIED | 9/9 artifacts passed `verify.artifacts` (`01-01-PLAN.md`), verified by `safety_boundaries::workspace_guardrail_configs_align_with_layer_1` and `cargo clippy --workspace --all-targets -- -D warnings`. |
| Pure Hexagonal crates (`crates/prism-ports`, `prism-vision`, `prism-plugins-api`, `prism-protocol`, `prism-core`) | 6 pure OS port traits, `GameFacts`/`StubVisionPipeline`, v1 `GatherStrategy`/`VisionExtension`/`StubGatherStrategy`, 10 IPC DTOs + drift guard, RAII `SafeInputController`, `EngineRunner`, atomic `ConfigStore` | ✓ VERIFIED | All artifacts exist, are substantive (zero stubs/TODOs), wired end-to-end across workspace crates, and verified by 57 Rust unit/integration tests + `safety_boundaries`. |
| Isolated Win32 stub (`crates/prism-platform-win32`) | Implements all 6 `prism-ports` traits safely offline; isolates `windows` under `cfg(windows)` | ✓ VERIFIED | Direct inspection of `crates/prism-platform-win32/src/lib.rs` confirms all 6 traits return `Unsupported`/`Ok(None)`/`Ok(false)` safely offline; 2/2 tests pass on Windows. |
| Offline simulator & CLI (`crates/prism-sim-harness`, `tests/snapshots/*.snap`, `tests/safety_boundaries.rs`, `tests/soak_12h.rs`, `tests/trace_snapshots.rs`) | Fault-injecting `VirtualClock`, `RecordingInputDriver`/`RecorderHandle`, `DryRunBundle`, `prism-sim` CLI, 4 golden `.snap` files, 12-hour soak, Layer 1 safety boundaries | ✓ VERIFIED | 9/9 (`01-08`) + 1 (`01-10`) artifacts passed `verify.artifacts`; 4 `.snap` files committed with zero `.snap.new`; 22/22 tests pass + CLI smoke exits 0. |
| Tauri v2 host (`src-tauri/{Cargo.toml,build.rs,tauri.conf.json,capabilities/default.json,icons/*,src/{main,lib,supervisor,commands}.rs}`) | `com.prismmacro.app`, strict CSP, least-privilege capabilities, valid PNG/ICO icons, `--dry-run`, `MacroSupervisor`, 8 `Result<T, IpcError>` commands | ✓ VERIFIED | 12/12 (`01-09`) artifacts passed `verify.artifacts`; `tauri::generate_context!()` compiles cleanly after `pnpm build`; 10/10 tests pass. |
| Frontend toolchain, generated TS DTOs, IPC/store, & 7-section dark shell (`package.json`, `pnpm-lock.yaml`, `vite/vitest/tsconfig*`, `components.json`, `index.html`, `src/index.css`, `src/types/generated/*.ts`, `src/lib/ipc.ts`, `src/store/macroStore.ts`, `src/App.tsx`, `src/components/*.tsx`, `src/components/ui/*.tsx`, `src/test/*`) | `pnpm` + React 19 + Tailwind v4 dark OKLCH + 7 Base UI primitives + 10 generated DTOs + sole IPC boundary + 500-entry FIFO Zustand store + 7-section shell + 3 Vitest suites | ✓ VERIFIED | 20/20 (`01-02`) + 10/10 (`01-03` generated `.ts`) + 3/3 (`01-05`) + 9/9 (`01-07`) artifacts passed `verify.artifacts`; 29/29 Vitest tests pass; `pnpm build` emits `dist/`. |
| Dual-OS GitHub Actions CI (`.github/workflows/ci.yml`) | Hardened `contents: read` dual `ubuntu-latest` + `windows-latest` CI enforcing 3-layer safety, pure crates, `ts-rs` drift, soak, CLI smoke, `cargo-deny`, and Vitest | ✓ VERIFIED | Direct inspection of `.github/workflows/ci.yml` confirms all security, runner-matrix, ordering, and pinned-action invariants. |

### Key Link Verification

46 of 47 `must_haves.key_links` passed automated `gsd-tools query verify.key-links` directly (`EXIT:0`), and the 1 regex-formatted key link in `01-03-PLAN.md` (`crates/prism-protocol/tests/ts_drift.rs` → `src/types/generated/EngineSnapshot.ts`) was verified **WIRED** by direct source inspection and live test execution (`ts_drift.rs:7-13` chains `.join("../..").join("src").join("types").join("generated")` instead of a single literal `"src/types/generated"`, and `ts_bindings_are_up_to_date` live-compares all 10 files against `src/types/generated/`):

| From | To | Via | Status | Details |
| --- | --- | --- | --- | --- |
| `crates/prism-vision/src/lib.rs` | `crates/prism-ports/src/lib.rs` | `VisionPipeline::analyze(&FrameBuffer)` | ✓ WIRED | Confirmed in source & `prism-vision` tests (2/2). |
| `crates/prism-plugins-api/src/lib.rs` | `crates/prism-vision/src/lib.rs` | `GatherStrategy::next_step(Option<&FrameBuffer>, &GameFacts) -> StrategyAction` | ✓ WIRED | Confirmed in source & `prism-plugins-api` tests (3/3). |
| `crates/prism-platform-win32/src/lib.rs` | `crates/prism-ports/src/lib.rs` | `Win32AdapterStub` implements all 6 port traits | ✓ WIRED | Confirmed in source & `prism-platform-win32` tests (2/2). |
| `crates/prism-protocol/tests/ts_drift.rs` | `src/types/generated/*.ts` | `committed_bindings_dir()` + `compare_binding_dirs()` | ✓ WIRED | Direct inspection (`ts_drift.rs:7-13, 150-171`) & `ts_bindings_are_up_to_date` (1/1 passed). |
| `crates/prism-core/src/{input,engine,config}.rs` | `crates/prism-{ports,plugins-api,vision,protocol}` | `SafeInputController`, `EngineRunner`, `ConfigStore` | ✓ WIRED | Confirmed in source & `prism-core` tests (32/32 passed). |
| `crates/prism-sim-harness/src/{lib.rs,bin/prism_sim.rs}` | `crates/prism-core/src/{engine,config}.rs` | `build_dry_run_runner_with_retention`, `run_chaos_soak`, `ConfigStore` | ✓ WIRED | Confirmed in source & `prism-sim-harness` tests (15/15) + CLI smoke. |
| `src-tauri/src/{lib,supervisor,commands}.rs` | `prism-sim-harness`, `prism-core`, `prism-platform-win32`, `src/lib/ipc.ts` | `MacroSupervisor`, `TauriTelemetrySink` (`app.emit`), 8 `#[tauri::command]` handlers | ✓ WIRED | Confirmed in source & `prism-app` tests (10/10 including static parity test against `src/lib/ipc.ts`). |
| `src/App.tsx` & `src/components/*.tsx` | `src/store/macroStore.ts` → `src/lib/ipc.ts` → `src/types/generated/*.ts` | `connectBackend()`, atomic selectors, `invokeSafe`, `listen(EVENT_SNAPSHOT/EVENT_LOG)` | ✓ WIRED | Confirmed in source & Vitest suites (`ipc.test.ts` 13/13, `App.test.tsx` 10/10). |
| `.github/workflows/ci.yml` | `safety_boundaries.rs`, `ts_drift.rs`, `deny.toml` | Dual-OS CI steps & `EmbarkStudios/cargo-deny-action@v2` | ✓ WIRED | Confirmed in `.github/workflows/ci.yml` lines 57-131. |

### Data-Flow Trace (Level 4)

| Artifact | Data Variable | Source | Produces Real Data | Status |
| --- | --- | --- | --- | --- |
| `src/App.tsx` | `activeSection`, `hasError`, `connectBackend()` | `useMacroStore` (`src/store/macroStore.ts`) → `src/lib/ipc.ts` (`getSnapshot`, `onSnapshot`, `onLog`) | Yes — live Tauri IPC (`get_snapshot`, `prism://snapshot`, `prism://log`) backed by `MacroSupervisor` (and mocked via `mockIPC` in Vitest) | ✓ FLOWING |
| `src/components/ControlBar.tsx` | `lifecycle`, `hydrated`, `pendingCommand`, `dryRun` | Atomic `useMacroStore` selectors; dispatches `start`/`pause`/`resume`/`stop` → `src/lib/ipc.ts` → `src-tauri/src/commands.rs` | Yes — returns real updated `EngineSnapshot` from `MacroSupervisor` / `EngineRunner` | ✓ FLOWING |
| `src/components/StatusSummary.tsx` | `snapshot`, `hydrated` (`lifecycle`, `phase`, `virtualMs`, `tickCount`) | `useMacroStore(selectSnapshot)` updated by `getSnapshot()` + `prism://snapshot` events | Yes — live telemetry formatted via `formatVirtualMs` with `tabular-nums` | ✓ FLOWING |
| `src/components/LogStream.tsx` | `logs` (`0..500` FIFO ring buffer) | `useMacroStore(selectLogs)` updated by `prism://log` events capped at `MAX_LOG_ENTRIES = 500` | Yes — live structured `LogEvent` rows with severity badges and escaped text rendering | ✓ FLOWING |
| `src/components/IpcErrorAlert.tsx` | `error` (`code`, `message`, `details`) | `useMacroStore(selectLastError)` populated by normalized `IpcError` from failed `src/lib/ipc.ts` calls | Yes — structured sanitized backend/IPC errors with accessible dismiss action | ✓ FLOWING |
| `src/components/SidebarNav.tsx` | `activeSection`, `activeProfile` | `useMacroStore(selectActiveSection)` & `state.snapshot?.activeProfile ?? "default"` | Yes — updates dynamically on `load_profile` / snapshot updates without re-rendering on numeric ticks | ✓ FLOWING |

### Behavioral Spot-Checks

| Behavior | Command | Result | Status |
| --- | --- | --- | --- |
| Strict TypeScript typecheck | `pnpm.cmd typecheck` | Exit 0 (0 diagnostics across `tsconfig.app.json` & `tsconfig.node.json`) | ✓ PASS |
| Headless Vitest UI + `mockIPC` suite | `pnpm.cmd test --run` | Exit 0 — 3 test files, **29/29 passed** (`ipc.test.ts` 13, `smoke.test.tsx` 6, `App.test.tsx` 10) | ✓ PASS |
| Vite production frontend bundle | `pnpm.cmd build` | Exit 0 — `dist/index.html`, CSS (`52.90 kB`), JS (`300.28 kB`) emitted in 1.31s | ✓ PASS |
| Rust formatting check | `cargo fmt --check` | Exit 0 (0 formatting diffs) | ✓ PASS |
| Layer 2 strict Clippy lints (`unwrap_used`/`std::thread::sleep` deny) | `cargo clippy --workspace --all-targets -- -D warnings` | Exit 0 (0 warnings across all 8 workspace crates) | ✓ PASS |
| Full Rust workspace offline test suite | `cargo test --workspace` | Exit 0 — **87/87 passed**, 0 failed across all 8 crates | ✓ PASS |
| `ts-rs` zero-drift verification | `cargo test -p prism-protocol ts_bindings_are_up_to_date` | Exit 0 — 1/1 passed, zero file mutations | ✓ PASS |
| Layer 1 external safety boundaries | `cargo test -p prism-sim-harness --test safety_boundaries` | Exit 0 — 7/7 passed (4 negative + 3 live workspace audits) | ✓ PASS |
| 12-hour seeded virtual-clock chaos soak | `cargo test -p prism-sim-harness --test soak_12h` | Exit 0 — 3/3 passed in 0.91s (0 stuck keys across `43_200_000 ms`, deterministic SHA-256) | ✓ PASS |
| Golden JSON input-trace snapshots | `cargo test -p prism-sim-harness --test trace_snapshots` | Exit 0 — 4/4 passed against committed `.snap` files | ✓ PASS |
| `prism-sim` CLI timeline output | `cargo run -p prism-sim-harness --bin prism-sim -- --scenario quick-gather` | Exit 0 — valid JSON (`"scenario": "quick-gather"`, `"finalVirtualMs": 1800`, `"tickCount": 10`, `"totalEvents": 16`, `"finalHeldKeys": 0`) | ✓ PASS |

### Probe Execution

No `scripts/**/tests/probe-*.sh` probes are declared for Phase 1.

### Requirements Coverage

| Requirement | Source Plans | Description | Status | Evidence |
| --- | --- | --- | --- | --- |
| **FOUND-01** | `01-01`, `01-09`, `01-10` | Application runs 100% externally using Windows screen capture and standard OS input without reading Roblox memory, injecting DLLs, or installing kernel drivers | ✓ SATISFIED | 3-layer guardrail implemented and passing: Layer 1 `safety_boundaries` (7/7), Layer 2 workspace Clippy (`unwrap_used`/`disallowed_methods = "deny"`, 0 warnings), Layer 3 `deny.toml` v2 + `.github/workflows/ci.yml` (`EmbarkStudios/cargo-deny-action@v2`); `prism-platform-win32` isolates approved Win32 bindings; `src-tauri` enforces least-privilege `["core:default", "log:default"]` and strict self-only CSP. |
| **FOUND-02** | `01-01`, `01-04`, `01-06`, `01-08`, `01-09`, `01-10` | Developer and CI can run automated offline unit, state-machine, and 12-hour virtual-clock dry-run tests with zero stuck keys without launching Roblox | ✓ SATISFIED | 87/87 offline Rust tests pass including `SafeInputController` LIFO/Drop cleanup (`safe_input` 7/7), `EngineRunner` FSM (`engine_runner` 10/10), atomic `ConfigStore` (`config_store` 15/15), `insta` golden snapshots (`trace_snapshots` 4/4), seeded 12-hour chaos soak (`soak_12h` 3/3), `prism-sim` CLI smoke, and `MacroSupervisor` dry-run/Drop tests (`prism-app` 10/10). |
| **FOUND-04** | `01-02`, `01-03`, `01-05`, `01-07`, `01-09`, `01-10` | Developer and CI can verify desktop UI views and IPC commands headlessly using mocked backend state | ✓ SATISFIED *(automated; visual WebView2 backstop pending human check)* | 29/29 headless Vitest tests pass under `jsdom` + `mockIPC(..., { shouldMockEvents: true })` (`smoke.test.tsx` 6, `ipc.test.ts` 13, `App.test.tsx` 10), `ts_bindings_are_up_to_date` passes 1/1 with 10 committed `src/types/generated/*.ts` files, and `commands::tests::ipc_contract_parity_with_frontend_src_lib_ipc_ts` locks 1:1 command parity between `src/lib/ipc.ts` and `src-tauri/src/commands.rs`. |

**Orphaned requirements check:** `REQUIREMENTS.md` maps exactly `FOUND-01`, `FOUND-02`, and `FOUND-04` to Phase 1 (0 orphaned requirements).

### Prohibitions Verification

Every prohibition declared across `01-01-PLAN.md` through `01-10-PLAN.md` is `verification: test` and backed by wired, passing automated tests and direct code inspection:
- **Plugin boundary (`01-01`, `01-04`):** `GatherStrategy`/`VisionExtension` never access `InputDriver` or Win32 handles; durations clamped to `MAX_STRATEGY_STEP_MS = 500` — verified (`prism-plugins-api`, `safe_input`, `safety_boundaries`).
- **External-only / no hooks / no ML in v1 (`01-01`, `01-08`, `01-10`):** Zero banned crates or Win32 hook/memory/driver tokens across all 8 workspace members; zero `std::thread::sleep` or `.unwrap()` in production code — verified (`safety_boundaries` 7/7, `cargo clippy --workspace --all-targets -- -D warnings`, `deny.toml`).
- **Offline determinism & zero side effects (`01-02`, `01-03`, `01-06`, `01-08`):** Zero remote CDN URLs (`smoke.test.tsx`), zero unrequested `src/types/generated/` mutations (`ts_drift.rs`), zero `%APPDATA%` mutations (`config_store.rs`), zero `.snap.new` files (`trace_snapshots.rs`), deterministic `ChaCha8Rng` SHA-256 (`soak_12h.rs`) — verified.
- **IPC, UI, & Tauri host hygiene (`01-05`, `01-07`, `01-09`):** Sole `@tauri-apps/api` boundary in `src/lib/ipc.ts`, zero `emitTo`/`emit_filter`, zero Radix `asChild` / `space-*` / raw palette colors / `dangerouslySetInnerHTML`, zero host `PathBuf` leakage in `IpcError`, zero confirmation dialog on `Stop Macro`, `--dry-run` disables `tauri-plugin-single-instance` — verified (`ipc.test.ts`, `App.test.tsx`, `prism-app` tests).

### Anti-Patterns Found

| File | Line | Pattern | Severity | Impact |
| --- | --- | --- | --- | --- |
| *(none)* | — | Scanned all `.rs`, `.ts`, and `.tsx` files under `crates/`, `src/`, and `src-tauri/` for `TBD`, `FIXME`, `XXX`, `TODO`, `HACK`, `PLACEHOLDER`, and `console.log` | ℹ️ Info | **0 blockers, 0 warnings, 0 debt markers found.** |

> **Advisory note (non-blocking):** `cargo-deny` is not installed locally on this Windows workstation, so Layer 3 (`deny.toml`) was verified locally via Layer 1's `workspace_guardrail_configs_align_with_layer_1` static alignment check and wired into `.github/workflows/ci.yml` (`EmbarkStudios/cargo-deny-action@v2`) for live execution on GitHub Actions upon push/PR.

### Human Verification Required

### 1. Native Windows WebView2 Visual & Interactive `--dry-run` Spot-Check (`verification: backstop`)

**Test:** From `C:\Users\gokha\Downloads\PrismMacro\PrismMacro`, launch `pnpm tauri dev -- --dry-run` on Windows. Inspect the window at its default `1024×680` size, then resize it down to the minimum `800×560` boundary. Click **Start Macro**, observe live updates for ~3 seconds, click **Pause Macro**, click **Resume Macro**, click **Stop Macro**, and cycle through all 7 sidebar sections (`Dashboard`, `Gather`, `Quests`, `Recovery`, `Calibration`, `Logs`, `Settings`).
**Expected:**
1. The native dark-mode WebView2 window opens cleanly (`Prism Macro`) without triggering single-instance collisions and displays the `Dry-Run` mode badge alongside `Profile: default`.
2. Zero layout clipping, horizontal scrollbars, or overlapping controls occur at both `1024×680` and minimum `800×560` dimensions across `E1`–`E6`.
3. While running, `Engine Snapshot` (`Lifecycle`, `Phase`, `Virtual Time`, `Ticks`) updates smoothly at `<= 10 Hz` with zero horizontal jitter (`tabular-nums`), and `Live Log Stream` displays formatted monospace entries with dark scrollbars and accurate `N / 500` count.
4. `Start Macro` → `Pause Macro` (swaps primary CTA to `Resume Macro`) → `Resume Macro` → `Stop Macro` (executes immediately with zero confirmation dialog) all transition cleanly and settle back to `Idle`.
5. Dark-mode contrast matches `01-UI-SPEC.md` (`#111318` canvas, `#181B22` sidebar/cards, `#E5A93B` warm honey-amber accent, `#F05D5E` destructive button), and deferred Phase 7 sections render cleanly while keeping header transport controls live.
**Why human:** Explicitly declared `verification: backstop` item in `01-UI-SPEC.md`, `01-07-PLAN.md`, `01-09-PLAN.md`, and `01-09-SUMMARY.md` (`D4`). Headless Vitest `jsdom` and Rust `cargo test` verify DOM semantics, IPC wiring, and `<= 10 Hz` throttling, but cannot render or visually inspect the real Windows WebView2 window, scrollbars, pixel alignment, or contrast.

### Gaps Summary

No automated implementation, wiring, or safety gaps were found (`0` blockers, `0` failed truths, `0` orphaned requirements, `0` debt markers). All automated checks (`29/29` Vitest tests, `87/87` Cargo workspace tests, strict Clippy `-D warnings`, `rustfmt`, `ts_bindings_are_up_to_date`, `safety_boundaries`, `soak_12h`, `trace_snapshots`, `prism-sim` CLI smoke, and `pnpm build`) passed cleanly offline. Status is `human_needed` solely for the planned `verification: backstop` visual spot-check in `pnpm tauri dev -- --dry-run` (Windows WebView2).

---

_Verified: 2026-12-31T00:54:00Z_
_Verifier: the agent (gsd-verifier)_
