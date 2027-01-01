---
phase: 01-workspace-foundation-external-safety-boundary-offline-test-h
plan: "08"
subsystem: sim-harness
tags: [rust, prism-sim-harness, virtual-clock, recording-input-driver, insta, snapshots, cli, chacha8rng, chaos-soak, sha256, tdd]

# Dependency graph
requires:
  - phase: 01-workspace-foundation-external-safety-boundary-offline-test-h
    provides: Pure OS-agnostic prism-core SafeInputController & EngineRunner (01-04) and atomic TOML ConfigStore & validate_profile_name (01-06)
provides:
  - Pure OS-agnostic prism-sim-harness crate inheriting [workspace.lints.clippy] (unwrap_used = deny, disallowed_methods = deny) with explicit [[bin]] name = "prism-sim", workspace-pinned deps, insta + cargo_metadata dev-deps (ready for Plan 01-10), and zero Win32, Tauri UI, tokio, or ML/AI direct dependencies
  - Fault-injecting VirtualClock (sorted Stop, Pause, FocusLost, SimulatedPanic mid-hold triggers), panic-safe shared-handle RecordingInputDriver / RecorderHandle with canonical (virtualMs, action) JSON traces and O(1)-memory streaming SHA-256 hashing, SyntheticCapture, MockWindowManager / MockWindowHandle, and DryRunBundle / build_dry_run_runner / build_dry_run_runner_with_retention (reused by Plan 01-09 src-tauri --dry-run)
  - 4 committed insta golden JSON trace snapshots (quick_gather, pause_resume, focus_loss, mid_hold_stop) passing plain cargo test deterministically with zero snapshot mutation
  - Hardened clap-derived prism-sim CLI binary enforcing --profile allowlist validation via prism_core::ConfigStore, non-traversal/non-symlink atomic --output writes via NamedTempFile::new_in + sync_all + persist, and strict --duration-ms / --max-ticks upper bounds
  - Seeded ChaCha8Rng 12-hour (43_200_000 ms) chaos soak engine (run_chaos_soak) exercising StubGatherStrategy across mid-hold Stop, Pause/Resume, FocusLost (+ unfocused tick zero-leak check), and caught SimulatedPanic RAII Drop unwinds with 0 stuck keys and bit-exact cross-run SHA-256 reproducibility
  - 15 offline TDD tests across src/lib.rs (5), src/bin/prism_sim.rs (3), tests/trace_snapshots.rs (4), and tests/soak_12h.rs (3)
affects:
  - 01-09-PLAN.md
  - 01-10-PLAN.md

# Actuals (#2632) & Plan Commit Ledger (#3968)
actuals:
  tokens: 34000
  basis: touched
  tasks: 3
  commits: 7
plan_head_before: e94fc58876fbeeea9aa438c5a33ce52802d72e6c
plan_head_after: bb016df73aea87d417106e2bb5512ae1840df040

# Tech tracking
tech-stack:
  added:
    - clap@4.6.10
    - rand@0.10.5
    - rand_chacha@0.10.1
    - sha2@0.11.3
    - insta@1.49.0
    - cargo_metadata@0.23.1
  patterns:
    - Owned-runner move into std::panic::catch_unwind(AssertUnwindSafe(move || ...)) during chaos soak so SimulatedPanic genuinely invokes SafeInputController::drop() during stack unwind before post-panic RecorderHandle verification
    - Streaming Sha256 digest updated on every recorded input event inside RecordingInputDriver (O(1) memory for 12-hour 384k-event soaks) sharing identical canonical encoding with compute_trace_sha256(&[RecordedInputEvent])
    - Deterministic Fisher-Yates shuffled 4-fault bag driven exclusively by seeded ChaCha8Rng::seed_from_u64(seed) guaranteeing balanced coverage of Stop, Pause, FocusLost, and SimulatedPanic with PRNG seed logged on every assertion/invariant failure
    - Hardened CLI output path validation rejecting ParentDir ('..'), directories, and target/parent symlinks before same-directory NamedTempFile + sync_all + persist atomic write

key-files:
  created:
    - crates/prism-sim-harness/Cargo.toml
    - crates/prism-sim-harness/src/lib.rs
    - crates/prism-sim-harness/src/bin/prism_sim.rs
    - crates/prism-sim-harness/tests/trace_snapshots.rs
    - crates/prism-sim-harness/tests/soak_12h.rs
    - crates/prism-sim-harness/tests/snapshots/trace_snapshots__quick_gather.snap
    - crates/prism-sim-harness/tests/snapshots/trace_snapshots__pause_resume.snap
    - crates/prism-sim-harness/tests/snapshots/trace_snapshots__focus_loss.snap
    - crates/prism-sim-harness/tests/snapshots/trace_snapshots__mid_hold_stop.snap
  modified:
    - Cargo.lock

key-decisions:
  - "Used compare_exchange_weak loop in VirtualClock::advance_ms instead of AtomicU64::fetch_update (deprecated in rustc 1.100) or try_update (unavailable on MSRV 1.88) to maintain zero Clippy warnings and full MSRV 1.88 compatibility"
  - "Moved DryRunEngine by value into std::panic::catch_unwind inside run_chaos_soak and returned (runner, result) on Ok, proving real RAII SafeInputController::drop() LIFO key release occurs during every SimulatedPanic unwind before RecorderHandle::held_count() == 0 is asserted"
  - "Encoded RecordedAction with #[serde(tag = \"kind\", rename_all = \"camelCase\", rename_all_fields = \"camelCase\")] and integer milli-unit quantization (x_milli/y_milli) for normalized mouse moves so JSON traces and SHA-256 digests remain bit-exact across Windows MSVC and Ubuntu GNU"
  - "Forwarded --max-ticks on prism-sim CLI directly into SoakConfig when --scenario chaos-soak is selected while keeping run_named_scenario's 4-parameter library signature clean and backward-compatible"

patterns-established:
  - "DryRunBundle Factory Contract (D-09): build_dry_run_runner and build_dry_run_runner_with_retention wire VirtualClock, RecordingInputDriver, SyntheticCapture, MockWindowManager, StubVisionPipeline, and StubGatherStrategy into EngineRunner cleanly for both offline tests and Plan 01-09 src-tauri --dry-run"
  - "Two-Tier Trace Verification (D-11): short deterministic scenarios (quick-gather, pause-resume, focus-loss, mid-hold-stop) lock full canonical (virtualMs, action) JSON timelines with committed insta snapshots; 12-hour soaks verify streaming SHA-256 parity, zero stuck keys, and bounded fault/tick invariants in < 1s"
  - "Poison-Safe Lock & Zero-Unwrap Discipline (D-06): all simulator mutexes lock via .unwrap_or_else(|p| p.into_inner()) and drop guards prior to injecting SimulatedPanic so clippy::unwrap_used = deny passes with zero warnings"

requirements-completed:
  - FOUND-02

coverage:
  - id: D1
    description: "Pure OS-agnostic prism-sim-harness manifest inheriting [workspace.lints.clippy] (unwrap_used = deny, disallowed_methods = deny), declaring [[bin]] name = \"prism-sim\" and insta + cargo_metadata dev-deps with zero Win32, Tauri UI, tokio, or ML/AI dependencies"
    requirement: FOUND-02
    verification:
      - kind: other
        ref: "cargo clippy --workspace --all-targets -- -D warnings && cargo fmt --check"
        status: pass
      - kind: other
        ref: "source audit crates/prism-sim-harness/src/{lib.rs,bin/prism_sim.rs} (zero unwrap/expect/unsafe/std::thread::sleep/windows/tauri/tokio)"
        status: pass
    human_judgment: false
  - id: D2
    description: "Fault-injecting VirtualClock, shared-handle RecordingInputDriver/RecorderHandle with panic-unwind verification and streaming/retained SHA-256 parity, SyntheticCapture, MockWindowManager, DryRunBundle/build_dry_run_runner, and deterministic named scenarios"
    requirement: FOUND-02
    verification:
      - kind: unit
        ref: "crates/prism-sim-harness/src/lib.rs#tests::virtual_clock_advances_and_fires_sorted_mid_hold_faults"
        status: pass
      - kind: unit
        ref: "crates/prism-sim-harness/src/lib.rs#tests::recording_input_driver_handle_verifies_zero_held_keys_after_caught_panic"
        status: pass
      - kind: unit
        ref: "crates/prism-sim-harness/src/lib.rs#tests::streaming_and_retained_recorder_produce_identical_sha256"
        status: pass
      - kind: integration
        ref: "crates/prism-sim-harness/src/lib.rs#tests::build_dry_run_runner_executes_stub_gather_strategy_and_honors_focus_toggle"
        status: pass
      - kind: integration
        ref: "crates/prism-sim-harness/src/lib.rs#tests::named_scenarios_complete_deterministically_with_zero_stuck_keys"
        status: pass
    human_judgment: false
  - id: D3
    description: "Committed insta golden JSON trace snapshots locking quick-gather, pause-resume, focus-loss, and mid-hold-stop canonical timelines passing plain cargo test without mutating snapshots"
    requirement: FOUND-02
    verification:
      - kind: integration
        ref: "crates/prism-sim-harness/tests/trace_snapshots.rs#snapshot_quick_gather_trace"
        status: pass
      - kind: integration
        ref: "crates/prism-sim-harness/tests/trace_snapshots.rs#snapshot_pause_resume_trace"
        status: pass
      - kind: integration
        ref: "crates/prism-sim-harness/tests/trace_snapshots.rs#snapshot_focus_loss_trace"
        status: pass
      - kind: integration
        ref: "crates/prism-sim-harness/tests/trace_snapshots.rs#snapshot_mid_hold_stop_trace"
        status: pass
    human_judgment: false
  - id: D4
    description: "Hardened prism-sim CLI binary validating --profile via ConfigStore, rejecting ParentDir/symlink --output targets with atomic NamedTempFile writes, enforcing --duration-ms and --max-ticks bounds, and emitting canonical JSON timelines"
    requirement: FOUND-02
    verification:
      - kind: unit
        ref: "crates/prism-sim-harness/src/bin/prism_sim.rs#tests::prism_sim_cli_rejects_traversal_output_and_invalid_profile_and_bounds"
        status: pass
      - kind: unit
        ref: "crates/prism-sim-harness/src/bin/prism_sim.rs#tests::prism_sim_cli_rejects_symlink_output_and_loads_validated_profile"
        status: pass
      - kind: unit
        ref: "crates/prism-sim-harness/src/bin/prism_sim.rs#tests::prism_sim_cli_chaos_soak_honors_max_ticks_and_duration_ms"
        status: pass
      - kind: e2e
        ref: "cargo run -p prism-sim-harness --bin prism-sim -- --scenario quick-gather && cargo run -p prism-sim-harness --bin prism-sim -- --scenario chaos-soak --duration-ms 43200000"
        status: pass
    human_judgment: false
  - id: D5
    description: "Seeded ChaCha8Rng 12-hour (43_200_000 ms) virtual-clock chaos soak exercising StubGatherStrategy across Stop, Pause/Resume, FocusLost, and caught SimulatedPanic unwinds with 0 stuck keys and bit-exact SHA-256 determinism"
    requirement: FOUND-02
    verification:
      - kind: integration
        ref: "crates/prism-sim-harness/tests/soak_12h.rs#soak_12h_full_chaos_matrix_zero_stuck_keys"
        status: pass
      - kind: integration
        ref: "crates/prism-sim-harness/tests/soak_12h.rs#soak_same_seed_produces_bit_exact_trace_sha256_and_counts"
        status: pass
      - kind: integration
        ref: "crates/prism-sim-harness/tests/soak_12h.rs#soak_rejects_excessive_duration_and_cli_chaos_soak_smoke"
        status: pass
      - kind: integration
        ref: "cargo test -p prism-protocol -p prism-ports -p prism-plugins-api -p prism-vision -p prism-core -p prism-sim-harness && cargo test --workspace"
        status: pass
    human_judgment: false

# Metrics
duration: 9min
completed: 2026-12-31
status: complete
---

# Phase 01 Plan 08: Pure `prism-sim-harness`, `insta` Trace Snapshots, `prism-sim` CLI & 12-Hour Chaos Soak Summary

**Implemented the pure OS-agnostic `prism-sim-harness` crate delivering the fault-injecting `VirtualClock`, panic-safe `RecordingInputDriver`/`RecorderHandle`, `DryRunBundle` factory, 4 committed `insta` golden JSON trace snapshots, hardened `prism-sim` CLI binary, and seeded `ChaCha8Rng` 12-hour (`43_200_000 ms`) chaos soak passing all 15 harness tests (70/70 workspace tests) and strict Clippy lints in `< 1s` with zero stuck keys.**

## Performance

- **Duration:** 9 min
- **Started:** 2026-12-31T00:09:28Z
- **Completed:** 2026-12-31T00:18:30Z
- **Tasks:** 3
- **Files modified:** 10 (9 created, 1 modified)

## TDD Execution Audit (RED -> GREEN -> REFACTOR)

- **Task 1 RED (`a0b1bd7`):** Created `crates/prism-sim-harness/Cargo.toml`, placeholder `src/bin/prism_sim.rs`, compiling stubs in `src/lib.rs`, and 5 unit tests covering sorted mid-hold faults, post-panic `catch_unwind` `RecorderHandle` inspection, streaming vs retained SHA-256 parity, `DryRunBundle` focus-toggle safety, and deterministic named scenarios. Verified `cargo test -p prism-sim-harness --lib` compiled cleanly and failed intentionally on all 5 planned assertions (`0 passed; 5 failed`, exit code `101`); logged evidence to gitignored `.gsd/tdd-evidence/01-08/task1-red.log`.
- **Task 1 GREEN (`b26a5ad`):** Implemented `VirtualClock` (`compare_exchange_weak` `advance_ms`, sorted fault queue, lock-dropped `SimulatedPanic`), `RecordingInputDriver`/`RecorderHandle` with canonical `(virtualMs, action)` JSON and streaming `Sha256`, `SyntheticCapture`, `MockWindowManager`, `DryRunBundle`/`build_dry_run_runner`/`build_dry_run_runner_with_retention`, and the 4 short named scenarios (`quick-gather`, `pause-resume`, `focus-loss`, `mid-hold-stop`). Verified 5/5 lib tests passed.
- **Task 2 RED (`cac2e77`):** Authored `tests/trace_snapshots.rs` (4 `insta::assert_json_snapshot!` tests without `.snap` files) and stubbed `CliArgs` + CLI validation tests in `src/bin/prism_sim.rs`. Verified `trace_snapshots` (`0 passed; 4 failed`, exit code `101`) and `prism-sim` (`0 passed; 2 failed`, exit code `101`) failed intentionally on planned assertions; logged evidence to gitignored `.gsd/tdd-evidence/01-08/task2-red-*.log`.
- **Task 2 GREEN (`a6f38ea`):** Generated and inspected all 4 golden `.snap` files (`trace_snapshots__quick_gather.snap`, `trace_snapshots__pause_resume.snap`, `trace_snapshots__focus_loss.snap`, `trace_snapshots__mid_hold_stop.snap`) with zero `.snap.new` leftovers, verified plain `cargo test -p prism-sim-harness --test trace_snapshots` passed 4/4 without `INSTA_UPDATE`, implemented hardened `prism-sim` CLI (non-traversal/non-symlink atomic `--output`, `prism_core::validate_profile_name` + `ConfigStore` loading, `--duration-ms`/`--max-ticks` bounds), and smoke-verified `cargo run -p prism-sim-harness --bin prism-sim -- --scenario quick-gather`.
- **Task 3 RED (`6391a3c`):** Authored `tests/soak_12h.rs` covering the full 12-hour (`43_200_000 ms`) chaos matrix, 2-hour cross-run bit-exact SHA-256 determinism, and duration/tick bounds + `chaos-soak` named scenario smoke. Verified `cargo test -p prism-sim-harness --test soak_12h` failed intentionally on all 3 tests (`0 passed; 3 failed`, exit code `101`); logged evidence to gitignored `.gsd/tdd-evidence/01-08/task3-red.log`.
- **Task 3 GREEN (`163940a`):** Implemented `run_chaos_soak` using seeded `ChaCha8Rng` with Fisher-Yates balanced 4-fault shuffling (`Stop`, `Pause`, `FocusLost`, `SimulatedPanic`), owned-runner move into `std::panic::catch_unwind` proving real `SafeInputController::drop()` cleanup on every panic unwind, unfocused-tick zero-leak verification, and `SimScenario::ChaosSoak` integration. Verified 3/3 soak tests passed in `0.74s` with zero warnings.
- **Task 3 REFACTOR (`bb016df`):** Deduplicated runner wiring via `build_runner_from_parts`, wired CLI `--max-ticks` into `SoakConfig` for `chaos-soak` with unit test coverage, ran `cargo fmt`, audited production sources (`SOURCE_AUDIT_CLEAN`), and verified `cargo test -p prism-sim-harness` (15/15), 6-crate pure/sim suite (68/68), `cargo test --workspace` (70/70), `cargo clippy --workspace --all-targets -- -D warnings` (0 warnings), and `cargo fmt --check` (clean).

## 12-Hour Chaos Soak & Golden Snapshot Verification Metrics

- **12-Hour Default Seed Soak (`seed = 0x5052_4953_4D5F_3132` / `5787769093253706034`):**
  - `finalVirtualMs`: `43,200,160 ms` (target `43,200,000 ms`)
  - `tickCount`: `239,945` (bounded `<= 1,000,000`)
  - `totalEvents`: `384,068`
  - `finalHeldKeys`: `0` (`stuck_key_violations == 0`, `peakHeldKeys == 1`)
  - `traceSha256`: `ceaf8b22849aff18128ac0458540d7426b5d3151b31a102467b135920c045db3`
  - Debug-build runtime for full `soak_12h` suite (12h soak + 3x2h determinism + bounds): **`0.64s–0.74s`** (well within the 20s Nyquist budget)
- **Committed Golden Snapshots (`crates/prism-sim-harness/tests/snapshots/`):**
  - `trace_snapshots__quick_gather.snap` — `1800ms`, 10 ticks, 16 events, `finalHeldKeys: 0`, `sha256: 9686864589831575e740cb25032ec957579d8a23036b1055f145d5e01bc591bb`
  - `trace_snapshots__pause_resume.snap` — `1050ms`, mid-hold Pause releases `D` at `300ms`, resumes `S` at `550ms`, `finalHeldKeys: 0`, `sha256: cb156cee25a3aa261a48ad72779736d2594aaeb2e45ce07ac733175eab0ae8a7`
  - `trace_snapshots__focus_loss.snap` — `800ms`, mid-hold FocusLost releases `S` at `500ms`, zero leaked events while unfocused, `finalHeldKeys: 0`, `sha256: a452987e2275a3093979f129064c40a78f7bcdba88baa5e0910e83c2bee01a17`
  - `trace_snapshots__mid_hold_stop.snap` — `120ms`, mid-hold Stop releases `W` at `120ms`, `finalLifecycle: Idle`, `finalHeldKeys: 0`, `sha256: d74f7f22b3ee70b06de3b92e6a89ac80c636be10980a25f2abae5259184e74ff`

## Exported `prism-sim-harness` API Surface

Ready for Plan `01-09` (`src-tauri --dry-run` `MacroSupervisor`) and Plan `01-10` (`tests/safety_boundaries.rs` using pre-wired `cargo_metadata` dev-dependency):

- **Constants:** `SOAK_12H_DURATION_MS` (`43_200_000`), `DEFAULT_SOAK_SEED` (`0x5052_4953_4D5F_3132`), `MAX_SIM_DURATION_MS` (`86_400_000`), `MAX_SIM_TICKS` (`1_000_000`), `DEFAULT_SYNTHETIC_WIDTH` (`4`), `DEFAULT_SYNTHETIC_HEIGHT` (`4`)
- **Type Alias:** `DryRunEngine`
- **Structs:** `ScheduledFault`, `VirtualClock`, `RecordedInputEvent`, `RecorderHandle`, `RecordingInputDriver`, `SyntheticCapture`, `MockWindowHandle`, `MockWindowManager`, `DryRunBundle`, `ScenarioReport`, `FaultCounts`, `SoakConfig`, `SoakReport`
- **Enums:** `FaultKind`, `RecordedAction`, `SimScenario`, `SimError`
- **Functions:** `logical_key_name`, `mouse_button_name`, `compute_trace_sha256`, `build_dry_run_runner`, `build_dry_run_runner_with_retention`, `run_named_scenario`, `run_chaos_soak`

## Task Commits

Each TDD cycle was committed atomically:

1. **Task 1 (RED): Failing `VirtualClock` & `RecorderHandle` tests** - `a0b1bd7` (`test(01-08): add failing prism-sim-harness VirtualClock and RecorderHandle tests`)
2. **Task 1 (GREEN): Implement core simulator adapters & named scenarios** - `b26a5ad` (`feat(01-08): implement VirtualClock, RecordingInputDriver, DryRunBundle, and named scenarios`)
3. **Task 2 (RED): Failing `insta` golden snapshots & CLI validation tests** - `cac2e77` (`test(01-08): add failing insta golden trace snapshot and prism-sim CLI tests`)
4. **Task 2 (GREEN): Commit golden snapshots & implement `prism-sim` CLI** - `a6f38ea` (`feat(01-08): commit insta golden trace snapshots and implement prism-sim CLI`)
5. **Task 3 (RED): Failing 12-hour `ChaCha8Rng` chaos soak tests** - `6391a3c` (`test(01-08): add failing 12-hour ChaCha8Rng chaos soak tests`)
6. **Task 3 (GREEN): Implement seeded 12-hour chaos soak engine** - `163940a` (`feat(01-08): implement seeded 12-hour ChaCha8Rng chaos soak engine`)
7. **Task 3 (REFACTOR): Deduplicate runner construction, wire CLI `--max-ticks` & verify lints** - `bb016df` (`refactor(01-08): deduplicate runner construction, wire CLI max-ticks, and verify lints`)

## Files Created/Modified

- `crates/prism-sim-harness/Cargo.toml` — Pure OS-agnostic simulator manifest (`[[bin]] name = "prism-sim"`, workspace-pinned deps, `insta` + `cargo_metadata` dev-deps, `[lints] workspace = true`).
- `crates/prism-sim-harness/src/lib.rs` — Fault-injecting `VirtualClock`, shared-handle `RecordingInputDriver`/`RecorderHandle`, streaming `Sha256`, `SyntheticCapture`, `MockWindowManager`/`MockWindowHandle`, `DryRunBundle`, `run_named_scenario`, `run_chaos_soak`, and 5 library unit tests.
- `crates/prism-sim-harness/src/bin/prism_sim.rs` — Hardened `clap`-derived `prism-sim` CLI with `ConfigStore` profile loading, non-traversal/non-symlink atomic `--output` persistence, `--duration-ms`/`--max-ticks` bounds, and 3 CLI tests.
- `crates/prism-sim-harness/tests/trace_snapshots.rs` — 4 `insta` golden JSON snapshot tests.
- `crates/prism-sim-harness/tests/snapshots/trace_snapshots__{quick_gather,pause_resume,focus_loss,mid_hold_stop}.snap` — 4 committed golden JSON trace snapshots.
- `crates/prism-sim-harness/tests/soak_12h.rs` — 3 seeded `ChaCha8Rng` 12-hour chaos soak, determinism, and bounds tests.
- `Cargo.lock` — Updated deterministic Cargo lockfile resolving `clap`, `rand`, `rand_chacha`, `sha2`, `insta`, and `cargo_metadata`.

## Decisions Made

- **MSRV-Safe Atomic Advance:** Replaced `AtomicU64::fetch_update` (deprecated in rustc `1.100`) with an explicit `compare_exchange_weak` loop in `VirtualClock::advance_ms`, achieving zero Clippy warnings on Rust `1.100.1` while maintaining full MSRV `1.88` compatibility.
- **True RAII Panic-Unwind Verification in Chaos Soak:** Moved `DryRunEngine` by value into `std::panic::catch_unwind` on every soak tick so every injected `SimulatedPanic` drops `EngineRunner` and executes `SafeInputController::drop()` during the stack unwind itself before `RecorderHandle::held_count() == 0` is verified.
- **Deterministic Canonical Hashing:** Quantized normalized mouse moves to milli-units (`x_milli`, `y_milli`) and applied identical length-prefixed binary encoding in both `compute_trace_sha256` and streaming `RecordingInputDriver`, guaranteeing cross-OS (`x86_64-pc-windows-msvc` / `x86_64-unknown-linux-gnu`) bit-exact SHA-256 hashes.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] Replaced deprecated `AtomicU64::fetch_update` with `compare_exchange_weak`**
- **Found during:** Task 1 GREEN (`cargo clippy -p prism-sim-harness --all-targets -- -D warnings`)
- **Issue:** Rust `1.100.1` deprecates `AtomicU64::fetch_update` in favor of `try_update`, which failed `-D warnings`; meanwhile `try_update` is newer than our `rust-version = "1.88"` MSRV.
- **Fix:** Implemented `VirtualClock::advance_ms` with a standard `compare_exchange_weak` CAS loop compatible across all Rust versions with zero warnings.
- **Files modified:** `crates/prism-sim-harness/src/lib.rs`
- **Verification:** `cargo clippy --workspace --all-targets -- -D warnings` passed with 0 warnings.
- **Committed in:** `b26a5ad`

**2. [Rule 2 - Missing Critical] Staged updated `Cargo.lock` alongside `crates/prism-sim-harness/Cargo.toml`**
- **Found during:** Task 1 RED (`cargo test -p prism-sim-harness --lib`)
- **Issue:** Adding `prism-sim-harness` dependencies resolved 38 crates in tracked `Cargo.lock`.
- **Fix:** Staged and committed `Cargo.lock` in Task 1 RED (`a0b1bd7`) to keep lockfile resolution deterministic for dual-OS CI and `cargo-deny`.
- **Files modified:** `Cargo.lock`
- **Verification:** `git status --short` shows zero dirty Cargo files.
- **Committed in:** `a0b1bd7`

**3. [Rule 1 - Bug] Moved `DryRunEngine` by value into `catch_unwind` in `run_chaos_soak`**
- **Found during:** Task 3 GREEN design review
- **Issue:** Borrowing `&mut runner` inside `catch_unwind(|| runner.tick())` would not drop `SafeInputController` until after the catch block, failing to test real unwind-time `Drop` cleanup on `SimulatedPanic`.
- **Fix:** Moved `runner` into `catch_unwind(AssertUnwindSafe(move || { let res = runner.tick(); (runner, res) }))`, ensuring `SafeInputController::drop()` releases all held keys during stack unwinding itself.
- **Files modified:** `crates/prism-sim-harness/src/lib.rs`
- **Verification:** `soak_12h_full_chaos_matrix_zero_stuck_keys` exercised ~90 caught `SimulatedPanic` unwinds across 12 virtual hours with `0` stuck keys.
- **Committed in:** `163940a`

---

**Total deviations:** 3 auto-fixed (1 rustc 1.100 deprecation/MSRV fix, 1 lockfile tracking consistency, 1 unwind Drop ownership correctness)
**Impact on plan:** Zero scope creep; strengthens RAII unwind testing and cross-toolchain compatibility while strictly preserving locked decisions (`D-01`, `D-06`, `D-08`, `D-09`, `D-10`, `D-11`, `D-12`, `FOUND-02`).

## Issues Encountered

None — all 3 TDD cycles, golden snapshot checks, CLI smoke runs, 12-hour soak, and strict workspace Clippy checks succeeded cleanly.

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

- Wave 6 (`01-09` `src-tauri` desktop host & `MacroSupervisor`) can directly import `prism_sim_harness::build_dry_run_runner_with_retention` and `DryRunBundle` to power `--dry-run` mode cleanly.
- Wave 6 (`01-10` 3-layer external safety boundary & dual-OS CI) can immediately add `crates/prism-sim-harness/tests/safety_boundaries.rs` using the already-wired `cargo_metadata` dev-dependency in `crates/prism-sim-harness/Cargo.toml`.

## Self-Check: PASSED

- Verified all 9 created files (`crates/prism-sim-harness/Cargo.toml`, `src/lib.rs`, `src/bin/prism_sim.rs`, `tests/trace_snapshots.rs`, `tests/soak_12h.rs`, and all 4 golden `.snap` files) plus updated `Cargo.lock` exist on disk with zero `.snap.new` leftovers.
- Verified all 7 atomic TDD commits exist in git history (`a0b1bd7`, `b26a5ad`, `cac2e77`, `a6f38ea`, `6391a3c`, `163940a`, `bb016df`) on branch `gsd/phase-01-workspace-foundation-external-safety-boundary-offline-test-h`, with every `feat(01-08):` commit descending from a `test(01-08):` RED commit.
- Verified `cargo test -p prism-sim-harness` (15/15 passed), 6-crate pure/sim suite (68/68 passed), `cargo test --workspace` (70/70 passed), `cargo clippy --workspace --all-targets -- -D warnings` (0 warnings), `cargo fmt --check` (clean), `prism-sim` CLI smoke runs (`quick-gather`, `chaos-soak --duration-ms 10000`, `chaos-soak --duration-ms 43200000`), and static source audit (`SOURCE_AUDIT_CLEAN`) all exited 0.

---
*Phase: 01-workspace-foundation-external-safety-boundary-offline-test-h*
*Completed: 2026-12-31*
