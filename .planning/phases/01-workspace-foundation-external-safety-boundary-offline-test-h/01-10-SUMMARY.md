---
phase: 01-workspace-foundation-external-safety-boundary-offline-test-h
plan: "10"
subsystem: safety-guardrails-and-ci
tags: [rust, cargo-metadata, safety-boundaries, clippy, cargo-deny, github-actions, dual-os-ci, tdd, found-01, found-02, found-04]

# Dependency graph
requires:
  - phase: 01-workspace-foundation-external-safety-boundary-offline-test-h
    provides: Pure OS-agnostic prism-sim-harness with cargo_metadata dev-dep, golden trace snapshots, 12-hour chaos soak, and prism-sim CLI (01-08), plus finalized Tauri v2 workspace member src-tauri (prism-app) and React/Vitest dist/ bundle (01-09)
provides:
  - Layer 1 external safety boundary integration suite (crates/prism-sim-harness/tests/safety_boundaries.rs) enforcing 3-scope cargo_metadata dependency isolation across all 8 workspace members without false-positiving on transitive windows-sys pulled by tempfile/rand/tracing-subscriber on Windows
  - Recursive Rust source token scanner across crates/ and src-tauri/ (excluding only exact self-path crates/prism-sim-harness/tests/safety_boundaries.rs and target/) enforcing repository-wide bans on hook/memory/injection/driver tokens, pure-crate Win32/Tauri namespace bans (with std::os::windows:: precision), and src-tauri Win32 namespace bans
  - Cross-layer guardrail consistency auditor validating active rules across Cargo.toml ([workspace.lints.clippy]), clippy.toml (std::thread::sleep), and deny.toml (wildcards, unknown-registry, unknown-git, wrappers = ["prism-platform-win32"], and banned hook/memory/driver/ML crates)
  - 4 negative synthetic-violation TDD self-tests proving non-tautological rejection of forbidden direct/transitive crate graphs, forbidden source tokens, and weakened guardrail configs alongside 3 live 8-member workspace audits
  - Hardened dual-OS GitHub Actions CI pipeline (.github/workflows/ci.yml) with least-privilege permissions (contents: read), concurrency cancellation, explicit timeouts, pinned official actions, pnpm install --frozen-lockfile, ubuntu-latest (6 pure crates + ts-rs drift + safety_boundaries + trace_snapshots + soak_12h + prism-sim CLI + Clippy + EmbarkStudios/cargo-deny-action@v2 + frontend Vitest/build), and windows-latest (pnpm build preceding full cargo test --workspace + Clippy + prism-sim CLI)
  - Complete offline Phase 1 Nyquist verification passing across all 87 workspace Rust tests, 29 Vitest frontend tests, strict Clippy (-D warnings), rustfmt, and prism-sim CLI smoke without launching Roblox
affects:
  - phase-02-vision-ocr-fixtures
  - phase-05-win32-capture-input
  - phase-08-installer-updater

# Actuals (#2632) & Plan Commit Ledger (#3968)
actuals:
  tokens: 24000
  basis: touched
  tasks: 2
  commits: 3
plan_head_before: 7c080d847183a98242496c53f11dc3ed9f6b3473
plan_head_after: 3693ce372550b2c5837031e2e257e6f539fccd24

# Tech tracking
tech-stack:
  added: []
  patterns:
    - 3-scope cargo_metadata dependency-graph auditing distinguishing direct Win32 bans (pure crates + prism-app), transitive UI/capture/hotkey bans (pure crates), and repo-wide transitive bans (hook/memory/injection/driver/ML crates) without false-positiving on Windows std-adjacent windows-sys shims
    - Identifier-boundary crate-namespace token scanning (contains_crate_namespace) rejecting windows:: and ::windows:: in pure crates and src-tauri while permitting Rust stdlib std::os::windows:: (used in symlink security tests)
    - Comment-aware TOML section/KV/wrapper auditing synchronizing Layer 1 (safety_boundaries.rs), Layer 2 (Cargo.toml + clippy.toml), and Layer 3 (deny.toml) without adding new dependencies
    - Dual-OS GitHub Actions CI matrix isolating OS-independent 6-crate pure builds and cargo-deny on ubuntu-latest while executing pnpm build prior to full 8-member cargo test --workspace on windows-latest

key-files:
  created:
    - crates/prism-sim-harness/tests/safety_boundaries.rs
    - .github/workflows/ci.yml
  modified: []

key-decisions:
  - "Resolved workspace root via CARGO_MANIFEST_DIR in source-scan and guardrail-config tests while keeping cargo_metadata::MetadataCommand::new().exec() in the dependency-graph audit, avoiding concurrent Cargo cache lock contention and cutting safety_boundaries runtime from ~40s to ~0.9s"
  - "Distinguished external windows:: / ::windows:: crate namespaces from Rust stdlib std::os::windows:: in contains_crate_namespace so cross-platform symlink security tests in prism-core and prism-sim-harness pass cleanly without weakening Win32 crate isolation"
  - "Parsed Cargo.toml, clippy.toml, and deny.toml via quote-aware comment stripping and section/KV matching in pure Rust std rather than introducing a new Cargo dev-dependency"

patterns-established:
  - "3-Layer External Safety Enforcement (FOUND-01, D-06, D-08): Layer 1 cargo_metadata + recursive source scan + config parity in cargo test, Layer 2 workspace Clippy unwrap_used/disallowed_methods = deny, and Layer 3 deny.toml enforced by EmbarkStudios/cargo-deny-action@v2"
  - "Hardened Dual-OS CI Contract (D-03, D-04, D-05, D-07): least-privilege contents: read permissions, pinned official actions, frozen pnpm lockfile, zero drift/snapshot auto-update overrides, Ubuntu 6-crate pure-Rust isolation (never bare --workspace), and Windows pnpm build before cargo test --workspace"

requirements-completed:
  - FOUND-01
  - FOUND-02
  - FOUND-04

coverage:
  - id: D1
    description: "Layer 1 cargo_metadata 3-scope dependency graph enforcer, recursive Rust source scanner across crates/ and src-tauri/ (self-excluding only safety_boundaries.rs), cross-layer Cargo.toml/clippy.toml/deny.toml auditor, and 4 negative synthetic-violation TDD self-tests"
    requirement: FOUND-01
    verification:
      - kind: unit
        ref: "crates/prism-sim-harness/tests/safety_boundaries.rs#negative_rejects_pure_crate_direct_win32_and_tauri_deps"
        status: pass
      - kind: unit
        ref: "crates/prism-sim-harness/tests/safety_boundaries.rs#negative_rejects_pure_crate_transitive_ui_and_capture_deps"
        status: pass
      - kind: unit
        ref: "crates/prism-sim-harness/tests/safety_boundaries.rs#negative_rejects_repo_wide_banned_hook_memory_driver_and_ml_deps"
        status: pass
      - kind: unit
        ref: "crates/prism-sim-harness/tests/safety_boundaries.rs#negative_rejects_forbidden_source_tokens_and_weakened_guardrail_configs"
        status: pass
      - kind: integration
        ref: "crates/prism-sim-harness/tests/safety_boundaries.rs#workspace_dependency_graph_satisfies_external_safety_boundaries"
        status: pass
      - kind: integration
        ref: "crates/prism-sim-harness/tests/safety_boundaries.rs#workspace_rust_sources_contain_zero_forbidden_apis_or_boundary_leaks"
        status: pass
      - kind: integration
        ref: "crates/prism-sim-harness/tests/safety_boundaries.rs#workspace_guardrail_configs_align_with_layer_1"
        status: pass
    human_judgment: false
  - id: D2
    description: "Hardened dual-OS GitHub Actions CI workflow (.github/workflows/ci.yml) with contents: read permissions, timeouts, pinned official actions, frozen pnpm lockfile, zero auto-update overrides, ubuntu-latest pure-crate + cargo-deny job, and windows-latest build-before-workspace job"
    requirement: FOUND-01
    verification:
      - kind: other
        ref: "Node .github/workflows/ci.yml structural & security audit script (ci-workflow-verified)"
        status: pass
    human_judgment: false
  - id: D3
    description: "Complete offline Phase 1 verification battery across all 8 Rust workspace members (87 tests including safety_boundaries, ts_bindings_are_up_to_date, trace_snapshots, soak_12h), strict Clippy (-D warnings), rustfmt, prism-sim CLI smoke, and frontend TypeScript/Vitest/Vite build (29 tests)"
    requirement: FOUND-02
    verification:
      - kind: integration
        ref: "cargo test --workspace && cargo clippy --workspace --all-targets -- -D warnings && cargo fmt --check"
        status: pass
      - kind: e2e
        ref: "cargo run -p prism-sim-harness --bin prism-sim -- --scenario quick-gather"
        status: pass
    human_judgment: false
  - id: D4
    description: "Headless frontend UI, typed IPC wrapper, and zero-drift ts-rs binding verification across Vitest mockIPC and Rust protocol contract tests"
    requirement: FOUND-04
    verification:
      - kind: integration
        ref: "pnpm.cmd typecheck && pnpm.cmd test --run && pnpm.cmd build"
        status: pass
      - kind: integration
        ref: "cargo test -p prism-protocol ts_bindings_are_up_to_date"
        status: pass
    human_judgment: false

# Metrics
duration: 9min
completed: 2026-12-31
status: complete
---

# Phase 01 Plan 10: Layer 1 External Safety Boundary Suite & Dual-OS GitHub Actions CI Summary

**Closed the 3-layer external safety guardrail and Phase 1 offline verification pipeline by shipping `crates/prism-sim-harness/tests/safety_boundaries.rs` (4 negative synthetic-violation TDD tests + 3 live 8-member workspace audits) and `.github/workflows/ci.yml` (hardened dual `ubuntu-latest` + `windows-latest` CI), passing all 87 Rust workspace tests, 29 Vitest frontend tests, strict Clippy lints, `ts-rs` drift check, 12-hour chaos soak, and `prism-sim` CLI smoke completely offline.**

## Performance

- **Duration:** 9 min
- **Started:** 2026-12-31T00:37:29Z
- **Completed:** 2026-12-31T00:46:30Z
- **Tasks:** 2
- **Files modified:** 2 (2 created, 0 modified)

## Accomplishments

- Implemented Layer 1 `cargo_metadata` 3-scope dependency-graph enforcement, recursive Rust source token scanning across `crates/` and `src-tauri/` (23 live `.rs` files scanned; self-excluding only `crates/prism-sim-harness/tests/safety_boundaries.rs` and `target/`), and Layer 1–3 config parity auditing across root `Cargo.toml`, `clippy.toml`, and `deny.toml` (`FOUND-01`, `D-06`, `D-08`).
- Proved non-tautological boundary detection via strict RED -> GREEN TDD with 4 negative unit tests injecting synthetic forbidden direct Win32/Tauri deps, transitive UI/capture/hotkey leaks, repo-wide banned hook/memory/injection/driver/ML crates, forbidden source tokens, and weakened guardrail configs — while explicitly permitting `prism-platform-win32 -> windows` and transitive `tempfile -> windows-sys`.
- Authored hardened dual-OS `.github/workflows/ci.yml` with top-level `permissions: contents: read`, `concurrency` cancellation, explicit job timeouts (`20` / `25` min), pinned official actions (`actions/checkout@v4`, `pnpm/action-setup@v4`, `actions/setup-node@v4`, `dtolnay/rust-toolchain@stable`, `Swatinem/rust-cache@v2`, `EmbarkStudios/cargo-deny-action@v2`), `pnpm install --frozen-lockfile`, zero drift/snapshot auto-update env vars, `ubuntu-latest` 6-crate pure isolation + `cargo-deny`, and `windows-latest` `pnpm build` preceding `cargo test --workspace`.
- Executed the full Phase 1 offline verification battery cleanly without launching Roblox: `pnpm typecheck`, `pnpm test --run` (29/29), `pnpm build`, `cargo test --workspace` (87/87 across all 8 workspace crates), `cargo clippy --workspace --all-targets -- -D warnings` (0 warnings), `cargo fmt --check`, explicit `ts_bindings_are_up_to_date` (1/1), `safety_boundaries` (7/7), `trace_snapshots` (4/4), `soak_12h` (3/3), and `prism-sim --scenario quick-gather` (`finalHeldKeys: 0`).

## TDD Execution Audit (RED -> GREEN)

- **Task 1 RED (`266b316`):** Created `crates/prism-sim-harness/tests/safety_boundaries.rs` with compiling pure evaluator stubs and all 7 tests (4 negative synthetic tests + 3 live workspace integration tests). Verified `cargo test -p prism-sim-harness --test safety_boundaries` compiled with 0 errors and failed intentionally on 6/7 planned assertions (`1 passed; 6 failed`, exit code `101`); captured RED output to gitignored `.gsd/tdd-evidence/01-10/task1-red.log`.
- **Task 1 GREEN (`c41817b`):** Implemented `WorkspaceDepGraph::from_cargo_metadata`, BFS `transitive_deps`, 3-scope `evaluate_dependency_boundaries`, recursive `collect_workspace_rust_files`, `contains_crate_namespace`-guarded `scan_source_text`, and comment-aware `evaluate_guardrail_configs`. Verified 7/7 tests passed in `0.88s`, `cargo clippy -p prism-sim-harness --all-targets -- -D warnings` passed with 0 warnings, and `cargo fmt --check` passed cleanly.
- **Task 2 (`3693ce3`):** Created `.github/workflows/ci.yml`, verified all 25 structural/security checks (`ci-workflow-verified`), and ran the full Phase 1 offline frontend + Rust + Clippy + CLI verification battery (exit code 0 across all commands).

## Task Commits

Each task/TDD phase was committed atomically:

1. **Task 1 (RED): Failing Layer 1 safety boundary negative and workspace tests** - `266b316` (`test(01-10): add failing Layer 1 safety boundary negative and workspace tests`)
2. **Task 1 (GREEN): Implement Layer 1 `cargo_metadata` and source safety boundary suite** - `c41817b` (`feat(01-10): implement Layer 1 cargo_metadata and source safety boundary suite`)
3. **Task 2: Dual-OS GitHub Actions CI workflow enforcing 3-layer safety guardrails** - `3693ce3` (`ci(01-10): add dual-OS GitHub Actions workflow enforcing 3-layer safety guardrails`)

## Files Created/Modified

- `crates/prism-sim-harness/tests/safety_boundaries.rs` — Layer 1 `cargo_metadata` 3-scope dependency graph enforcer, recursive Rust source token scanner (self-excluding only itself and `target/`), Layer 1–3 `Cargo.toml`/`clippy.toml`/`deny.toml` parity auditor, and 7 tests (4 negative TDD self-tests + 3 live workspace audits).
- `.github/workflows/ci.yml` — Hardened dual-OS (`ubuntu-latest` + `windows-latest`) GitHub Actions workflow enforcing 3-layer external safety guardrails, OS-independent pure crates, `ts-rs` drift check, `insta` snapshots, 12-hour chaos soak, `prism-sim` CLI smoke, `cargo-deny`, and headless Vitest/TypeScript verification.

## Decisions Made

- **Fast Workspace Root Resolution in Source/Config Audits:** Resolved workspace root via `CARGO_MANIFEST_DIR` in `workspace_rust_sources_contain_zero_forbidden_apis_or_boundary_leaks` and `workspace_guardrail_configs_align_with_layer_1` while running `cargo_metadata::MetadataCommand::new().exec()` in `workspace_dependency_graph_satisfies_external_safety_boundaries`, eliminating concurrent Cargo cache lock contention and cutting suite runtime from ~40s to ~0.9s.
- **Stdlib `std::os::windows::` Precision:** Distinguished Rust standard library `std::os::windows::` from external `windows::` / `::windows::` crate imports inside `contains_crate_namespace` so symlink security unit tests in `crates/prism-core/tests/config_store.rs` and `crates/prism-sim-harness/src/bin/prism_sim.rs` pass cleanly while preserving strict rejection of `windows::`, `::windows::`, `windows_sys::`, `winapi::`, and `tauri::`.
- **Zero New Dependencies:** Implemented quote-aware TOML comment stripping and section/KV/wrapper validation using pure Rust std in `safety_boundaries.rs`, honoring Plan `01-10`'s prohibition on adding new Cargo or npm dependencies.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] Prevented `std::os::windows::` false positive in pure-crate `windows::` token scanner**
- **Found during:** Task 1 GREEN (`cargo test -p prism-sim-harness --test safety_boundaries`)
- **Issue:** Naive `line.contains("windows::")` matched `std::os::windows::fs::symlink_file` inside cross-platform symlink security tests in `crates/prism-core/tests/config_store.rs` and `crates/prism-sim-harness/src/bin/prism_sim.rs`.
- **Fix:** Added `contains_crate_namespace` checking identifier boundaries and explicitly excluding only `std::os::windows::` while still rejecting `windows::`, `::windows::`, `windows_sys::`, `winapi::`, and `tauri::`, and added explicit negative/positive assertions covering both `::windows::` and `std::os::windows::`.
- **Files modified:** `crates/prism-sim-harness/tests/safety_boundaries.rs`
- **Verification:** `cargo test -p prism-sim-harness --test safety_boundaries` passed 7/7 with 0 violations and 0 Clippy warnings.
- **Committed in:** `c41817b`

---

**Total deviations:** 1 auto-fixed (scanner precision bug for Rust stdlib `std::os::windows::`)
**Impact on plan:** Zero scope creep; strengthened negative test coverage (`::windows::` + `std::os::windows::`) and preserved all locked decisions (`D-03`, `D-04`, `D-05`, `D-06`, `D-07`, `D-08`, `FOUND-01`, `FOUND-02`, `FOUND-04`).

## Issues Encountered

- PowerShell 5.1 strips unescaped double quotes inside single-quoted inline `node -e` arguments; executed the Task 2 Node workflow audit script via a PowerShell here-string piped to `node` (`@'...'@ | node`), confirming `ci-workflow-verified` with exit code 0.

## User Setup Required

None - no external service configuration required. (`cargo-deny` runs automatically in GitHub Actions via `EmbarkStudios/cargo-deny-action@v2` upon push/PR.)

## Next Phase Readiness

- **Phase 1 Complete (All 10 Plans Executed):** All Phase 1 requirements (`FOUND-01`, `FOUND-02`, `FOUND-04`) are implemented and verified offline across all 8 Rust workspace members (87 tests), the React 19 desktop shell (29 Vitest tests), `prism-sim` CLI, 3-layer external safety guardrails, and dual-OS GitHub Actions CI.
- Ready for Phase 1 verification (`/gsd-verify-work` / phase verifier) and Phase 2 (`prism-vision` DPI-aware detectors, offline `ocrs` quest log OCR, and versioned BSS screenshot fixtures).

## Self-Check: PASSED

- Verified both created files (`crates/prism-sim-harness/tests/safety_boundaries.rs`, `.github/workflows/ci.yml`) exist on disk with zero new dependencies added to `Cargo.toml` or `package.json`.
- Verified all 3 atomic commits (`266b316`, `c41817b`, `3693ce3`) exist on branch `gsd/phase-01-workspace-foundation-external-safety-boundary-offline-test-h`, with `test(01-10):` preceding `feat(01-10):` in git ancestry.
- Verified `ci-workflow-verified`, `pnpm.cmd typecheck`, `pnpm.cmd test --run` (29/29), `pnpm.cmd build`, `cargo test --workspace` (87/87), `cargo clippy --workspace --all-targets -- -D warnings` (0 warnings), `cargo fmt --check`, `ts_bindings_are_up_to_date` (1/1), `safety_boundaries` (7/7), `trace_snapshots` (4/4), `soak_12h` (3/3), and `prism-sim --scenario quick-gather` (`finalHeldKeys: 0`) all exited 0.

---
*Phase: 01-workspace-foundation-external-safety-boundary-offline-test-h*
*Completed: 2026-12-31*
