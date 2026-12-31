---
phase: 01-workspace-foundation-external-safety-boundary-offline-test-h
reviewed: 2026-12-31T00:55:00Z
depth: deep
files_reviewed: 74
files_reviewed_list:
  - .cargo/config.toml
  - .gitattributes
  - .github/workflows/ci.yml
  - Cargo.toml
  - clippy.toml
  - deny.toml
  - index.html
  - package.json
  - vite.config.ts
  - vitest.config.ts
  - crates/prism-ports/Cargo.toml
  - crates/prism-ports/src/lib.rs
  - crates/prism-vision/Cargo.toml
  - crates/prism-vision/src/lib.rs
  - crates/prism-plugins-api/Cargo.toml
  - crates/prism-plugins-api/src/lib.rs
  - crates/prism-protocol/Cargo.toml
  - crates/prism-protocol/src/lib.rs
  - crates/prism-protocol/tests/ts_drift.rs
  - crates/prism-core/Cargo.toml
  - crates/prism-core/src/lib.rs
  - crates/prism-core/src/input.rs
  - crates/prism-core/src/config.rs
  - crates/prism-core/src/engine.rs
  - crates/prism-core/tests/config_store.rs
  - crates/prism-core/tests/engine_runner.rs
  - crates/prism-core/tests/safe_input.rs
  - crates/prism-platform-win32/Cargo.toml
  - crates/prism-platform-win32/src/lib.rs
  - crates/prism-sim-harness/Cargo.toml
  - crates/prism-sim-harness/src/lib.rs
  - crates/prism-sim-harness/src/bin/prism_sim.rs
  - crates/prism-sim-harness/tests/safety_boundaries.rs
  - crates/prism-sim-harness/tests/soak_12h.rs
  - src-tauri/Cargo.toml
  - src-tauri/build.rs
  - src-tauri/tauri.conf.json
  - src-tauri/capabilities/default.json
  - src-tauri/src/main.rs
  - src-tauri/src/lib.rs
  - src-tauri/src/supervisor.rs
  - src-tauri/src/commands.rs
  - src/index.css
  - src/main.tsx
  - src/App.tsx
  - src/lib/ipc.ts
  - src/lib/utils.ts
  - src/store/macroStore.ts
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
  - src/test/App.test.tsx
  - src/test/ipc.test.ts
  - src/test/setup.ts
findings:
  critical: 3
  warning: 7
  info: 5
  total: 15
  necessity: 0
status: issues_found
---

# Phase 01: Code Review Report

**Reviewed:** 2026-12-31T00:55:00Z
**Depth:** deep
**Files Reviewed:** 74
**Status:** issues_found

## Summary

Deep cross-crate and frontend/backend review of Phase 01 (`01-workspace-foundation-external-safety-boundary-offline-test-h`) verified against `GEMINI.md`, `01-CONTEXT.md`, `01-UI-SPEC.md`, React best practices, Web Interface Guidelines, CI/CD pipeline patterns, and necessity criteria.

Overall architecture is clean and well-structured: hexagonal port isolation (`FOUND-01`), atomic TOML config persistence (`D-14`), deterministic 12-hour `VirtualClock` chaos soak (`FOUND-02`), `ts-rs` drift enforcement (`D-04`), XSS-safe React rendering, StrictMode listener teardown, and selector re-render isolation are solidly implemented (`cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `pnpm typecheck`, and `pnpm test --run` all pass locally).

However, deep cross-module tracing uncovered **3 Critical blockers**, **7 Warnings**, and **5 Info** findings (0 necessity findings):
1. **`CR-01` (CI Blocker):** `deny.toml`'s `{ crate = "windows", wrappers = ["prism-platform-win32"] }` rule is guaranteed to fail `EmbarkStudios/cargo-deny-action@v2` in GitHub Actions because `tauri`, `tao`, `wry`, and `webview2-com` directly depend on `windows v0.62.2` on `x86_64-pc-windows-msvc`.
2. **`CR-02` (Panic / Stuck-Key Blocker):** `MacroSupervisor::worker_loop` calls `guard.engine.tick()` on an `Arc<Mutex<SupervisorState>>` without `catch_unwind`; a panic leaves `SafeInputController` alive (never calling `Drop` or releasing held keys) and permanently kills the background worker thread.
3. **`CR-03` (CPU Spin / IPC Flood Blocker):** When `auto_pause_on_focus_loss == false` and the game window is absent/unfocused, `worker_loop` skips its pacing sleep because `signal.is_interrupted()` is `true` for `SignalState::FocusLost`, spinning at 100% CPU and flooding `prism://log`.

## Critical Issues

### CR-01: `deny.toml` `windows` wrapper rule fails Layer 3 `cargo-deny check` in CI

**Classification:** BLOCKER
**File:** `deny.toml:34` (paired with `crates/prism-sim-harness/tests/safety_boundaries.rs:552` and `.github/workflows/ci.yml:90`)
**Issue:** `deny.toml:3-7` evaluates both `x86_64-unknown-linux-gnu` and `x86_64-pc-windows-msvc`, and line 34 bans `windows` for every crate except `wrappers = ["prism-platform-win32"]`. However, `cargo tree -i windows@0.62.2 --target all` proves that Tauri v2's own Windows stack directly depends on `windows v0.62.2`:
- `tao v0.38.1`
- `tauri v2.13.1`
- `tauri-runtime v2.13.1`
- `tauri-runtime-wry v2.14.0`
- `webview2-com v0.39.1`
- `webview2-com-sys v0.39.1`
- `wry v0.58.3`

Because `cargo-deny`'s `wrappers` check applies to every direct parent of every version of `windows` in the resolved graph, `EmbarkStudios/cargo-deny-action@v2` (`command: check` at `.github/workflows/ci.yml:90`) will fail with `error[banned]` on every push and PR. (Missed locally because `cargo-deny` is not installed on the local workstation.)
**Fix:** Allow Tauri's internal Windows crates alongside `prism-platform-win32` in `deny.toml` (while keeping `xcap` and `windows-capture` restricted strictly to `prism-platform-win32`), and update `crates/prism-sim-harness/tests/safety_boundaries.rs:550-566` to assert that `prism-platform-win32` is the sole workspace member in `windows`'s `wrappers` list:
```toml
# deny.toml
{ crate = "windows", wrappers = [
    "prism-platform-win32",
    "tao",
    "tauri",
    "tauri-runtime",
    "tauri-runtime-wry",
    "webview2-com",
    "webview2-com-sys",
    "wry",
] },
{ crate = "xcap", wrappers = ["prism-platform-win32"] },
{ crate = "windows-capture", wrappers = ["prism-platform-win32"] },
```

### CR-02: Uncaught panic in `MacroSupervisor::worker_loop` leaves held keys stuck and permanently kills the worker thread

**Classification:** BLOCKER
**File:** `src-tauri/src/supervisor.rs:194-275`
**Issue:** Unlike `prism-sim-harness`'s `soak_12h` (which moves `EngineRunner` by value into `catch_unwind` so `SafeInputController::drop()` executes on unwind), `MacroSupervisor` stores `EngineRunner` inside `Arc<Mutex<SupervisorState>>` (`supervisor.rs:179`) and invokes `guard.engine.tick()` directly inside `worker_loop` (line 225) without `std::panic::catch_unwind`. If a panic occurs inside `tick()` (e.g., in a future vision/OCR/strategy step):
1. Only the `MutexGuard` drops while `EngineRunner` and `SafeInputController` remain alive in `Arc<SupervisorShared>` — `SafeInputController::drop()` never runs, leaving any held keys stuck down (`FOUND-02` violation).
2. The `prism-macro-worker` OS thread terminates permanently.
3. Because `lock_unpoisoned` silently calls `poisoned.into_inner()`, subsequent `start_macro()` calls return `Ok(Running)` and signal a dead `Condvar` that no thread will ever read again.
**Fix:** Wrap `guard.engine.tick()` in `std::panic::catch_unwind(std::panic::AssertUnwindSafe(...))` inside `worker_loop`, immediately release all held inputs via `MacroCommand::Stop` on panic, emit a sanitized error log and `Idle` snapshot, and keep the worker loop alive:
```rust
let tick_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
    guard.engine.tick()
}));
match tick_result {
    Ok(Ok(report)) => { /* existing Ok path */ }
    Ok(Err(engine_err)) => { /* existing Err path */ }
    Err(_panic_payload) => {
        let snapshot = guard
            .engine
            .apply_command(MacroCommand::Stop)
            .unwrap_or_else(|_| guard.engine.snapshot());
        shared.is_running.store(false, Ordering::Release);
        guard.throttle.force_emit_at(&snapshot, Instant::now());
        emit_logs.push(LogEvent::new(
            snapshot.virtual_ms,
            LogLevel::Error,
            LOG_TARGET_SUPERVISOR,
            "Macro worker recovered from an unexpected internal error; all held inputs were released.",
        ));
        emit_snapshot = Some(snapshot);
    }
}
```

### CR-03: 100% CPU busy-spin and unbounded `prism://log` IPC flood when `auto_pause_on_focus_loss == false` and game window is absent/unfocused

**Classification:** BLOCKER
**File:** `src-tauri/src/supervisor.rs:265-274` (with `crates/prism-core/src/engine.rs:329-374, 437-446`)
**Issue:** When a profile has `auto_pause_on_focus_loss: false` and the Roblox window is absent or not foreground (including Phase 1 `RunMode::Live` where `Win32AdapterStub::find_game_window()` always returns `Ok(None)`), `EngineRunner::tick()` sets `self.signal.notify_focus_lost()`, keeps `self.lifecycle == LifecycleState::Running` (`engine.rs:438-440`), and appends a `LogLevel::Warn` message every tick. Back in `worker_loop`, line 269 checks:
```rust
if !shared.shutdown.load(Ordering::Acquire)
    && guard.engine.lifecycle() == LifecycleState::Running
    && !shared.signal.is_interrupted()
```
Because `SignalState::FocusLost` makes `shared.signal.is_interrupted()` return `true`, `worker_loop` skips `wait_timeout(guard, pace)` completely and loops back into `tick()` with zero delay. This pegs a CPU core at 100% and floods the WebView2 IPC channel with unbounded `prism://log` events until stopped.
**Fix:** Pace the loop whenever `lifecycle == Running` and the signal is `Running` or `FocusLost` (only bypass pacing on `Paused`/`Stopped`), and avoid emitting duplicate focus-lost warning logs on every consecutive unfocused tick:
```rust
let signal_state = shared.signal.state();
if !shared.shutdown.load(Ordering::Acquire)
    && guard.engine.lifecycle() == LifecycleState::Running
    && matches!(signal_state, SignalState::Running | SignalState::FocusLost)
{
    let _ = shared
        .wakeup
        .wait_timeout(guard, pace)
        .unwrap_or_else(|poisoned| poisoned.into_inner());
}
```

## Warnings

### WR-01: Out-of-order snapshot delivery in `MacroSupervisor` and stale response stomping in `macroStore`

**Classification:** WARNING
**File:** `src-tauri/src/supervisor.rs:254-263, 322-427`; `src/store/macroStore.ts:95-118, 206-210`
**Issue:**
1. **Backend emission race:** `worker_loop` drops `shared.state` at line 254 before calling `shared.sink.emit_snapshot(snapshot)` at line 260, and command methods (`start_macro`, `pause_macro`, `resume_macro`, `stop_macro`, `load_profile`) likewise emit after releasing `shared.state`. If `stop_macro()` executes between lines 254 and 260, `TelemetrySink` delivers `Idle` first and the worker's stale `Running` snapshot second, leaving the UI stuck displaying `Running` while the backend is `Idle`.
2. **Frontend concurrent command / hydration race:** `macroStore.ts:95-118` allows emergency `stop()` concurrently with in-flight `start()` / `pause()` / `resume()`, and unconditionally writes `set({ snapshot: result.data, ... })` on resolution. If `stop_macro` resolves (`Idle`) before an earlier `pause_macro` resolves (`Paused`), the stale response overwrites `Idle`. Similarly, `connectBackend()` (lines 206-210) unconditionally applies `getSnapshot()` even if a newer live `prism://snapshot` already arrived.
**Fix:** Serialize backend broadcasts (e.g., via an ordered emitter lock/channel reserved before dropping `shared.state`, or a monotonic sequence counter on snapshots) and guard `macroStore.ts` with a monotonic command generation counter (incremented on every command and `applySnapshot`) so superseded command responses and late initial hydrations never overwrite newer state.

### WR-02: TOCTOU race in `MacroSupervisor::pause_macro()` can overwrite `SignalState::Stopped` with `SignalState::Paused`

**Classification:** WARNING
**File:** `src-tauri/src/supervisor.rs:333-364`
**Issue:** `pause_macro()` checks `is_running.compare_exchange(true, false)` (lines 334-343), then separately calls `self.shared.signal.request_pause()` (line 346) before acquiring `shared.state`. If `stop_macro()` runs between lines 337 and 346 and calls `self.shared.signal.request_stop()`, the preempted `pause_macro()` thread subsequently executes `request_pause()`, overwriting `SignalState::Stopped` with `SignalState::Paused` (or spuriously pausing a session started by a fast `stop` -> `start`).
**Fix:** Add an atomic `RunSignal::request_pause_if_running(&self) -> bool` method under `RunSignal`'s lock that transitions only `Running -> Paused` (never overwriting `Stopped`) and use it directly in `pause_macro()`.

### WR-03: Default gather strategy ID mismatch between `prism-protocol` and `prism-plugins-api`

**Classification:** WARNING
**File:** `crates/prism-protocol/src/lib.rs:32` and `crates/prism-plugins-api/src/lib.rs:86`
**Issue:** `prism_protocol::DEFAULT_GATHER_STRATEGY_ID` is `"stub-gather-v1"` (used by `AppConfig::default()` at `prism-protocol/src/lib.rs:235` and `EngineSnapshot::idle()` at line 103), whereas `StubGatherStrategy::id()` returns `"stub.gather.v1"` (reported by `EngineRunner::snapshot()` at `crates/prism-core/src/engine.rs:226`). Default configs will not match the registered stub strategy ID once config-driven strategy selection is wired.
**Fix:** Align `DEFAULT_GATHER_STRATEGY_ID` and `StubGatherStrategy::id()` to one canonical identifier (e.g., `"stub.gather.v1"`) and add a unit test asserting `StubGatherStrategy::new().id() == prism_protocol::DEFAULT_GATHER_STRATEGY_ID`.

### WR-04: `SafeInputController::key_up_tracked` and `mouse_up_tracked` drop ledger entry before driver release succeeds

**Classification:** WARNING
**File:** `crates/prism-core/src/input.rs:78-84, 97-103`
**Issue:** Both `key_up_tracked` and `mouse_up_tracked` call `self.held_keys.remove(pos)` / `self.held_buttons.remove(pos)` *before* invoking `self.driver.key_up(key)?` / `self.driver.mouse_up(button)?`. If the driver returns a transient error (e.g., `InputError::DeviceBusy`), the input is forgotten from the ledger, so subsequent `release_all_held()` or `Drop` cleanup will never retry releasing that key/button.
**Fix:** Call the driver first and remove from the ledger only on `Ok(())` (leaving `release_all_held()` popping unconditionally so `Drop` always drains without looping):
```rust
pub fn key_up_tracked(&mut self, key: LogicalKey) -> Result<(), InputError> {
    if let Some(pos) = self.held_keys.iter().rposition(|held| *held == key) {
        self.driver.key_up(key)?;
        self.held_keys.remove(pos);
    }
    Ok(())
}
```

### WR-05: `ConfigStore` accepts non-finite and non-positive `base_movespeed`, breaking JSON IPC numeric contract

**Classification:** WARNING
**File:** `crates/prism-core/src/config.rs:342-350, 444-450`
**Issue:** TOML allows `nan` and `inf` float literals (e.g., `baseMovespeed = nan`). Neither `ConfigStore::load_profile` nor `save_profile` validates `base_movespeed.is_finite() && base_movespeed > 0.0` (or `max_log_entries > 0`). When `load_profile` returns a `NaN`/`Inf` `AppConfig` across Tauri IPC, `serde_json` serializes non-finite floats as `null`, violating `AppConfig.ts` (`baseMovespeed: number`) and risking `NaN`/divide-by-zero bugs in future movement duration math.
**Fix:** Add a `validate_app_config(profile_name, &cfg)` helper invoked in both `save_profile` and `load_profile` that rejects non-finite or `<= 0.0` `base_movespeed` and `0` `max_log_entries` with `ConfigError::Parse`.

### WR-06: Layer 1 `safety_boundaries.rs` fails open if new workspace crates are added in later phases

**Classification:** WARNING
**File:** `crates/prism-sim-harness/tests/safety_boundaries.rs:902-910`
**Issue:** `workspace_dependency_graph_satisfies_external_safety_boundaries` asserts only that every entry in `EXPECTED_WORKSPACE_MEMBERS` is present in `graph.workspace_members`, not exact equality. If a new crate (e.g., `crates/prism-quests` in Phase 6) is added to `Cargo.toml` without being registered in `PURE_CRATES`, both `is_pure` and `is_tauri_host` evaluate to `false` — silently exempting the new crate from direct Win32/UI bans, transitive UI/capture bans, and source namespace scans.
**Fix:** Assert exact set equality (`assert_eq!(graph.workspace_members, expected_members)`) so any newly added workspace crate must be explicitly classified in `safety_boundaries.rs`.

### WR-07: `LogStream` `Warn` severity badge uses reserved primary accent fill (`variant="default"`)

**Classification:** WARNING
**File:** `src/components/LogStream.tsx:33-34`
**Issue:** `01-UI-SPEC.md` (`## Color`) strictly reserves `--primary` (`#E5A93B` Honey Amber) to 4 elements: (1) `Start Macro`/`Resume Macro` CTA fill, (2) active sidebar 2px indicator + icon tint, (3) `Running` lifecycle status badge, and (4) `:focus-visible` ring. `severityBadgeVariant` maps `case "Warn"` to `"default"`, rendering `bg-primary text-primary-foreground` on warning log entries.
**Fix:** Map `case "Warn"` to `"outline"` (or `"secondary"`) so `--primary` remains strictly reserved for the 4 contracted elements.

## Info

### IN-01: `tracing::warn!` / `tracing::error!` calls are silently dropped at runtime

**File:** `Cargo.toml:26` and `src-tauri/src/lib.rs:96`
**Issue:** `src-tauri/src/lib.rs` initializes `tauri-plugin-log` (backed by the `log` crate) without enabling `tracing`'s `log` bridge feature or installing a `tracing_subscriber`. As a result, `tracing::warn!` and `tracing::error!` calls in `crates/prism-core/src/input.rs:112,117` and `src-tauri/src/lib.rs:64,70,137` are discarded at runtime.
**Fix:** Enable `tracing = { version = "0.1.45", features = ["log"] }` in `Cargo.toml` (or register `tracing-subscriber` in `src-tauri/src/lib.rs`).

### IN-02: `MacroSupervisor::new` silently falls back on corrupt `default.toml` without warning

**File:** `src-tauri/src/supervisor.rs:282-284`
**Issue:** `config_store.load_or_default(DEFAULT_PROFILE_NAME).unwrap_or_default()` discards `ConfigError::Parse`, `SymlinkRejected`, `UnsupportedSchemaVersion`, and `Io` errors silently.
**Fix:** Log a `tracing::warn!` (and emit a sanitized `LogLevel::Warn` `LogEvent`) when falling back to defaults due to a corrupted or invalid `default.toml`.

### IN-03: Dead intermediate assignment to `LifecycleState::Stopping` in `EngineRunner::stop()`

**File:** `crates/prism-core/src/engine.rs:277-280`
**Issue:** `self.lifecycle = LifecycleState::Stopping;` is immediately overwritten on the next line by `self.lifecycle = LifecycleState::Idle;` with no intermediate observer or state publication.
**Fix:** Remove the dead store (or emit a snapshot transition if asynchronous shutdown is added in Phase 5).

### IN-04: `LogStream` uses array index in React keys and omits tail-pinning

**File:** `src/components/LogStream.tsx:95-97` and `src/store/macroStore.ts:68-73`
**Issue:** Keying log rows with `${entry.timestampMs}-${entry.level}-${entry.target}-${index}` causes all 500 keys to shift on every FIFO eviction after reaching `MAX_LOG_ENTRIES`, remounting the entire list and clearing text selection; additionally, `LogStream` does not tail-pin newest rows as described in `01-UI-SPEC.md`.
**Fix:** Attach a monotonic numeric `id` to stored log entries in `macroStore.ts` for stable keys and optionally auto-scroll the viewport when already pinned at the bottom.

### IN-05: Minor hydration fallback label, CLI flag handling, and unused crate dependencies

**File:** `src/components/ControlBar.tsx:44`, `src/components/StatusSummary.tsx:46-48`, `crates/prism-sim-harness/src/bin/prism_sim.rs:188-206`, `crates/prism-plugins-api/Cargo.toml:11`, `crates/prism-sim-harness/Cargo.toml:25`, `src-tauri/Cargo.toml:33`
**Issue:**
- When initial `get_snapshot` fails (`hydrated === true`, `snapshot === null`), `ControlBar` and `StatusSummary` display `"Idle"` while `Start Macro` is disabled; `"Unavailable"` would better match the error state.
- `prism-sim` validates `--duration-ms` and `--max-ticks` for all scenarios (`prism_sim.rs:172-186`) but silently ignores them on `quick-gather`, `pause-resume`, `focus-loss`, and `mid-hold-stop`.
- Unused crate dependencies: `thiserror` in `crates/prism-plugins-api/Cargo.toml:11` and `src-tauri/Cargo.toml:33`, and `tracing` in `crates/prism-sim-harness/Cargo.toml:25`.
**Fix:** Render `"Unavailable"` when `hydrated && snapshot === null`, document or reject `--duration-ms`/`--max-ticks` for fixed scenarios in `prism-sim`, and remove unused direct dependencies.

---

_Reviewed: 2026-12-31T00:55:00Z_
_Reviewer: the agent (gsd-code-reviewer)_
_Depth: deep_
