---
phase: 01-workspace-foundation-external-safety-boundary-offline-test-h
plan: "03"
subsystem: protocol
tags: [rust, ts-rs, serde, toml, ipc-contract, typescript, drift-guard, tdd]

# Dependency graph
requires:
  - phase: 01-workspace-foundation-external-safety-boundary-offline-test-h
    provides: Root Hexagonal Cargo workspace, [workspace.dependencies], [workspace.lints.clippy], .cargo/config.toml (TS_RS_LARGE_INT = "number"), and .gitattributes (01-01)
provides:
  - Pure OS-agnostic prism-protocol crate exporting all 10 shared IPC DTOs (LifecycleState, GameplayPhase, RunMode, EngineSnapshot, IpcErrorCode, IpcError, LogLevel, LogEvent, AppConfig, MacroCommand) with zero Win32, Tauri UI, or ML/AI dependencies
  - Locked protocol channel and limit constants (EVENT_SNAPSHOT = "prism://snapshot", EVENT_LOG = "prism://log", MAX_SNAPSHOT_HZ = 10, SNAPSHOT_MIN_INTERVAL_MS = 100, MAX_LOG_ENTRIES = 500, CURRENT_CONFIG_SCHEMA_VERSION = 1, DEFAULT_PROFILE_NAME = "default", DEFAULT_GATHER_STRATEGY_ID = "stub-gather-v1", GENERATED_TS_FILENAMES)
  - Programmatic ts-rs export_all_ts_bindings(&Path) and normalize_line_endings(&str) helpers reading TS_RS_LARGE_INT = "number" from .cargo/config.toml without auto-writing during plain cargo test
  - All 10 committed LF-normalized TypeScript DTO bindings under src/types/generated/ with zero bigint types so headless React/Vitest development and CI run without a Rust toolchain
  - CRLF-normalized ts_bindings_are_up_to_date CI drift guard gated behind UPDATE_TS_BINDINGS=1 plus 5 negative drift-comparator tests (CRLF tolerance, modified content, missing file, extra stale file, bigint regression)
affects:
  - 01-04-PLAN.md
  - 01-05-PLAN.md
  - 01-06-PLAN.md
  - 01-07-PLAN.md
  - 01-08-PLAN.md
  - 01-09-PLAN.md
  - 01-10-PLAN.md

# Actuals (#2632) & Plan Commit Ledger (#3968)
actuals:
  tokens: 28000
  basis: touched
  tasks: 3
  commits: 5
plan_head_before: 37730176beaa576cae7ad295ba71287f5a5df5f3
plan_head_after: eb97331d0f7696f6fb2a8f50b2e612581df3ad68

# Tech tracking
tech-stack:
  added:
    - serde@1.0.230
    - serde_json@1.0.158
    - toml@1.2.3
    - ts-rs@12.0.1
    - tempfile@3.27.0
  patterns:
    - Single-source-of-truth Rust -> TypeScript DTO pipeline (prism-protocol -> src/types/generated/*.ts) with zero #[ts(export)] attributes so plain cargo test fails closed without mutating tracked files (D-04)
    - Structured Result<T, IpcError> envelope with SCREAMING_SNAKE_CASE IpcErrorCode, camelCase struct fields, forward-compatible #[serde(default)] TOML AppConfig, and strict adjacently tagged MacroCommand (D-15)
    - IEEE-754 safe integer mapping via .cargo/config.toml TS_RS_LARGE_INT = "number" enforced by explicit word-boundary bigint rejection in ts_drift.rs
    - Cross-OS dual-runner drift parity combining LF-normalized disk writes with \r\n -> \n normalization in compare_binding_dirs

key-files:
  created:
    - crates/prism-protocol/Cargo.toml
    - crates/prism-protocol/src/lib.rs
    - crates/prism-protocol/tests/protocol_contract.rs
    - crates/prism-protocol/tests/ts_drift.rs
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
  modified:
    - Cargo.lock

key-decisions:
  - "Enabled ts-rs feature `no-serde-warnings` on crates/prism-protocol/Cargo.toml (inheriting workspace version) so strict `#[serde(deny_unknown_fields)]` on MacroCommand compiles with zero proc-macro stderr noise while preserving full runtime unknown-field rejection"
  - "Enforced word-boundary `bigint` keyword detection across BOTH freshly exported and committed binding directories inside `compare_binding_dirs`, ensuring accidental removal of `TS_RS_LARGE_INT = \"number\"` fails CI even after `UPDATE_TS_BINDINGS=1`"

patterns-established:
  - "Protocol Drift Gate: plain `cargo test -p prism-protocol ts_bindings_are_up_to_date` exports into an isolated `tempfile::TempDir` and verifies 1:1 CRLF-normalized parity against `src/types/generated/` without mutating disk; explicit regeneration requires `UPDATE_TS_BINDINGS=1`"
  - "Strict TDD Ancestry: RED tests written against compiling stubs and verified to fail on planned assertions (`test(01-03):`) before GREEN implementation (`feat(01-03):`) and negative-case hardening (`refactor(01-03):`)"

requirements-completed:
  - FOUND-04

coverage:
  - id: D1
    description: "Pure prism-protocol crate constants, camelCase JSON wire contracts, SCREAMING_SNAKE_CASE IpcErrorCode / IpcError envelope, LogEvent, forward-compatible TOML/JSON AppConfig, and strict adjacently tagged MacroCommand"
    requirement: FOUND-04
    verification:
      - kind: unit
        ref: "crates/prism-protocol/tests/protocol_contract.rs#protocol_constants_match_locked_contract"
        status: pass
      - kind: unit
        ref: "crates/prism-protocol/tests/protocol_contract.rs#engine_snapshot_camelcase_json_wire_contract"
        status: pass
      - kind: unit
        ref: "crates/prism-protocol/tests/protocol_contract.rs#ipc_error_and_error_code_envelope_contract"
        status: pass
      - kind: unit
        ref: "crates/prism-protocol/tests/protocol_contract.rs#log_event_and_log_level_wire_contract"
        status: pass
      - kind: unit
        ref: "crates/prism-protocol/tests/protocol_contract.rs#app_config_json_and_toml_forward_compatible_contract"
        status: pass
      - kind: unit
        ref: "crates/prism-protocol/tests/protocol_contract.rs#macro_command_adjacently_tagged_strict_contract"
        status: pass
    human_judgment: false
  - id: D2
    description: "Programmatic ts-rs export of all 10 TypeScript DTO bindings into src/types/generated/ using TS_RS_LARGE_INT = \"number\" (zero bigint, LF-only line endings, TypeScript 7 clean)"
    requirement: FOUND-04
    verification:
      - kind: integration
        ref: "crates/prism-protocol/tests/protocol_contract.rs#export_all_ts_bindings_writes_ten_number_typed_files_to_tempdir"
        status: pass
      - kind: other
        ref: "node ts-bindings-verified (10 files, LF-only, zero bigint under src/types/generated/)"
        status: pass
      - kind: other
        ref: "pnpm.cmd typecheck"
        status: pass
    human_judgment: false
  - id: D3
    description: "CRLF-normalized ts_bindings_are_up_to_date CI drift guard gated by UPDATE_TS_BINDINGS=1 and negative comparator coverage (CRLF tolerance, modified content, missing file, extra stale file, bigint regression)"
    requirement: FOUND-04
    verification:
      - kind: integration
        ref: "crates/prism-protocol/tests/ts_drift.rs#ts_bindings_are_up_to_date"
        status: pass
      - kind: unit
        ref: "crates/prism-protocol/tests/ts_drift.rs#compare_tolerates_crlf_line_endings"
        status: pass
      - kind: unit
        ref: "crates/prism-protocol/tests/ts_drift.rs#compare_rejects_modified_content"
        status: pass
      - kind: unit
        ref: "crates/prism-protocol/tests/ts_drift.rs#compare_rejects_missing_file"
        status: pass
      - kind: unit
        ref: "crates/prism-protocol/tests/ts_drift.rs#compare_rejects_extra_stale_file"
        status: pass
      - kind: unit
        ref: "crates/prism-protocol/tests/ts_drift.rs#compare_rejects_bigint_regression"
        status: pass
    human_judgment: false
  - id: D4
    description: "Strict workspace Clippy enforcement (unwrap_used = deny, disallowed_methods = deny) and Rustfmt compliance across prism-protocol and all workspace targets"
    requirement: FOUND-04
    verification:
      - kind: other
        ref: "cargo clippy --workspace --all-targets -- -D warnings && cargo fmt --check"
        status: pass
    human_judgment: false

# Metrics
duration: 5min
completed: 2026-12-30
status: complete
---

# Phase 01 Plan 03: Shared IPC Protocol DTOs (`prism-protocol`) & Zero-Drift `ts-rs` TypeScript Bindings Summary

**Implemented the pure OS-agnostic `prism-protocol` crate with all 10 shared IPC DTOs and channel constants via strict RED -> GREEN -> REFACTOR TDD cycles, committed all 10 `number`-typed TypeScript bindings under `src/types/generated/`, and verified CRLF-normalized drift protection plus 5 negative comparator guards.**

## Performance

- **Duration:** 5 min
- **Started:** 2026-12-30T23:00:31Z
- **Completed:** 2026-12-30T23:05:41Z
- **Tasks:** 3
- **Files modified:** 15 (14 created, 1 modified)

## TDD Execution Audit (RED -> GREEN -> REFACTOR)

- **Task 1 RED (`10c961f`):** Created `crates/prism-protocol/Cargo.toml`, a compiling placeholder `crates/prism-protocol/src/lib.rs`, and all 7 contract tests in `crates/prism-protocol/tests/protocol_contract.rs`. Verified `cargo test -p prism-protocol --test protocol_contract` compiled cleanly and failed intentionally on all 7 assertions (`0 passed; 7 failed`, exit code `101`); captured evidence in gitignored `.gsd/tdd-evidence/01-03/task1-red.log`.
- **Task 1 GREEN (`5c66a72`):** Implemented all 9 constants, all 10 DTOs (no `#[ts(export)]`), `Display`/`Default` impls, `export_all_ts_bindings`, and `normalize_line_endings` in `crates/prism-protocol/src/lib.rs`. Verified 7/7 contract tests passed in 0.04s with zero Clippy warnings.
- **Task 2 RED (`623f5c9`):** Added `crates/prism-protocol/tests/ts_drift.rs` with `ts_bindings_are_up_to_date`, `compare_binding_dirs`, `collect_ts_files`, and `sync_binding_dir`. Verified plain `cargo test -p prism-protocol ts_bindings_are_up_to_date` failed closed (`0 passed; 1 failed`, exit code `101`) when `src/types/generated/` was absent and left `src/types/generated/` nonexistent (`GENERATED_DIR_EXISTS=False`); captured evidence in gitignored `.gsd/tdd-evidence/01-03/task2-red.log`.
- **Task 2 GREEN (`b62f420`):** Ran `UPDATE_TS_BINDINGS=1` to generate all 10 LF-normalized `.ts` bindings in `src/types/generated/`, confirmed plain `cargo test -p prism-protocol ts_bindings_are_up_to_date` passed (1/1) without mutating disk, and verified `pnpm.cmd typecheck` passed with TypeScript 7.1.2.
- **Task 3 REFACTOR (`eb97331`):** Added `export_pair_fixture()` and 5 isolated `TempDir` negative/edge comparator tests (`compare_tolerates_crlf_line_endings`, `compare_rejects_modified_content`, `compare_rejects_missing_file`, `compare_rejects_extra_stale_file`, `compare_rejects_bigint_regression`), then verified full `cargo fmt --check`, `cargo test --workspace` (23/23 passed), `cargo clippy --workspace --all-targets -- -D warnings` (0 warnings), Node on-disk audit (`ts-bindings-verified`), `pnpm.cmd typecheck`, and `pnpm.cmd test --run` (6/6 passed).

## Exported TypeScript Bindings (`src/types/generated/`)

All 10 files committed with LF line endings and zero `bigint` occurrences:

- `src/types/generated/AppConfig.ts`
- `src/types/generated/EngineSnapshot.ts`
- `src/types/generated/GameplayPhase.ts`
- `src/types/generated/IpcError.ts`
- `src/types/generated/IpcErrorCode.ts`
- `src/types/generated/LifecycleState.ts`
- `src/types/generated/LogEvent.ts`
- `src/types/generated/LogLevel.ts`
- `src/types/generated/MacroCommand.ts`
- `src/types/generated/RunMode.ts`

## Task Commits

Each TDD phase was committed atomically:

1. **Task 1 (RED): Protocol contract failing tests** - `10c961f` (`test(01-03): add failing protocol contract tests`)
2. **Task 1 (GREEN): Implement `prism-protocol` DTOs and `ts-rs` export** - `5c66a72` (`feat(01-03): implement prism-protocol DTOs and ts-rs export`)
3. **Task 2 (RED): Failing `ts-rs` drift guard test** - `623f5c9` (`test(01-03): add failing ts-rs drift guard test`)
4. **Task 2 (GREEN): Generate and commit TypeScript bindings** - `b62f420` (`feat(01-03): generate and commit prism-protocol TypeScript bindings`)
5. **Task 3 (REFACTOR): Negative drift-guard tests & strict lint verification** - `eb97331` (`refactor(01-03): add negative drift-guard tests and verify prism-protocol lints`)

## Files Created/Modified

- `crates/prism-protocol/Cargo.toml` — Pure protocol crate manifest inheriting workspace metadata, `[lints] workspace = true`, and dependencies strictly on `serde`, `thiserror`, and `ts-rs` (with `no-serde-warnings` feature) plus `serde_json`, `toml`, `tempfile` dev-deps.
- `crates/prism-protocol/src/lib.rs` — 9 locked protocol constants, all 10 shared IPC DTOs (`LifecycleState`, `GameplayPhase`, `RunMode`, `EngineSnapshot`, `IpcErrorCode`, `IpcError`, `LogLevel`, `LogEvent`, `AppConfig`, `MacroCommand`), `export_all_ts_bindings`, and `normalize_line_endings`.
- `crates/prism-protocol/tests/protocol_contract.rs` — 7 wire-contract tests verifying JSON camelCase keys, `SCREAMING_SNAKE_CASE` error codes, TOML forward compatibility, strict adjacently tagged `MacroCommand` unknown-field rejection, and `TempDir` `ts-rs` export.
- `crates/prism-protocol/tests/ts_drift.rs` — CRLF-normalized `ts_bindings_are_up_to_date` drift guard, `UPDATE_TS_BINDINGS=1` sync gate, and 5 negative comparator tests.
- `src/types/generated/*.ts` — 10 committed TypeScript DTO bindings using `number` for `u64` fields (`virtualMs`, `tickCount`, `timestampMs`).
- `Cargo.lock` — Updated deterministic Cargo lockfile adding `serde`, `serde_json`, `toml`, `ts-rs`, and `tempfile`.

## Decisions Made

- **Silenced harmless `ts-rs` stderr note via `no-serde-warnings`:** Enabled `ts-rs = { workspace = true, features = ["no-serde-warnings"] }` in `crates/prism-protocol/Cargo.toml` so `#[serde(deny_unknown_fields)]` on `MacroCommand` enforces strict runtime rejection without printing proc-macro parse warnings during `cargo test` or `cargo clippy`.
- **Dual-side `bigint` guard in `compare_binding_dirs`:** Checked both freshly exported and committed binding trees for the `bigint` keyword with ASCII word boundaries so any regression removing `TS_RS_LARGE_INT = "number"` fails CI even if bindings are regenerated.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] Enabled `ts-rs` `no-serde-warnings` feature to eliminate proc-macro warning noise on `#[serde(deny_unknown_fields)]`**
- **Found during:** Task 1 GREEN (`cargo test -p prism-protocol --test protocol_contract`)
- **Issue:** `ts-rs-macros` v12 emits `warning: failed to parse serde attribute (deny_unknown_fields)` to stderr because TypeScript types have no compile-time `deny_unknown_fields` representation, even though `serde` enforces it at runtime.
- **Fix:** Added `features = ["no-serde-warnings"]` on the workspace-inherited `ts-rs` dependency in `crates/prism-protocol/Cargo.toml`.
- **Files modified:** `crates/prism-protocol/Cargo.toml`
- **Verification:** `cargo test -p prism-protocol` and `cargo clippy -p prism-protocol --all-targets -- -D warnings` exited 0 with zero warnings or stderr notes while `macro_command_adjacently_tagged_strict_contract` still rejects unknown fields.
- **Committed in:** `5c66a72` (Task 1 GREEN commit)

**2. [Rule 2 - Missing Critical] Staged updated `Cargo.lock` with Task 1 crate addition**
- **Found during:** Task 1 RED (`cargo test -p prism-protocol`)
- **Issue:** Adding `crates/prism-protocol` resolved `serde`, `ts-rs`, `serde_json`, `toml`, and `tempfile` in tracked `Cargo.lock`.
- **Fix:** Committed `Cargo.lock` alongside `crates/prism-protocol/Cargo.toml` in `10c961f` to preserve clean working tree and deterministic builds.
- **Files modified:** `Cargo.lock`
- **Verification:** `git status --short` shows zero untracked or dirty Cargo files.
- **Committed in:** `10c961f` (Task 1 RED commit)

---

**Total deviations:** 2 auto-fixed (1 proc-macro warning fix, 1 workspace lockfile tracking consistency)
**Impact on plan:** Both preserve all locked decisions (`D-01`, `D-04`, `D-08`, `D-15`, `FOUND-04`) with zero scope creep.

## Issues Encountered

None — all RED -> GREEN -> REFACTOR cycles, TypeScript 7 compilation, and dual Rust/Vitest verification passed cleanly on the first pass.

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

- Wave 3 Rust (`01-04` `prism-core` `SafeInputController`, `ConfigStore`, and `EngineRunner`) can immediately depend on `prism-protocol` via `[workspace.dependencies]` for `AppConfig`, `EngineSnapshot`, `LifecycleState`, `GameplayPhase`, `RunMode`, `IpcError`, `LogEvent`, and `MacroCommand`.
- Wave 3 Frontend (`01-05` typed `src/lib/ipc.ts` + Zustand `macroStore.ts`) can immediately import all 10 TypeScript DTOs from `@/types/generated/*` and run headless Vitest suites without needing Cargo.

## Self-Check: PASSED

- Verified all 14 created files (`crates/prism-protocol/{Cargo.toml,src/lib.rs,tests/protocol_contract.rs,tests/ts_drift.rs}` and all 10 `src/types/generated/*.ts` files) exist on disk with LF line endings and zero `bigint` occurrences.
- Verified all 5 atomic TDD commits exist in git history (`10c961f`, `5c66a72`, `623f5c9`, `b62f420`, `eb97331`) on branch `gsd/phase-01-workspace-foundation-external-safety-boundary-offline-test-h`, with every `feat(01-03):` commit descending from a `test(01-03):` commit.
- Verified `cargo test --workspace` (23/23 tests passed, including 13/13 in `prism-protocol`), `cargo clippy --workspace --all-targets -- -D warnings` (0 warnings), `cargo fmt --check` (clean), Node binding verification (`ts-bindings-verified`), `pnpm.cmd typecheck` (clean), and `pnpm.cmd test --run` (6/6 passed) all exited 0 with zero mutations to `src/types/generated/`.

---
*Phase: 01-workspace-foundation-external-safety-boundary-offline-test-h*
*Completed: 2026-12-30*
