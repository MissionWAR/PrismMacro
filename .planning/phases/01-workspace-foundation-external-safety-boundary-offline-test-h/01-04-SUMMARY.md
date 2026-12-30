---
phase: 01-workspace-foundation-external-safety-boundary-offline-test-h
plan: "04"
subsystem: core
tags: [rust, prism-core, raii, lifo, safe-input, fsm, engine-runner, plugin-abi, tdd]

# Dependency graph
requires:
  - phase: 01-workspace-foundation-external-safety-boundary-offline-test-h
    provides: Root Hexagonal Cargo workspace, prism-ports (6 pure traits + RunSignal), prism-vision (GameFacts + StubVisionPipeline), prism-plugins-api (PLUGIN_API_VERSION + MAX_STRATEGY_STEP_MS + GatherStrategy + StubGatherStrategy) (01-01), and prism-protocol (EngineSnapshot, IpcError, LogEvent, AppConfig, MacroCommand, LifecycleState, GameplayPhase, RunMode) (01-03)
provides:
  - Pure OS-agnostic prism-core crate inheriting [workspace.lints.clippy] (unwrap_used = deny, disallowed_methods = deny) with zero Win32, Tauri UI, tokio, or ML/AI dependencies
  - Single-writer RAII SafeInputController<I, C> owning InputDriver exclusively with deduplicated LIFO held-key and held-mouse-button ledgers, Clock::sleep_interruptible waits, MAX_STRATEGY_STEP_MS (500ms) strategy clamping, driver error resilience, and Drop release-all
  - Hierarchical Lifecycle/Gameplay EngineRunner<I, C, S, W, V, G> enforcing Idle -> Starting -> Running <-> Paused -> Stopping -> Idle transitions, deterministic inner priority arbitration (Reconnecting > Recovering > ClaimingHive > Converting > ReturningToHive > Gathering), fail-closed WindowManager focus protection, PLUGIN_API_VERSION verification, and bounded StubGatherStrategy execution
  - Sanitized EngineError -> IpcError mapping keeping user-facing messages free of raw OS paths and panic traces
  - 17 offline TDD tests across crates/prism-core/tests/safe_input.rs (7) and crates/prism-core/tests/engine_runner.rs (10)
affects:
  - 01-06-PLAN.md
  - 01-08-PLAN.md
  - 01-09-PLAN.md
  - 01-10-PLAN.md

# Actuals (#2632) & Plan Commit Ledger (#3968)
actuals:
  tokens: 26000
  basis: touched
  tasks: 3
  commits: 5
plan_head_before: fe58154eb1eaaf4cbe5443cbc9ca770ed33f5531
plan_head_after: 20b76a5df7d35fce2848912d20df0e3d83b46d5c

# Tech tracking
tech-stack:
  added:
    - tracing@0.1.45
  patterns:
    - Single-writer RAII SafeInputController<I, C> taking exclusive ownership of InputDriver + shared Arc<Clock>, never exposing &mut I, draining deduplicated LIFO held-key and held-mouse-button ledgers on interrupt, error, and Drop (D-10)
    - Strategy action safety clamping (duration_ms.min(MAX_STRATEGY_STEP_MS)) and construction-time PLUGIN_API_VERSION validation so third-party or future GatherStrategy plugins cannot cause runaway holds or ABI mismatches (D-12)
    - Hierarchical outer Lifecycle FSM + inner Gameplay priority arbitrator (select_gameplay_phase) with fail-closed WindowManager focus guard and centralized apply_interruption synchronization
    - Sanitized domain-to-IPC error envelope mapping (From<EngineError> for IpcError) isolating technical diagnostics into optional details while keeping user-facing messages clean

key-files:
  created:
    - crates/prism-core/Cargo.toml
    - crates/prism-core/src/lib.rs
    - crates/prism-core/src/input.rs
    - crates/prism-core/src/engine.rs
    - crates/prism-core/tests/safe_input.rs
    - crates/prism-core/tests/engine_runner.rs
  modified:
    - Cargo.lock

key-decisions:
  - "Exposed EngineRunner::stop(&mut self) -> EngineSnapshot and EngineRunner::update_config(&mut self, AppConfig) -> EngineSnapshot as infallible operations while apply_command wraps all MacroCommand variants in Result<EngineSnapshot, EngineError>, guaranteeing emergency stop can never fail regardless of current LifecycleState"
  - "Allowed EngineRunner::tick() to re-check WindowManager and auto-clear stale SignalState::FocusLost when config.auto_pause_on_focus_loss == false, preserving fail-closed zero-input safety during focus loss without deadlocking subsequent ticks once focus returns"
  - "Reported active_strategy_id directly from self.strategy.id() (\"stub.gather.v1\" for StubGatherStrategy from 01-01) rather than hardcoding prism-protocol's DEFAULT_GATHER_STRATEGY_ID (\"stub-gather-v1\"); downstream plans (01-08, 01-09) should expect active_strategy_id to match the active GatherStrategy::id()"

patterns-established:
  - "RAII Input Cleanup Contract: every hold, wait, pause, emergency stop, focus loss, transient driver key_up error, and caught panic unwind leaves SafeInputController::held_count() == 0 and releases inputs in deterministic LIFO order"
  - "Centralized Interruption Synchronization: EngineRunner::apply_interruption unifies pre-tick, window-guard focus-loss, and post-tick SignalState handling into one zero-duplication code path"
  - "Strict TDD Ancestry & Poison-Safe Test Doubles: RED tests fail on planned assertions against compiling stubs before GREEN implementation; integration test helper structs use Mutex::lock().unwrap_or_else(|p| p.into_inner()) to stay both poison-safe across catch_unwind and clean under clippy::unwrap_used = deny"

requirements-completed:
  - FOUND-02

coverage:
  - id: D1
    description: "Pure OS-agnostic prism-core crate manifest inheriting workspace lints (unwrap_used = deny, disallowed_methods = deny) with zero Win32, Tauri UI, tokio, or ML/AI dependencies"
    requirement: FOUND-02
    verification:
      - kind: other
        ref: "cargo clippy --workspace --all-targets -- -D warnings && cargo fmt --check"
        status: pass
      - kind: other
        ref: "source audit crates/prism-core/src/*.rs (zero unwrap/expect/std::thread::sleep/windows/tauri/tokio)"
        status: pass
    human_judgment: false
  - id: D2
    description: "Single-writer RAII SafeInputController with deduplicated LIFO held-key/mouse-button ledgers, Clock::sleep_interruptible waits, MAX_STRATEGY_STEP_MS (500ms) strategy clamping, driver key_up error resilience, and Drop panic-unwind cleanup"
    requirement: FOUND-02
    verification:
      - kind: unit
        ref: "crates/prism-core/tests/safe_input.rs#safe_input_hold_key_completes_and_releases"
        status: pass
      - kind: unit
        ref: "crates/prism-core/tests/safe_input.rs#safe_input_pre_interrupted_signal_emits_no_key_down"
        status: pass
      - kind: unit
        ref: "crates/prism-core/tests/safe_input.rs#safe_input_deduplicates_and_releases_multi_key_lifo"
        status: pass
      - kind: unit
        ref: "crates/prism-core/tests/safe_input.rs#safe_input_mid_hold_stop_pause_and_focus_lost_release_all_lifo"
        status: pass
      - kind: integration
        ref: "crates/prism-core/tests/safe_input.rs#safe_input_drop_releases_held_keys_on_caught_panic_unwind"
        status: pass
      - kind: unit
        ref: "crates/prism-core/tests/safe_input.rs#safe_input_execute_strategy_action_clamps_unbounded_duration"
        status: pass
      - kind: unit
        ref: "crates/prism-core/tests/safe_input.rs#safe_input_release_all_continues_after_driver_key_up_error"
        status: pass
    human_judgment: false
  - id: D3
    description: "Hierarchical Lifecycle/Gameplay EngineRunner enforcing FSM transitions, PLUGIN_API_VERSION validation, priority ladder arbitration (select_gameplay_phase), fail-closed WindowManager focus guard, MacroCommand dispatch, and deterministic StubVisionPipeline + StubGatherStrategy execution offline"
    requirement: FOUND-02
    verification:
      - kind: unit
        ref: "crates/prism-core/tests/engine_runner.rs#engine_runner_lifecycle_transitions_and_invalid_guards"
        status: pass
      - kind: unit
        ref: "crates/prism-core/tests/engine_runner.rs#engine_runner_rejects_mismatched_plugin_api_version"
        status: pass
      - kind: unit
        ref: "crates/prism-core/tests/engine_runner.rs#engine_runner_priority_ladder_select_gameplay_phase"
        status: pass
      - kind: integration
        ref: "crates/prism-core/tests/engine_runner.rs#engine_runner_drives_stub_vision_and_stub_gather_strategy"
        status: pass
      - kind: integration
        ref: "crates/prism-core/tests/engine_runner.rs#engine_runner_focus_loss_and_missing_window_auto_pause_zero_input"
        status: pass
      - kind: integration
        ref: "crates/prism-core/tests/engine_runner.rs#engine_runner_mid_tick_stop_and_pause_signals_release_keys_and_sync_lifecycle"
        status: pass
      - kind: unit
        ref: "crates/prism-core/tests/engine_runner.rs#engine_runner_apply_command_and_update_config"
        status: pass
    human_judgment: false
  - id: D4
    description: "Full-runner mid-tick panic unwind safety, non-gathering zero-movement-key guarantee, and sanitized EngineError -> IpcError envelope conversion"
    requirement: FOUND-02
    verification:
      - kind: integration
        ref: "crates/prism-core/tests/engine_runner.rs#engine_runner_drop_releases_held_keys_on_mid_tick_panic"
        status: pass
      - kind: integration
        ref: "crates/prism-core/tests/engine_runner.rs#engine_runner_non_gathering_phases_emit_zero_movement_keys"
        status: pass
      - kind: unit
        ref: "crates/prism-core/tests/engine_runner.rs#engine_runner_ipc_error_conversion_is_sanitized"
        status: pass
      - kind: integration
        ref: "cargo test -p prism-ports -p prism-vision -p prism-plugins-api -p prism-protocol -p prism-core"
        status: pass
    human_judgment: false

# Metrics
duration: 6min
completed: 2026-12-30
status: complete
---

# Phase 01 Plan 04: Pure `prism-core` `SafeInputController` & `EngineRunner` Summary

**Implemented the pure OS-agnostic `prism-core` crate delivering the single-writer RAII `SafeInputController` (deduplicated LIFO held-input ledger, `Clock::sleep_interruptible`, 500ms strategy clamping, and `Drop` unwind cleanup) and hierarchical Lifecycle/Gameplay `EngineRunner` wired to `StubVisionPipeline` and `StubGatherStrategy`, passing all 17 offline TDD tests and strict Clippy lints with zero warnings.**

## Performance

- **Duration:** 6 min
- **Started:** 2026-12-30T20:08:16Z
- **Completed:** 2026-12-30T20:13:45Z
- **Tasks:** 3
- **Files modified:** 7 (6 created, 1 modified)

## TDD Execution Audit (RED -> GREEN -> REFACTOR)

- **Task 1 RED (`8e0e7cf`):** Created `crates/prism-core/Cargo.toml`, compiling stubs in `crates/prism-core/src/{lib.rs,input.rs}`, and all 7 `safe_input_*` tests in `crates/prism-core/tests/safe_input.rs`. Verified `cargo test -p prism-core --test safe_input` compiled cleanly and failed intentionally on all 7 planned assertions (`0 passed; 7 failed`, exit code `101`); captured evidence in gitignored `.gsd/tdd-evidence/01-04/task1-red.log`.
- **Task 1 GREEN (`93e77d0`):** Implemented `SafeInputController<I, C>` with private `InputDriver` ownership, shared `Arc<C>` clock, deduplicated LIFO `held_keys`/`held_buttons`, `Clock::sleep_interruptible` waits, `MAX_STRATEGY_STEP_MS` duration clamping, error-resilient `release_all_held`, and `impl Drop`. Verified 7/7 `safe_input` tests passed cleanly.
- **Task 2 RED (`75fa26f`):** Added compiling skeleton `crates/prism-core/src/engine.rs`, exported `engine` types from `crates/prism-core/src/lib.rs`, and authored all 7 `engine_runner_*` tests in `crates/prism-core/tests/engine_runner.rs`. Verified `cargo test -p prism-core --test engine_runner` compiled cleanly and failed intentionally on all 7 assertions (`0 passed; 7 failed`, exit code `101`); captured evidence in gitignored `.gsd/tdd-evidence/01-04/task2-red.log`.
- **Task 2 GREEN (`1025d14`):** Implemented `EngineRunner`, `EngineError`, `From<EngineError> for IpcError`, `EngineTickReport`, `select_gameplay_phase`, fail-closed `WindowManager` focus guard, `PLUGIN_API_VERSION` validation, and `StubGatherStrategy` intent dispatch. Verified 7/7 `engine_runner` tests passed and `cargo clippy -p prism-core --all-targets -- -D warnings` exited 0.
- **Task 3 REFACTOR (`20b76a5`):** Centralized pre-tick, window-guard focus-loss, and post-tick interruption handling into `EngineRunner::apply_interruption`, added 3 hardening tests (`engine_runner_drop_releases_held_keys_on_mid_tick_panic`, `engine_runner_non_gathering_phases_emit_zero_movement_keys`, `engine_runner_ipc_error_conversion_is_sanitized`), audited `crates/prism-core/src/*.rs` for zero forbidden calls/imports (`SOURCE_AUDIT_CLEAN`), and verified `cargo test -p prism-core` (17/17), pure-crate regression suite (38/38), `cargo test --workspace` (40/40), `cargo clippy --workspace --all-targets -- -D warnings` (0 warnings), and `cargo fmt --check` (clean).

## Exported `prism-core` API Surface

Ready for `01-06` (`ConfigStore`), `01-08` (`prism-sim-harness` + 12h chaos soak), and `01-09` (`src-tauri` `MacroSupervisor`):

- **Constants:** `DEFAULT_TAP_DURATION` (`40ms`), `BAG_FULL_THRESHOLD_PCT` (`95.0`), `DEFAULT_ACTIVE_FIELD` (`"default-field"`), `IDLE_PHASE_WAIT_MS` (`100`)
- **Structs:** `SafeInputController<I, C>`, `EngineRunner<I, C, S, W, V, G>`, `EngineTickReport`
- **Enums:** `StepOutcome` (`Completed`, `Interrupted(SignalState)`), `EngineError` (implementing `From<EngineError> for IpcError`)
- **Functions:** `select_gameplay_phase(&GameFacts, bool) -> GameplayPhase`

## Task Commits

Each TDD cycle was committed atomically:

1. **Task 1 (RED): Failing `SafeInputController` RAII & LIFO tests** - `8e0e7cf` (`test(01-04): add failing SafeInputController RAII and LIFO release tests`)
2. **Task 1 (GREEN): Implement `SafeInputController`** - `93e77d0` (`feat(01-04): implement SafeInputController with LIFO ledger and RAII Drop`)
3. **Task 2 (RED): Failing `EngineRunner` lifecycle, priority & focus-loss tests** - `75fa26f` (`test(01-04): add failing EngineRunner lifecycle, priority, and focus-loss tests`)
4. **Task 2 (GREEN): Implement `EngineRunner` FSM & telemetry** - `1025d14` (`feat(01-04): implement EngineRunner FSM, arbitrator, and sanitized telemetry`)
5. **Task 3 (REFACTOR): Deduplicate interruption handling & add unwind/sanitization tests** - `20b76a5` (`refactor(01-04): deduplicate EngineRunner interruption handling and add unwind/sanitization tests`)

## Files Created/Modified

- `crates/prism-core/Cargo.toml` — Pure core crate manifest inheriting workspace metadata and `[lints] workspace = true`, depending solely on `prism-ports`, `prism-protocol`, `prism-vision`, `prism-plugins-api`, `thiserror`, and `tracing`.
- `crates/prism-core/src/lib.rs` — Public crate root exporting `input` and `engine` modules plus all top-level core types and constants.
- `crates/prism-core/src/input.rs` — Single-writer RAII `SafeInputController<I, C>` with deduplicated LIFO key/mouse ledgers, `Clock::sleep_interruptible` waits, `MAX_STRATEGY_STEP_MS` clamping, error-resilient `release_all_held`, and `impl Drop`.
- `crates/prism-core/src/engine.rs` — Hierarchical Lifecycle/Gameplay `EngineRunner`, `select_gameplay_phase` priority arbitrator, fail-closed `WindowManager` focus guard, centralized `apply_interruption` handler, `EngineTickReport`, and sanitized `From<EngineError> for IpcError`.
- `crates/prism-core/tests/safe_input.rs` — 7 TDD tests verifying completion, pre-interrupted signal safety, multi-key LIFO deduplication, mid-hold `Stop`/`Pause`/`FocusLost`, `std::panic::catch_unwind` `Drop` cleanup, duration clamping, and transient `key_up` error resilience.
- `crates/prism-core/tests/engine_runner.rs` — 10 TDD tests verifying Lifecycle FSM transitions, plugin ABI version rejection, Gameplay priority ladder, `StubVisionPipeline` + `StubGatherStrategy` ticks, focus-loss/missing-window auto-pause, mid-tick signal interrupts, `MacroCommand` dispatch, mid-tick panic unwind, non-gathering zero-key safety, and `IpcError` sanitization.
- `Cargo.lock` — Updated deterministic Cargo lockfile resolving `tracing@0.1.45` and its transitive pure-Rust crates.

## Decisions Made

- **Infallible Emergency Stop (`EngineRunner::stop`):** Returned `EngineSnapshot` directly from `stop()` (and wrapped `Ok(self.stop())` inside `apply_command`) so emergency stop is statically guaranteed idempotent and never fails from any `LifecycleState`.
- **Non-Auto-Pause Focus Recovery:** When `config.auto_pause_on_focus_loss == false`, focus loss still fails closed (releases all held keys, emits zero input, logs `Warn`), and subsequent ticks re-check `WindowManager` to clear stale `SignalState::FocusLost` automatically once the Roblox window regains foreground focus.
- **Strategy Identifier Alignment Note:** `EngineRunner::snapshot().active_strategy_id` reports `self.strategy.id().to_owned()`, which returns `"stub.gather.v1"` for `prism_plugins_api::StubGatherStrategy` (defined in Plan `01-01`), whereas `prism_protocol::DEFAULT_GATHER_STRATEGY_ID` (Plan `01-03`) uses `"stub-gather-v1"`. Preserved both upstream crates untouched and asserted `"stub.gather.v1"` in `engine_runner_drives_stub_vision_and_stub_gather_strategy`; Plans `01-08` and `01-09` should treat `GatherStrategy::id()` as authoritative at runtime.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] Replaced `.unwrap()` in non-`#[test]` integration test helpers with poison-safe `unwrap_or_else` / `match`**
- **Found during:** Task 1 GREEN and Task 2 GREEN (`cargo clippy -p prism-core --all-targets -- -D warnings`)
- **Issue:** Workspace `clippy::unwrap_used = "deny"` paired with `clippy.toml` `allow-unwrap-in-tests = true` permits `.unwrap()` inside `#[test]` bodies, but rejects `.unwrap()` inside helper struct methods and builder functions in `tests/safe_input.rs` and `tests/engine_runner.rs`.
- **Fix:** Switched mutex locks in mock test drivers/clocks to `.unwrap_or_else(|p| p.into_inner())` (also making mock state poison-safe across `catch_unwind` tests) and replaced `.unwrap()` in `build_stub_runner` with explicit `match` + `panic!`.
- **Files modified:** `crates/prism-core/tests/safe_input.rs`, `crates/prism-core/tests/engine_runner.rs`
- **Verification:** `cargo clippy --workspace --all-targets -- -D warnings` exited 0 with zero warnings.
- **Committed in:** `93e77d0`, `1025d14`

**2. [Rule 1 - Bug] Aligned `engine_runner_drives_stub_vision_and_stub_gather_strategy` assertion with `StubGatherStrategy::id()` (`"stub.gather.v1"`)**
- **Found during:** Task 2 RED/GREEN
- **Issue:** Plan `01-04` Task 2 prose referenced `"stub-gather-v1"` while `crates/prism-plugins-api/src/lib.rs` (locked by Plan `01-01`) defines `StubGatherStrategy::id()` as `"stub.gather.v1"`.
- **Fix:** Kept `EngineRunner::snapshot()` returning `self.strategy.id().to_owned()` and asserted `"stub.gather.v1"` in `crates/prism-core/tests/engine_runner.rs` without modifying out-of-scope `prism-plugins-api` or `prism-protocol` crates.
- **Files modified:** `crates/prism-core/tests/engine_runner.rs`
- **Verification:** `cargo test --workspace` passed all 40 tests across all 6 crates.
- **Committed in:** `75fa26f`

**3. [Rule 2 - Missing Critical] Staged updated `Cargo.lock` alongside `crates/prism-core/Cargo.toml`**
- **Found during:** Task 1 RED (`cargo test -p prism-core --test safe_input`)
- **Issue:** Adding `crates/prism-core` resolved `tracing@0.1.45` in tracked `Cargo.lock`.
- **Fix:** Committed `Cargo.lock` in Task 1 RED (`8e0e7cf`) to keep lockfile resolution deterministic for dual-OS CI and `cargo-deny`.
- **Files modified:** `Cargo.lock`
- **Verification:** `git status --short` shows zero untracked or dirty Cargo files.
- **Committed in:** `8e0e7cf`

---

**Total deviations:** 3 auto-fixed (1 Clippy test-helper lint compliance, 1 upstream strategy ID alignment, 1 lockfile tracking consistency)
**Impact on plan:** All adjustments strictly preserve locked decisions (`D-01`, `D-06`, `D-08`, `D-10`, `D-12`, `FOUND-02`) with zero scope creep.

## Issues Encountered

None — all RED -> GREEN -> REFACTOR TDD cycles, panic-unwind Drop checks, and strict workspace Clippy checks succeeded cleanly.

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

- Wave 4 (`01-06` `ConfigStore` atomic TOML persistence under `%APPDATA%/PrismMacro/profiles/` & `portable.flag`) can immediately add `crates/prism-core/src/config.rs` and export it from `crates/prism-core/src/lib.rs`.
- Wave 5 (`01-08` `prism-sim-harness` + `prism-sim` CLI + 12-hour chaos soak) can plug `VirtualClock`, `RecordingInputDriver`, and `ScriptedWorldSim` directly into `SafeInputController` and `EngineRunner`.
- Wave 6 (`01-09` `src-tauri` `MacroSupervisor` & IPC commands) can wrap `EngineRunner` directly, dispatching `MacroCommand`, streaming `EngineSnapshot`/`LogEvent`, and converting `EngineError` into `IpcError` via `From`.

## Self-Check: PASSED

- Verified all 6 created files (`crates/prism-core/Cargo.toml`, `crates/prism-core/src/{lib.rs,input.rs,engine.rs}`, `crates/prism-core/tests/{safe_input.rs,engine_runner.rs}`) and updated `Cargo.lock` exist on disk.
- Verified all 5 atomic TDD commits exist in git history (`8e0e7cf`, `93e77d0`, `75fa26f`, `1025d14`, `20b76a5`) on branch `gsd/phase-01-workspace-foundation-external-safety-boundary-offline-test-h`, with every `feat(01-04):` commit descending from a `test(01-04):` RED commit.
- Verified `cargo test -p prism-core` (17/17 passed), `cargo test -p prism-ports -p prism-vision -p prism-plugins-api -p prism-protocol -p prism-core` (38/38 passed), `cargo test --workspace` (40/40 passed), `cargo clippy --workspace --all-targets -- -D warnings` (0 warnings), `cargo fmt --check` (clean), and `crates/prism-core/src/*.rs` static source audit (`SOURCE_AUDIT_CLEAN`) all exited 0.

---
*Phase: 01-workspace-foundation-external-safety-boundary-offline-test-h*
*Completed: 2026-12-30*
