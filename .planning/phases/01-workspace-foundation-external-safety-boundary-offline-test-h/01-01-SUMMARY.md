---
phase: 01-workspace-foundation-external-safety-boundary-offline-test-h
plan: "01"
subsystem: infra
tags: [rust, cargo-workspace, edition-2024, hexagonal-architecture, clippy, cargo-deny, ts-rs, win32-isolation, plugin-api]

# Dependency graph
requires: []
provides:
  - Root Hexagonal Cargo workspace (resolver = "3", Rust Edition 2024, MSRV 1.88, members = ["crates/*"]) with pinned [workspace.dependencies] and [workspace.lints.clippy]
  - Pure OS-agnostic prism-ports crate exporting all 6 Hexagonal OS port traits (ScreenCapture, InputDriver, WindowManager, Clock, HotkeyProvider, GameLauncher), FrameBuffer, LogicalKey, MouseButton, HotkeyConfig, HotkeyReceiver, SignalState, WaitOutcome, RunSignal, and typed error enums
  - Pure perception boundary crate prism-vision exporting GameFacts, VisionError, VisionPipeline, and StubVisionPipeline with zero Win32/UI/ML dependencies
  - Versioned v1 plugin seam crate prism-plugins-api exporting PLUGIN_API_VERSION = 1, MAX_STRATEGY_STEP_MS = 500, StrategyAction, ExtensionSignal, GatherStrategy, VisionExtension, and zero-allocation StubGatherStrategy without InputDriver access
  - Isolated Win32 adapter stub crate prism-platform-win32 implementing all 6 prism-ports traits safely offline with windows = "0.101.0" strictly under [target.'cfg(windows)'.dependencies]
  - Layer 2 Clippy guardrail (clippy.toml denying std::thread::sleep while permitting unwrap/expect in tests), Layer 3 cargo-deny v2 policy (deny.toml with wrappers = ["prism-platform-win32"]), ts-rs build env (.cargo/config.toml), LF normalization (.gitattributes), and data/ + tests/fixtures/ roots
affects:
  - 01-03-PLAN.md
  - 01-04-PLAN.md
  - 01-06-PLAN.md
  - 01-08-PLAN.md
  - 01-09-PLAN.md
  - 01-10-PLAN.md

# Actuals (#2632) & Plan Commit Ledger (#3968)
actuals:
  tokens: 28000
  basis: touched
  tasks: 3
  commits: 3
plan_head_before: 8170c2d2346eae815ecb8c5cbe7e072f50a52efa
plan_head_after: 10b82dee731a842da04078f7e046db7637fc97a6

# Tech tracking
tech-stack:
  added:
    - thiserror@2.0.27
    - windows@0.101.0
  patterns:
    - Hexagonal Cargo workspace with prism-* naming (D-01), members = ["crates/*"], Edition 2024, and root data/ + tests/fixtures/ layout (D-02)
    - Pure OS-agnostic port traits backed by lock-free AtomicU8 + Mutex/Condvar RunSignal with zero tokio or std::thread::sleep calls
    - Versioned plugin seam (PLUGIN_API_VERSION = 1) emitting bounded StrategyAction data intents (<= MAX_STRATEGY_STEP_MS = 500) with zero InputDriver or Win32 access (D-12)
    - Isolated Win32 adapter boundary scoping windows crate exclusively under [target.'cfg(windows)'.dependencies] in prism-platform-win32 and deny.toml wrappers (D-08)
    - 3-layer external safety guardrails (Layers 2 and 3 established via workspace Clippy lints + clippy.toml and cargo-deny v2 deny.toml; Layer 1 lands in Plan 01-10)

key-files:
  created:
    - Cargo.toml
    - Cargo.lock
    - .cargo/config.toml
    - clippy.toml
    - deny.toml
    - .gitattributes
    - data/.gitkeep
    - tests/fixtures/.gitkeep
    - crates/prism-ports/Cargo.toml
    - crates/prism-ports/src/lib.rs
    - crates/prism-vision/Cargo.toml
    - crates/prism-vision/src/lib.rs
    - crates/prism-plugins-api/Cargo.toml
    - crates/prism-plugins-api/src/lib.rs
    - crates/prism-platform-win32/Cargo.toml
    - crates/prism-platform-win32/src/lib.rs
  modified: []

key-decisions:
  - "Added [workspace.lints.cargo] unused_workspace_dependencies = \"allow\" in root Cargo.toml to keep Rust 1.101.0 builds warning-free while pre-pinning [workspace.dependencies] for Wave 2–6 crates (01-03 through 01-09)"
  - "Implemented RunSignal::set_state and wait_timeout with Mutex/Condvar poison recovery (unwrap_or_else(|p| p.into_inner())) so production code satisfies clippy::unwrap_used = \"deny\" and avoids lost wakeups without tokio or std::thread::sleep"
  - "Tracked Cargo.lock in git alongside workspace Cargo.toml changes so cargo-deny and dual-OS CI resolve deterministic crate versions"

patterns-established:
  - "Rust Verification Gate: cargo test --workspace && cargo clippy --workspace --all-targets -- -D warnings && cargo fmt --check runs completely offline in < 2s"
  - "Pure Crate Isolation: prism-ports, prism-vision, and prism-plugins-api depend only on thiserror and sibling pure crates, inheriting [lints] workspace = true"
  - "Win32 Adapter Isolation: Win32AdapterStub implements all 6 prism-ports traits safely offline without synthesizing OS input, linking windows::Win32::Foundation strictly under cfg(windows)"

requirements-completed:
  - FOUND-01
  - FOUND-02

coverage:
  - id: D1
    description: "Hexagonal Cargo workspace spine (prism-* crates, Edition 2024, pinned [workspace.dependencies], [workspace.lints.clippy]) and pure prism-ports crate with 6 OS port traits and AtomicU8/Condvar RunSignal"
    requirement: FOUND-02
    verification:
      - kind: unit
        ref: "crates/prism-ports/src/lib.rs#tests::run_signal_transitions_between_running_paused_stopped_and_focus_lost"
        status: pass
      - kind: unit
        ref: "crates/prism-ports/src/lib.rs#tests::run_signal_wait_timeout_completes_when_running_and_wakes_on_stop"
        status: pass
      - kind: unit
        ref: "crates/prism-ports/src/lib.rs#tests::hotkey_config_defaults_to_f1_f2_f3_and_receiver_delivers_actions"
        status: pass
    human_judgment: false
  - id: D2
    description: "Pure perception boundary (prism-vision) validating BGRA FrameBuffer dimensions/length and producing deterministic GameFacts with zero Win32/UI/ML dependencies"
    requirement: FOUND-01
    verification:
      - kind: unit
        ref: "crates/prism-vision/src/lib.rs#tests::stub_vision_pipeline_analyzes_valid_bgra_frame_end_to_end"
        status: pass
      - kind: unit
        ref: "crates/prism-vision/src/lib.rs#tests::stub_vision_pipeline_rejects_malformed_frames"
        status: pass
    human_judgment: false
  - id: D3
    description: "Versioned v1 plugin seam (prism-plugins-api) exporting GatherStrategy, VisionExtension, bounded StrategyAction (<= 500ms), and zero-allocation StubGatherStrategy without InputDriver access"
    requirement: FOUND-02
    verification:
      - kind: integration
        ref: "crates/prism-plugins-api/src/lib.rs#tests::perception_to_intent_chain_emits_bounded_deterministic_steps"
        status: pass
      - kind: unit
        ref: "crates/prism-plugins-api/src/lib.rs#tests::disconnected_or_dead_facts_yield_and_bounds_check_flags_excess_duration"
        status: pass
      - kind: unit
        ref: "crates/prism-plugins-api/src/lib.rs#tests::vision_extension_trait_defaults_to_plugin_api_v1"
        status: pass
    human_judgment: false
  - id: D4
    description: "Isolated Win32 adapter stub (prism-platform-win32) implementing all 6 prism-ports traits safely offline without synthesizing OS input while linking windows 0.101.0 under cfg(windows)"
    requirement: FOUND-01
    verification:
      - kind: unit
        ref: "crates/prism-platform-win32/src/lib.rs#tests::win32_stub_implements_all_six_ports_safely_offline"
        status: pass
      - kind: unit
        ref: "crates/prism-platform-win32/src/lib.rs#tests::win32_foundation_bindings_link_on_windows"
        status: pass
    human_judgment: false
  - id: D5
    description: "Layer 2 Clippy guardrail (clippy.toml denying std::thread::sleep, workspace unwrap_used = deny), Layer 3 cargo-deny v2 policy (deny.toml wrappers + banned hook/memory/injection/driver/ML crates), ts-rs env (.cargo/config.toml), LF .gitattributes, and asset/fixture roots"
    requirement: FOUND-01
    verification:
      - kind: other
        ref: "cargo clippy --workspace --all-targets -- -D warnings"
        status: pass
      - kind: other
        ref: "node guardrail-configs-verified (.cargo/config.toml, clippy.toml, deny.toml, .gitattributes, data/.gitkeep, tests/fixtures/.gitkeep)"
        status: pass
    human_judgment: false

# Metrics
duration: 4min
completed: 2026-12-30
status: complete
---

# Phase 01 Plan 01: Hexagonal Cargo Workspace, Pure Port/Vision/Plugin Crates & Safety Guardrails Summary

**Established the Rust Edition 2024 Hexagonal Cargo workspace spine (`prism-ports`, `prism-vision`, `prism-plugins-api`, `prism-platform-win32`), locked Layers 2–3 external safety guardrails (`clippy.toml`, `deny.toml`), configured `ts-rs` build environment and LF normalization, and verified all 10 offline unit/tracer tests with zero Clippy warnings.**

## Performance

- **Duration:** 4 min
- **Started:** 2026-12-30T19:54:17Z
- **Completed:** 2026-12-30T19:57:52Z
- **Tasks:** 3
- **Files modified:** 16

## Accomplishments

- Established the root Cargo workspace (`Cargo.toml`, `Cargo.lock`) with `resolver = "3"`, `members = ["crates/*"]`, Rust Edition 2024 (`rust-version = "1.88"`), `[workspace.lints.clippy]` (`unwrap_used = "deny"`, `disallowed_methods = "deny"`), and all pinned `[workspace.dependencies]` for Phase 1.
- Implemented `prism-ports` (all 6 pure Hexagonal OS port traits, value types, typed error enums, and `AtomicU8` + `Mutex`/`Condvar` `RunSignal`) and `prism-vision` (`GameFacts`, `VisionError`, `VisionPipeline`, `StubVisionPipeline`) with zero Win32, UI, tokio, or ML dependencies.
- Implemented the versioned v1 plugin seam in `prism-plugins-api` (`PLUGIN_API_VERSION = 1`, `MAX_STRATEGY_STEP_MS = 500`, `GatherStrategy`, `VisionExtension`, bounded `StrategyAction`, and zero-allocation `StubGatherStrategy`) returning pure data intents only without `InputDriver` access.
- Implemented `prism-platform-win32::Win32AdapterStub` fulfilling all 6 `prism-ports` traits safely offline while scoping `windows = "0.101.0"` strictly under `[target.'cfg(windows)'.dependencies]` and verifying `win32_foundation_ready()` on Windows.
- Locked Layer 2 Clippy enforcement (`clippy.toml` banning `std::thread::sleep` in production code), Layer 3 `cargo-deny` v2 policy (`deny.toml` banning hook/memory/injection/driver/ML crates and restricting `windows`/`xcap`/`windows-capture` to `wrappers = ["prism-platform-win32"]`), `ts-rs` export configuration (`.cargo/config.toml` with `TS_RS_LARGE_INT = "number"`), cross-OS LF normalization (`.gitattributes`), and `data/.gitkeep` + `tests/fixtures/.gitkeep`.

## Task Commits

Each task was committed atomically:

1. **Task 1: Wire end-to-end Hexagonal Cargo workspace spine, pure port traits (prism-ports), and perception boundary (prism-vision)** - `f7876e8` (`feat(01-01): establish Hexagonal Cargo workspace, prism-ports, and prism-vision`)
2. **Task 2: Implement versioned plugin seam (prism-plugins-api), isolated Win32 adapter stub (prism-platform-win32), and Clippy safety guardrail (clippy.toml)** - `0b325c9` (`feat(01-01): add prism-plugins-api v1 seam, prism-platform-win32 stub, and clippy.toml`)
3. **Task 3: Lock in Layer 3 cargo-deny v2 policy (deny.toml), ts-rs build env (.cargo/config.toml), LF normalization (.gitattributes), and asset/fixture directories** - `10b82de` (`chore(01-01): add deny.toml v2 policy, .cargo/config.toml, .gitattributes, and repo roots`)

## Files Created/Modified

- `Cargo.toml` — Root Cargo workspace (`resolver = "3"`, `members = ["crates/*"]`, Edition 2024, `[workspace.lints.clippy]`, `[workspace.lints.cargo]`, pinned `[workspace.dependencies]`).
- `Cargo.lock` — Deterministic Cargo lockfile covering `thiserror@2.0.27` and `windows@0.101.0` dependency graphs.
- `.cargo/config.toml` — Sets `TS_RS_EXPORT_DIR = { value = "src/types/generated", relative = true }` and `TS_RS_LARGE_INT = "number"`.
- `clippy.toml` — Layer 2 safety guardrail permitting `unwrap`/`expect` in tests while disallowing `std::thread::sleep` in production code.
- `deny.toml` — Layer 3 `cargo-deny` v2 policy with dual-OS `[graph]` targets, banned hook/memory/injection/driver/ML crates, `wrappers = ["prism-platform-win32"]` isolation, license allowlist, and source restrictions.
- `.gitattributes` — Cross-OS LF line-ending normalization (`eol=lf`) for `.rs`, `.ts`, `.tsx`, `.toml`, `.json`, `.yml`, `.yaml`.
- `data/.gitkeep`, `tests/fixtures/.gitkeep` — Canonical declarative game-data and offline verification corpus roots (D-02).
- `crates/prism-ports/Cargo.toml`, `crates/prism-ports/src/lib.rs` — 6 pure Hexagonal OS port traits, `FrameBuffer`, `LogicalKey`, `MouseButton`, `HotkeyConfig`, `HotkeyReceiver`, `SignalState`, `WaitOutcome`, `RunSignal`, and typed errors (3 unit tests).
- `crates/prism-vision/Cargo.toml`, `crates/prism-vision/src/lib.rs` — Pure perception boundary (`GameFacts`, `VisionError`, `VisionPipeline`, `StubVisionPipeline`; 2 unit/tracer tests).
- `crates/prism-plugins-api/Cargo.toml`, `crates/prism-plugins-api/src/lib.rs` — Versioned v1 plugin traits (`GatherStrategy`, `VisionExtension`), bounded `StrategyAction`, `ExtensionSignal`, and zero-allocation `StubGatherStrategy` (3 unit/integration tests).
- `crates/prism-platform-win32/Cargo.toml`, `crates/prism-platform-win32/src/lib.rs` — Isolated Win32 adapter stub implementing all 6 `prism-ports` traits safely offline plus `#[cfg(windows)] win32_foundation_ready()` (2 unit tests).

## Decisions Made

- **Cargo 1.101 Workspace Dependency Lint:** Added `[workspace.lints.cargo]` with `unused_workspace_dependencies = "allow"` so root `Cargo.toml` can keep all pinned Phase 1 `[workspace.dependencies]` ready for Wave 2–6 plans (`01-03` through `01-09`) with zero Cargo manifest warnings.
- **Poison-Safe `RunSignal` Synchronization:** Used `unwrap_or_else(|p| p.into_inner())` around `Mutex::lock` and `Condvar::wait_timeout` inside `prism-ports::RunSignal` so production code compiles cleanly under `clippy::unwrap_used = "deny"` and never panics on poisoned locks.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] Suppressed Cargo 1.101 default-on `cargo::unused_workspace_dependencies` manifest warnings in `Cargo.toml`**
- **Found during:** Task 1 (`cargo test -p prism-ports -p prism-vision`)
- **Issue:** Cargo 1.101.0 emits 23 `warning: unused workspace dependency ...` manifest warnings because root `Cargo.toml` pins workspace dependencies consumed by Wave 2–6 crates (`01-03` through `01-09`) that do not exist yet in Wave 1.
- **Fix:** Added `[workspace.lints.cargo]` with `unused_workspace_dependencies = "allow"` in root `Cargo.toml`, keeping all pinned workspace dependencies intact per Task 1 acceptance criteria while eliminating all manifest warnings.
- **Files modified:** `Cargo.toml`
- **Verification:** `cargo test --workspace && cargo clippy --workspace --all-targets -- -D warnings` exited 0 with zero warnings.
- **Committed in:** `f7876e8` (Task 1 commit)

**2. [Rule 2 - Missing Critical] Tracked `Cargo.lock` in repository commits**
- **Found during:** Task 1 and Task 2 (`cargo test`)
- **Issue:** `.gitignore` intentionally does not ignore `Cargo.lock` because Prism Macro is a desktop application workspace whose CI runs `cargo-deny` against deterministic locked versions.
- **Fix:** Staged and committed `Cargo.lock` alongside Task 1 (`thiserror`) and Task 2 (`windows`) manifest additions so git working tree remains clean and dependency resolution is deterministic.
- **Files modified:** `Cargo.lock`
- **Verification:** `git status --short` shows zero untracked Cargo files.
- **Committed in:** `f7876e8`, `0b325c9`

---

**Total deviations:** 2 auto-fixed (1 blocking Cargo 1.101 manifest lint warning, 1 workspace lockfile tracking consistency)
**Impact on plan:** Both adjustments strictly preserve all locked decisions (`D-01`, `D-02`, `D-04`, `D-06`, `D-08`, `D-12`) and leave zero scope creep.

## Issues Encountered

- Running the inline Node guardrail check under Windows PowerShell 5.1 required passing the script via a single-quoted PowerShell here-string piped into `node` (`@' ... '@ | node`) because PowerShell 5.1 strips embedded double quotes inside native command arguments. All 8 guardrail assertions passed (`guardrail-configs-verified`).

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

- Wave 2 (`01-03` `prism-protocol` shared IPC DTOs + `ts-rs` export into `src/types/generated/`) can immediately drop `crates/prism-protocol/` into `crates/*` and inherit `[workspace.dependencies]` (`serde`, `ts-rs`, `thiserror`), `[lints] workspace = true`, and `.cargo/config.toml` (`TS_RS_EXPORT_DIR`, `TS_RS_LARGE_INT = "number"`).
- Wave 3 (`01-04` `prism-core` `SafeInputController` & `EngineRunner`) and Wave 5 (`01-08` `prism-sim-harness`) can immediately depend on `prism-ports`, `prism-vision`, and `prism-plugins-api` via workspace dependencies.
- Zero frontend files were touched in this plan, preserving clean separation from Plan `01-02`.

## Self-Check: PASSED

- Verified all 15 plan-specified files plus `Cargo.lock` exist on disk (`Cargo.toml`, `Cargo.lock`, `.cargo/config.toml`, `clippy.toml`, `deny.toml`, `.gitattributes`, `data/.gitkeep`, `tests/fixtures/.gitkeep`, and all 4 crates under `crates/prism-{ports,vision,plugins-api,platform-win32}/`).
- Verified all 3 task commits exist in git history (`f7876e8`, `0b325c9`, `10b82de`) on branch `gsd/phase-01-workspace-foundation-external-safety-boundary-offline-test-h`.
- Verified `cargo test --workspace` (10/10 tests passed offline), `cargo clippy --workspace --all-targets -- -D warnings` (0 warnings), `cargo fmt --check` (clean), and Node guardrail config check (`guardrail-configs-verified`) all exited 0.

---
*Phase: 01-workspace-foundation-external-safety-boundary-offline-test-h*
*Completed: 2026-12-30*
