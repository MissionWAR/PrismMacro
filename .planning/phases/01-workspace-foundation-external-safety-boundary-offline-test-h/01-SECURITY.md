---
phase: "01"
slug: "workspace-foundation-external-safety-boundary-offline-test-h"
status: draft
# threats_open = count of OPEN threats at or above workflow.security_block_on severity (the blocking gate)
threats_open: 1
asvs_level: 2
block_on: medium
created: "2026-12-31"
---

# Phase 01 — Security

> Per-phase security contract: threat register, accepted risks, and audit trail.

---

## Trust Boundaries

| Boundary | Description | Data Crossing |
|----------|-------------|---------------|
| External registries & CI (`Cargo.toml`, `deny.toml`, `pnpm-lock.yaml`, `.github/workflows/ci.yml`) -> Workspace targets | Third-party Rust crates, Tauri v2 dependencies, npm packages, and GitHub Actions workflows enter developer and CI builds. | Crate/package source trees, lockfiles, CI runner permissions |
| Plugin seam (`prism-plugins-api`) -> Core input execution (`prism-core` / `prism-ports`) | Optional/third-party `GatherStrategy` and `VisionExtension` implementations return intents into the core execution loop without holding `InputDriver` or Win32 handles. | Read-only `FrameBuffer` / `GameFacts` in; bounded `StrategyAction` intents out |
| Pure domain (`prism-ports`, `prism-vision`, `prism-protocol`, `prism-core`, `prism-sim-harness`) -> OS adapter (`prism-platform-win32`) | Platform Win32 APIs cross strictly at the `prism-platform-win32` boundary; pure crates remain OS-agnostic and testable offline. | Port trait calls (`ScreenCapture`, `InputDriver`, `WindowManager`, `HotkeyListener`, `ProcessLauncher`) |
| Rust backend (`prism-core` / `src-tauri`) <-> WebView2 React UI (`src/lib/ipc.ts`, `src/store/macroStore.ts`, `src/components/*.tsx`) | Serialized DTOs (`EngineSnapshot`, `LogEvent`, `IpcError`, `AppConfig`, `MacroCommand`) and Tauri capabilities cross the IPC wire and render inside WebView2. | Commands, telemetry events (`<= 10 Hz`), structured errors, profile names/configs |
| Untrusted profile names & CLI flags (`src-tauri`, `prism-sim`) -> Local filesystem (`ConfigStore`, JSON report export) | User/UI/CLI profile names and output paths cross into `%APPDATA%/PrismMacro/profiles/`, `./portable/profiles/`, and report export paths. | Profile names, TOML configs (`<= 1 MiB`), simulation JSON reports |
| Chaos fault injector & external window state (`RunSignal`, `WindowManager`) -> `SafeInputController` / `EngineRunner` | Mid-hold `Stop`/`Pause`/`FocusLost` signals, unfocused windows, and panics cross into active key holds. | Signal state transitions, foreground window checks, held-key ledgers |

---

## Threat Register

| Threat ID | Category | Component | Severity | Disposition | Mitigation | Status |
|-----------|----------|-----------|----------|-------------|------------|--------|
| T-01-01 | Elevation of Privilege / Tampering | `deny.toml`, `crates/prism-ports`, `crates/prism-vision`, `crates/prism-plugins-api`, `crates/prism-platform-win32` | high | mitigate | `deny.toml:13-42` bans 11 hook/memory/injection/driver crates and 4 ML/CV crates, isolates `xcap`/`windows-capture` to `["prism-platform-win32"]` and `windows` to `prism-platform-win32` + Tauri internal crates only; `prism-platform-win32/Cargo.toml:11-12` scopes `windows` under `cfg(windows)`; verified in `safety_boundaries.rs:109-119,254-327,646-700`. | closed |
| T-01-02 | Denial of Service / Tampering | `crates/prism-plugins-api/src/lib.rs`, `crates/prism-ports/src/lib.rs` | high | mitigate | `crates/prism-plugins-api/src/lib.rs:5-66` restricts `GatherStrategy::next_step` and `VisionExtension::analyze_extension` to read-only `&FrameBuffer`/`&GameFacts` returning pure `StrategyAction` intents with zero `InputDriver`/Win32 access; enforced at execution boundary via `duration_ms.min(MAX_STRATEGY_STEP_MS)` (`500ms`) in `crates/prism-core/src/input.rs:200-217`. | closed |
| T-01-03 | Denial of Service | `Cargo.toml`, `clippy.toml`, `crates/prism-ports/src/lib.rs` | medium | mitigate | `Cargo.toml:14-16` sets `unwrap_used = "deny"` and `disallowed_methods = "deny"`; `clippy.toml:4-6` bans `std::thread::sleep`; all 8 workspace member `Cargo.toml` files inherit `[lints] workspace = true`; `crates/prism-ports/src/lib.rs:195-272` uses poison-safe `Condvar::wait_timeout`. | closed |
| T-01-04 | Tampering | `index.html`, `src/index.css`, `src/components/ui/*` | medium | mitigate | `index.html:1-13` and `src/index.css:1-101` contain zero remote HTTP/HTTPS `<script>`, `<link>`, or `@import url(...)` loads; all 7 `src/components/ui/*.tsx` primitives are clean local `@shadcn` Base UI components; asserted on disk in `src/test/smoke.test.tsx:251-299`. | closed |
| T-01-05 | Information Disclosure / Repudiation | `src/test/setup.ts`, `vitest.config.ts` | low | mitigate | `vitest.config.ts:15-19` and `src/test/setup.ts:1-24` back `window.crypto.getRandomValues` with Node `randomFillSync` and enforce `cleanup()` + `clearMocks()` in `afterEach`; verified in `src/test/smoke.test.tsx:184-249`. | closed |
| T-01-06 | Tampering | `crates/prism-protocol/src/lib.rs`, `crates/prism-protocol/tests/ts_drift.rs`, `src/types/generated/*.ts` | medium | mitigate | `crates/prism-protocol/src/lib.rs:48-286` omits `#[ts(export)]` on all 10 DTOs and exports via `export_all_ts_bindings`; `.cargo/config.toml:1-3` sets `TS_RS_LARGE_INT = "number"`; `crates/prism-protocol/tests/ts_drift.rs:42-270` verifies 1:1 CRLF-normalized parity + zero `bigint` via `TempDir` and gates writes behind `UPDATE_TS_BINDINGS=1`. | closed |
| T-01-07 | Information Disclosure / Tampering | `crates/prism-protocol/src/lib.rs`, `crates/prism-protocol/Cargo.toml` | medium | mitigate | `crates/prism-protocol/src/lib.rs:117-176,243-256` defines structured `IpcError` with 8 `SCREAMING_SNAKE_CASE` codes and `#[serde(deny_unknown_fields)]` on `MacroCommand`; `crates/prism-protocol/Cargo.toml:8-11` depends strictly on `serde`, `thiserror`, `ts-rs`; tested in `protocol_contract.rs:94-137,227-266`. | closed |
| T-01-08 | Denial of Service / Tampering | `crates/prism-core/src/input.rs` (`SafeInputController`) | high | mitigate | `crates/prism-core/src/input.rs:24-251` keeps `driver: I` private, maintains deduplicated LIFO `held_keys`/`held_buttons` ledgers, routes waits via `Clock::sleep_interruptible`, drains all inputs unconditionally on driver error, and invokes `release_all_held()` in `impl Drop`; verified across `Stop`/`Pause`/`FocusLost` and `catch_unwind` in `safe_input.rs:254-586`. | closed |
| T-01-09 | Tampering / Denial of Service | `crates/prism-core/src/input.rs`, `crates/prism-core/src/engine.rs` | medium | mitigate | `crates/prism-core/src/engine.rs:163-171` checks `strategy.api_version() == PLUGIN_API_VERSION`; `crates/prism-core/src/input.rs:200-217` clamps durations to `MAX_STRATEGY_STEP_MS` (`500ms`); `crates/prism-core/src/engine.rs:348-389` enforces fail-closed `find_game_window()` + `is_foreground()` checks before any capture/input; verified in `engine_runner.rs:417-439,586-636`. | closed |
| T-01-10 | Information Disclosure / Tampering | `crates/prism-core/src/engine.rs`, `crates/prism-core/Cargo.toml` | medium | mitigate | **ASVS L2 Gap:** `crates/prism-core/Cargo.toml:8-19` isolates pure deps and inherits workspace lints, but `From<EngineError> for IpcError` (`crates/prism-core/src/engine.rs:78-99`) passes raw `cause.to_string()` verbatim into `IpcError.details` for `Capture`, `Window`, `Vision`, and `Input` variants (which carry arbitrary `String` payloads and render directly in `src/components/IpcErrorAlert.tsx:31-38`). `crates/prism-core/tests/engine_runner.rs:853-916` checks `ipc.message` only and omits assertions on `ipc.details`. | open |
| T-01-11 | Tampering / Information Disclosure | `src/lib/ipc.ts` | medium | mitigate | `@tauri-apps/api/core` and `@tauri-apps/api/event` imports are confined to `src/lib/ipc.ts:1-2` (asserted in `ipc.test.ts:846-867`, `App.test.tsx:813-815`); `normalizeIpcError` (`src/lib/ipc.ts:22-31,81-179`) enforces the 8-value `IPC_ERROR_CODES` allowlist and sanitizes rejections; `validateProfileName` (`src/lib/ipc.ts:18,181-190,260-282`) enforces `/^[A-Za-z0-9_-]{1,64}$/` before `load_profile`/`save_profile`. | closed |
| T-01-12 | Denial of Service | `src/store/macroStore.ts`, `src/lib/ipc.ts` | medium | mitigate | `src/store/macroStore.ts:69-74,193-246,251-269` caps logs at `MAX_LOG_ENTRIES = 500` (FIFO), guards `connectBackend()` with a StrictMode `disposed` flag, and exports atomic selectors; `src/lib/ipc.ts:192-222,285-305` validates `onSnapshot`/`onLog` payload shapes and finite numbers; verified in `ipc.test.ts:482-590,703-844`. | closed |
| T-01-13 | Tampering / Information Disclosure | `crates/prism-core/src/config.rs` | high | mitigate | `crates/prism-core/src/config.rs:64-222,412-439,555-586` enforces `^[A-Za-z0-9_-]{1,64}$`, rejects Windows DOS reserved names (`CON`..`LPT9`), verifies parent/filename containment, checks `fs::symlink_metadata` before every read/write/delete, enforces 1 MiB cap via metadata + `File::take`, and strips all raw host paths from `ConfigError -> IpcError` (`message` and `details`); verified in `config_store.rs:14-83,644-797`. | closed |
| T-01-14 | Tampering / Denial of Service | `crates/prism-core/src/config.rs` | medium | mitigate | `crates/prism-core/src/config.rs:241-248,377-395,588-606` uses same-directory `NamedTempFile::new_in` + `write_all` + `flush` + `sync_all` + `persist`, requires regular-file `portable.flag` (`is_file()`), validates `schema_version` on save and load, and isolates all tests in `TempDir`. | closed |
| T-01-15 | Tampering / Information Disclosure (WebView XSS) | `src/components/*.tsx`, `src/App.tsx` | medium | mitigate | All backend strings render strictly as escaped React text nodes across `LogStream.tsx:96-116`, `IpcErrorAlert.tsx:24-39`, `StatusSummary.tsx:66-98`, `SidebarNav.tsx:92-94`, `ControlBar.tsx:58-76`, and `App.tsx:26-41` with zero raw HTML or script sinks; verified dynamically and statically in `src/test/App.test.tsx:419-520,788-845`. | closed |
| T-01-16 | Denial of Service / Elevation of Privilege | `src/components/ControlBar.tsx`, `src/components/SidebarNav.tsx`, `src/components/LogStream.tsx`, `src/App.tsx` | medium | mitigate | Atomic Zustand selectors incur 0 extra re-renders on `SidebarNav`/`ControlBar` at 10 Hz (`App.test.tsx:678-786`); `LogStream.tsx:46,90-118` caps DOM rows at 500 inside `ScrollArea`; `ControlBar.tsx:49-54,116-127` keeps `Stop Macro` unblocked with no confirmation modal; zero direct `@tauri-apps/api` imports in UI (`App.test.tsx:813-815`). | closed |
| T-01-17 | Tampering / Denial of Service | `crates/prism-sim-harness/src/bin/prism_sim.rs` | medium | mitigate | `prism_sim.rs:21-180` parses `--scenario` via `clap::ValueEnum`, validates `--profile` via `validate_profile_name`, rejects `..` and symlinks on output file and parent via `fs::symlink_metadata`, writes atomically via `NamedTempFile::new_in` + `sync_all` + `persist`, and enforces `MAX_SIM_DURATION_MS` (`86_400_000`) and `MAX_SIM_TICKS` (`1_000_000`); verified in `prism_sim.rs:236-410`. | closed |
| T-01-18 | Denial of Service / Repudiation | `crates/prism-sim-harness/src/lib.rs`, `tests/soak_12h.rs`, `tests/trace_snapshots.rs` | medium | mitigate | `crates/prism-sim-harness/src/lib.rs:28,348-386,920-1155` drives 12h (`43_200_000 ms`) chaos faults strictly from seeded `ChaCha8Rng`, exercises real `SafeInputController::drop()` inside `catch_unwind`, verifies `recorder.held_count() == 0` via poison-safe `RecorderHandle` after every fault, and verifies deterministic SHA-256 digests + `seed={seed}` reporting (`soak_12h.rs:24-135`, `trace_snapshots.rs:1-112`). | closed |
| T-01-19 | Elevation of Privilege / Tampering | `src-tauri/capabilities/default.json`, `src-tauri/tauri.conf.json` | high | mitigate | `src-tauri/capabilities/default.json:1-6` grants strictly `["core:default", "log:default"]` to `["main"]`; `src-tauri/tauri.conf.json:24-26` sets strict self-only CSP (`default-src 'self'`, `script-src 'self'`, `object-src 'none'`, `frame-ancestors 'none'`, zero `unsafe-eval`, zero remote origins); `src-tauri/build.rs:1-3` uses standard user integrity (`asInvoker`); verified in `src-tauri/src/commands.rs:274-289`. | closed |
| T-01-20 | Denial of Service | `src-tauri/src/supervisor.rs`, `src-tauri/src/lib.rs` | medium | mitigate | `supervisor.rs:48-103,233-331,552-565` throttles steady-state snapshots to `>= 100ms` (`<= 10 Hz`) with immediate lifecycle emission, runs `--dry-run` with zero-retention streaming (`build_dry_run_runner_with_retention(config, false)`), paces worker via `Condvar::wait_timeout` with lock released before emitting, and joins + stops/releases held keys in `Drop`; `src-tauri/src/lib.rs:33-47,82-89` enforces `tauri-plugin-single-instance` on live launches. | closed |
| T-01-21 | Tampering / Information Disclosure | `src-tauri/src/commands.rs`, `src-tauri/src/supervisor.rs`, `src-tauri/src/lib.rs` | medium | mitigate | All 8 `#[tauri::command]` handlers (`commands.rs:64-119`, registered in `lib.rs:117-126`) return structured `Result<T, IpcError>`; profile CRUD routes strictly through `ConfigStore` (`supervisor.rs:498-534`) with `save_profile` discarding `PathBuf`; `--dry-run` parsed by exact token equality (`lib.rs:33-41`); zero host-path leakage and `ipc.ts` parity verified in `commands.rs:144-301`. | closed |
| T-01-22 | Elevation of Privilege / Tampering | `crates/prism-sim-harness/tests/safety_boundaries.rs` | high | mitigate | `safety_boundaries.rs:20-1071` enforces 3-scope `cargo_metadata` dependency auditing with fail-closed workspace classification, recursive `.rs` scanning across `crates/` and `src-tauri/` (excluding only `SELF_TEST_REL_PATH`, asserting `files.len() >= 15`), and 5 negative TDD self-tests proving non-tautological rejection. | closed |
| T-01-23 | Elevation of Privilege / Information Disclosure | `.github/workflows/ci.yml` | high | mitigate | `.github/workflows/ci.yml:1-131` sets top-level `permissions: contents: read`, triggers only on `push`/`pull_request`/`workflow_dispatch`, pins official Actions (`checkout@v4`, `pnpm/action-setup@v4`, `setup-node@v4`, `rust-toolchain@stable`, `rust-cache@v2`, `cargo-deny-action@v2`), enforces `pnpm install --frozen-lockfile`, has zero curl-to-shell downloads, and sets `timeout-minutes` (`20`/`25`). | closed |
| T-01-24 | Tampering / Repudiation | `.github/workflows/ci.yml`, `crates/prism-sim-harness/tests/safety_boundaries.rs`, `clippy.toml`, `deny.toml` | medium | mitigate | `safety_boundaries.rs:509-721,1073-1091` cross-checks active rules in `Cargo.toml`, `clippy.toml`, and `deny.toml`; `.github/workflows/ci.yml:20-131` enforces both `ubuntu-latest` (explicit 6 pure crates, `ts_bindings_are_up_to_date` without auto-update env var, `safety_boundaries`, `trace_snapshots`, `soak_12h`, `prism-sim`, Clippy `-D warnings`, `cargo-deny-action@v2`, Vitest/build) and `windows-latest` (`pnpm build` preceding `cargo test --workspace`, `prism-sim`, Clippy `-D warnings`). | closed |
| T-01-SC | Tampering | `Cargo.toml`, `deny.toml`, `package.json`, `pnpm-lock.yaml`, `crates/*/Cargo.toml`, `src-tauri/Cargo.toml`, `.github/workflows/ci.yml` | high | mitigate | `deny.toml:15,61-63` enforces `wildcards = "deny"`, `unknown-registry = "deny"`, `unknown-git = "deny"`; root `Cargo.toml:18-52` and all 8 member manifests pin audited Rust/Tauri v2 dependencies with zero wildcards and `[lints] workspace = true`; `package.json:6,16-43` pins `pnpm@10.26.1` with committed `pnpm-lock.yaml`, default lifecycle-script blocking, `--frozen-lockfile`, and `cargo-deny-action@v2` in CI (`.github/workflows/ci.yml:46,89-90,113`). | closed |

*Status: open · closed · open — below medium threshold (non-blocking)*
*Severity: critical > high > medium > low — only open threats at or above workflow.security_block_on (medium) count toward threats_open*
*Disposition: mitigate (implementation required) · accept (documented risk) · transfer (third-party)*

---

## Open Blocking Findings (Remediation Required)

### T-01-10 — Unsanitized `EngineError` details leak across IPC boundary (`medium`, blocking)

- **Trust Boundary:** `prism-core` (`EngineError`) -> `prism-protocol` (`IpcError`) -> WebView UI (`src/components/IpcErrorAlert.tsx`)
- **Evidence:**
  - `crates/prism-core/src/engine.rs:78-99` attaches raw `cause.to_string()` directly to `IpcError.details` for `EngineError::Capture(cause)`, `EngineError::Window(cause)`, `EngineError::Vision(cause)`, and `EngineError::Input(cause)`.
  - `crates/prism-ports/src/lib.rs:275-307` allows arbitrary `String` payloads inside `CaptureError`, `WindowError`, and `InputError`, which therefore flow verbatim across the IPC wire and into `src/components/IpcErrorAlert.tsx:31-38`.
  - `crates/prism-core/tests/engine_runner.rs:853-916` injects `"C:\\internal\\driver\\panic_trace"`, `"C:\\Windows\\System32\\user32.dll"`, and `"panic at crates/prism-core/src/input.rs:42"` into those error variants, yet asserts only `!ipc.message.contains(...)`, missing that `ipc.details` leaks all three verbatim.
- **Required Fix:**
  1. Map `CaptureError`, `WindowError`, `VisionError`, and `InputError` variants inside `From<EngineError> for IpcError` (`crates/prism-core/src/engine.rs:78-99`) to static, path-free diagnostic tags or safe structured numeric metadata (omitting raw `String` payloads), matching the `ConfigError -> IpcError` boundary discipline in `crates/prism-core/src/config.rs:64-172`.
  2. Expand `engine_runner_ipc_error_conversion_is_sanitized` (`crates/prism-core/tests/engine_runner.rs:853-916`) to assert that BOTH `ipc.message` AND `ipc.details` contain zero raw host paths, driver internals, or panic strings.
  3. Re-run `/gsd-secure-phase 01` to verify `T-01-10` closes (`threats_open: 0`, `status: verified`).

---

## Accepted Risks Log

No accepted risks.

---

## Security Audit Trail

| Audit Date | Threats Total | Closed | Open | Run By |
|------------|---------------|--------|------|--------|
| 2026-12-31 | 25 | 24 | 1 | gsd-security-auditor (ASVS L2, block_on: medium) |

---

## Sign-Off

- [x] All threats have a disposition (mitigate / accept / transfer)
- [x] Accepted risks documented in Accepted Risks Log
- [ ] `threats_open: 0` confirmed
- [ ] `status: verified` set in frontmatter

**Approval:** pending
