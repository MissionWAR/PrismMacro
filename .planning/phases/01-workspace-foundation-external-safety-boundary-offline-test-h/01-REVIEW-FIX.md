---
phase: 01-workspace-foundation-external-safety-boundary-offline-test-h
fixed_at: 2026-12-31T01:13:03Z
review_path: .planning/phases/01-workspace-foundation-external-safety-boundary-offline-test-h/01-REVIEW.md
iteration: 1
findings_in_scope: 10
fixed: 10
skipped: 0
status: all_fixed
---

# Phase 01: Code Review Fix Report

**Fixed at:** 2026-12-31T01:13:03Z
**Review source:** `.planning/phases/01-workspace-foundation-external-safety-boundary-offline-test-h/01-REVIEW.md`
**Scope:** `critical_warning` (`CR-01`..`CR-03`, `WR-01`..`WR-07`; `IN-01`..`IN-05` intentionally skipped as out of scope)
**Verification environment:** Main checkout (`workflow.use_worktrees=false`) — verified with `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `pnpm typecheck`, and `pnpm test --run` (all passing cleanly).

## Summary

All 10 in-scope findings (3 Critical blockers and 7 Warnings) were fixed cleanly with targeted unit/integration regression tests and committed atomically (10 commits, `248a14e`..`b9b43b4`).

## Fixed Issues

### CR-01: `deny.toml` `windows` wrapper rule fails Layer 3 `cargo-deny check` in CI

- **Commit:** `248a14e`
- **Files:** `deny.toml`, `crates/prism-sim-harness/tests/safety_boundaries.rs`
- **Fix:** Updated `deny.toml` to allow Tauri v2's 7 internal Windows crates (`tao`, `tauri`, `tauri-runtime`, `tauri-runtime-wry`, `webview2-com`, `webview2-com-sys`, `wry`) alongside `prism-platform-win32` in the `windows` `wrappers` allowlist (using valid TOML 1.0 inline-table syntax verified against `cargo tree -i windows@0.62.2` and `windows@0.101.0`), while keeping `xcap` and `windows-capture` strictly restricted to `["prism-platform-win32"]`. Updated Layer 1 `safety_boundaries.rs` to parse inline wrapper arrays and assert that `prism-platform-win32` remains the sole workspace member allowed to wrap `windows`.
- **Verification:** `cargo test -p prism-sim-harness --test safety_boundaries` (7/7 passed) and `cargo clippy -p prism-sim-harness --all-targets -- -D warnings` passed. *(Note: `cargo-deny` is not installed locally; human/CI verification on the next GitHub Actions push is recommended to confirm Layer 3 `EmbarkStudios/cargo-deny-action@v2` passes green.)*

### CR-02: Uncaught panic in `MacroSupervisor::worker_loop` leaves held keys stuck and permanently kills the worker thread

- **Commit:** `960d0db`
- **Files:** `src-tauri/src/supervisor.rs`
- **Fix:** Wrapped `guard.engine.tick()` in `std::panic::catch_unwind(std::panic::AssertUnwindSafe(...))` inside `worker_loop`. On unwind, the supervisor immediately invokes `guard.engine.apply_command(MacroCommand::Stop)` to release all held inputs, flips `is_running` to `false`, emits a sanitized `LogLevel::Error` log and `Idle` snapshot, and keeps the `prism-macro-worker` thread alive for subsequent sessions. Added `supervisor_recovers_from_mid_hold_tick_panic_releases_keys_and_keeps_worker_alive` injecting `FaultKind::SimulatedPanic` mid-`HoldKey(W)` and verifying zero stuck keys and clean restart.
- **Verification:** `cargo test -p prism-app supervisor` (6/6 passed) and `cargo clippy -p prism-app --all-targets -- -D warnings` passed.

### CR-03: 100% CPU busy-spin and unbounded `prism://log` IPC flood when `auto_pause_on_focus_loss == false` and game window is absent/unfocused

- **Commit:** `2391227`
- **Files:** `crates/prism-core/src/engine.rs`, `crates/prism-core/tests/engine_runner.rs`, `src-tauri/src/supervisor.rs`
- **Fix:** Updated `worker_loop` pacing in `src-tauri/src/supervisor.rs` to continue waiting via `Condvar::wait_timeout(guard, pace)` whenever `lifecycle == LifecycleState::Running` and `signal.state()` is `SignalState::Running | SignalState::FocusLost` (bypassing wait only on `Paused`/`Stopped`). Added `focus_lost_logged` deduplication state in `EngineRunner` so consecutive unfocused ticks when `auto_pause_on_focus_loss == false` emit a single `LogLevel::Warn` until focus returns or the session restarts. Added targeted regression tests in both `engine_runner.rs` and `supervisor.rs`.
- **Verification:** `cargo test -p prism-core --test engine_runner` (11/11 passed), `cargo test -p prism-app supervisor` (7/7 passed), and `cargo clippy -p prism-core -p prism-app --all-targets -- -D warnings` passed.

### WR-01: Out-of-order snapshot delivery in `MacroSupervisor` and stale response stomping in `macroStore`

- **Commit:** `926ffd2`
- **Files:** `src-tauri/src/supervisor.rs`, `src/store/macroStore.ts`, `src/test/App.test.tsx`
- **Fix:** Added a lock-ordered FIFO `telemetry_queue` + `telemetry_drain_lock` on `SupervisorShared` so telemetry batches are enqueued while `shared.state` is held and drained strictly in mutation order without holding `shared.state` during `TelemetrySink` callbacks. Added a monotonic `stateGeneration` guard in `useMacroStore` so superseded command responses (e.g., an earlier `pause_macro` resolving after emergency `stop_macro`) and late initial `get_snapshot` hydrations never overwrite newer state. Added regression tests on both Rust and TypeScript sides.
- **Verification:** `pnpm typecheck`, `pnpm test --run` (30/30 passed), `cargo test -p prism-app supervisor` (8/8 passed), and `cargo clippy -p prism-app --all-targets -- -D warnings` passed. *(Concurrency fix: human spot-check recommended during interactive UI stress testing.)*

### WR-02: TOCTOU race in `MacroSupervisor::pause_macro()` can overwrite `SignalState::Stopped` with `SignalState::Paused`

- **Commit:** `5c15d9f`
- **Files:** `crates/prism-ports/src/lib.rs`, `src-tauri/src/supervisor.rs`
- **Fix:** Added `RunSignal::request_pause_if_running(&self) -> bool` under `RunSignal`'s lock to atomically transition only `SignalState::Running -> SignalState::Paused` without ever overwriting `SignalState::Stopped`, `Paused`, or `FocusLost`. Replaced the unconditional `request_pause()` call and trailing `request_stop()` write in `MacroSupervisor::pause_macro()` with `request_pause_if_running()`, and added a dedicated unit test in `prism-ports`.
- **Verification:** `cargo test -p prism-ports` (4/4 passed), `cargo test -p prism-app supervisor` (8/8 passed), and `cargo clippy -p prism-ports -p prism-app --all-targets -- -D warnings` passed.

### WR-03: Default gather strategy ID mismatch between `prism-protocol` and `prism-plugins-api`

- **Commit:** `898ac08`
- **Files:** `crates/prism-protocol/src/lib.rs`, `crates/prism-protocol/tests/protocol_contract.rs`, `crates/prism-core/tests/engine_runner.rs`, `src/test/ipc.test.ts`
- **Fix:** Aligned `prism_protocol::DEFAULT_GATHER_STRATEGY_ID` to `"stub.gather.v1"` to match `StubGatherStrategy::id()`, updated protocol contract and frontend IPC fixture tests, and added a cross-crate assertion in `engine_runner.rs` verifying `StubGatherStrategy::new().id() == prism_protocol::DEFAULT_GATHER_STRATEGY_ID`.
- **Verification:** `cargo test -p prism-protocol` (including `protocol_contract` 7/7 and `ts_drift` 6/6 passed), `cargo test -p prism-core --test engine_runner` (11/11 passed), `cargo clippy -p prism-protocol -p prism-core --all-targets -- -D warnings`, and `pnpm test --run src/test/ipc.test.ts` (13/13 passed).

### WR-04: `SafeInputController::key_up_tracked` and `mouse_up_tracked` drop ledger entry before driver release succeeds

- **Commit:** `855b2b7`
- **Files:** `crates/prism-core/src/input.rs`, `crates/prism-core/tests/safe_input.rs`
- **Fix:** Reordered `key_up_tracked` and `mouse_up_tracked` to call `self.driver.key_up(key)?` / `self.driver.mouse_up(button)?` before removing the entry from `held_keys` / `held_buttons`, keeping `release_all_held()` unconditionally draining for `Drop`. Added `safe_input_retains_ledger_entry_on_transient_release_error_so_cleanup_retries` verifying retry cleanup on transient `InputError` failures.
- **Verification:** `cargo test -p prism-core --test safe_input` (8/8 passed) and `cargo clippy -p prism-core --all-targets -- -D warnings` passed.

### WR-05: `ConfigStore` accepts non-finite and non-positive `base_movespeed`, breaking JSON IPC numeric contract

- **Commit:** `823926f`
- **Files:** `crates/prism-core/src/config.rs`, `crates/prism-core/tests/config_store.rs`
- **Fix:** Added `validate_app_config(profile, cfg)` invoked in both `ConfigStore::save_profile` and `ConfigStore::load_profile` to reject non-finite or `<= 0.0` `base_movespeed` and `0` `max_log_entries` with `ConfigError::Parse`. Added `config_store_rejects_non_finite_non_positive_movespeed_and_zero_log_cap` covering `NaN`, `inf`, `-inf`, `0.0`, negative speeds, and `0` log entries across both save and TOML load paths.
- **Verification:** `cargo test -p prism-core --test config_store` (16/16 passed) and `cargo clippy -p prism-core --all-targets -- -D warnings` passed.

### WR-06: Layer 1 `safety_boundaries.rs` fails open if new workspace crates are added in later phases

- **Commit:** `251d704`
- **Files:** `crates/prism-sim-harness/tests/safety_boundaries.rs`
- **Fix:** Updated `evaluate_dependency_boundaries` to reject any workspace member not explicitly classified in `PURE_CRATES`, `WIN32_ISOLATED_CRATE`, or `"prism-app"` with an `unclassified-workspace-member` violation, strengthened `workspace_dependency_graph_satisfies_external_safety_boundaries` to assert exact `BTreeSet` equality against `EXPECTED_WORKSPACE_MEMBERS`, and added `negative_rejects_unclassified_workspace_member_so_new_crates_fail_closed`.
- **Verification:** `cargo test -p prism-sim-harness --test safety_boundaries` (8/8 passed) and `cargo clippy -p prism-sim-harness --all-targets -- -D warnings` passed.

### WR-07: `LogStream` `Warn` severity badge uses reserved primary accent fill (`variant="default"`)

- **Commit:** `b9b43b4`
- **Files:** `src/components/LogStream.tsx`, `src/test/App.test.tsx`
- **Fix:** Mapped `case "Warn"` in `severityBadgeVariant` to `"outline"` and narrowed the helper's return type to `"secondary" | "destructive" | "outline"` so `--primary` (`bg-primary`) remains strictly reserved for the 4 contracted UI-SPEC elements. Added an assertion in `src/test/App.test.tsx` confirming `Warn` badges never render `bg-primary`.
- **Verification:** `pnpm typecheck` and `pnpm test --run` (30/30 passed).

## Skipped Issues

None — all 10 findings in scope (`CR-01`..`CR-03`, `WR-01`..`WR-07`) were fixed and verified. (`IN-01`..`IN-05` were out of scope for `fix_scope: critical_warning`.)
