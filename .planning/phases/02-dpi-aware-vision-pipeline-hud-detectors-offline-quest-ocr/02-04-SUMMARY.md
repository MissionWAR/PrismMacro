---
phase: 02-dpi-aware-vision-pipeline-hud-detectors-offline-quest-ocr
plan: "04"
subsystem: tauri-resources-and-safe-input
tags: [tauri, bundle-resources, asset-resolution, symlink-safety, safe-input, tdd]

requires:
  - phase: 02-dpi-aware-vision-pipeline-hud-detectors-offline-quest-ocr
    provides: "Plan 02-01 workspace vision foundation and Plan 02-02 committed data/models/*.rten, data/vision/default_profile.toml, and data/dictionaries/bss_quests.toml external assets"
provides:
  - "Tauri v2 object-map bundle.resources in src-tauri/tauri.conf.json mapping all 4 Wave 1 external OCR/vision/dictionary assets without _up_ path mangling or binary weight embedding (D-05, VISN-03)"
  - "Pure symlink-safe DataAssetPaths, resolve_data_asset_dir, workspace_dev_data_root, and resolve_runtime_data_assets helpers registered via app.manage(data_assets) in src-tauri/src/lib.rs without logging raw host filesystem paths (D-05, T-02-10)"
  - "Signal-checked, coordinate-validated SafeInputController::move_mouse_normalized and SafeInputController::scroll_mouse wrappers in crates/prism-core/src/input.rs preserving strict LIFO cleanup and single-writer input isolation (D-13, VISN-03, PROHIB-04, T-02-11)"
  - "6 TDD integration tests in crates/prism-core/tests/safe_input.rs proving valid/corner mouse moves, -0.0 canonicalization, non-finite/out-of-range coordinate rejection, signed/zero scroll deltas, pre-interrupted LIFO cleanup with zero stray driver calls, and driver error propagation"
affects:
  - 02-08-quest-log-scanner
  - 07-calibration-ui-and-diagnostics
  - 08-nsis-packaging-and-auto-updater

actuals:
  tokens: 24500
  tasks: 2
  commits: 3

tech-stack:
  added: []
  patterns:
    - "Tauri v2 object-map bundle.resources mapping ../data/* into clean models/, vision/, and dictionaries/ resource paths without _up_ mangling (D-05)"
    - "Symlink-safe fs::symlink_metadata + single Component::Normal asset validation with bundled-first / dev-fallback resolution and sanitized boolean-only startup logging (D-05, T-02-10)"
    - "Pre-action RunSignal::interrupted_state() LIFO drain + finite 0.0..=1.0 coordinate validation (-0.0 -> 0.0) and zero-delta scroll no-op on single-writer SafeInputController (D-13, T-02-11)"

key-files:
  created: []
  modified:
    - src-tauri/tauri.conf.json
    - src-tauri/src/lib.rs
    - crates/prism-core/src/input.rs
    - crates/prism-core/tests/safe_input.rs

key-decisions:
  - "Validated required asset filenames as exactly one Component::Normal segment before symlink_metadata checks so empty names, parent-directory traversals ('..'), and nested separators never satisfy has_required_assets (T-02-10)."
  - "Canonicalized IEEE-754 -0.0 to +0.0 in SafeInputController::move_mouse_normalized after finite 0.0..=1.0 validation and treated 0-notch scroll_mouse calls while Running as clean no-ops after checking RunSignal (D-13, T-02-11)."

patterns-established:
  - "Runtime data asset resolution: bundled non-symlink $RESOURCE directory with all required regular files wins; otherwise falls back to workspace data/ in dev/CI and logs only sanitized boolean readiness flags."
  - "Single-writer input gating: every mouse positioning and wheel scrolling wrapper on SafeInputController checks RunSignal first, drains all held keys and buttons in LIFO order on interruption, and emits zero stray driver calls."

requirements-completed:
  - VISN-03

coverage:
  - id: D1
    description: "Tauri v2 object-map bundle.resources mapping all four Wave 1 external OCR/vision/dictionary assets into clean models/, vision/, and dictionaries/ paths without _up_ mangling or binary weight embedding (src-tauri/tauri.conf.json)"
    requirement: "VISN-03"
    verification:
      - kind: unit
        ref: "src-tauri/src/lib.rs#resolve_runtime_data_assets_locates_committed_workspace_assets_and_matches_tauri_conf"
        status: pass
      - kind: other
        ref: "cargo test -p prism-app"
        status: pass
    human_judgment: false
  - id: D2
    description: "Pure symlink-safe DataAssetPaths runtime asset directory resolver (resolve_data_asset_dir, workspace_dev_data_root, resolve_runtime_data_assets) registered via app.manage() during Tauri setup with sanitized boolean availability logging (src-tauri/src/lib.rs)"
    requirement: "VISN-03"
    verification:
      - kind: unit
        ref: "src-tauri/src/lib.rs#resolve_data_asset_dir_prefers_complete_bundled_dir_over_dev_fallback"
        status: pass
      - kind: unit
        ref: "src-tauri/src/lib.rs#resolve_data_asset_dir_falls_back_to_dev_when_bundled_missing_or_incomplete"
        status: pass
      - kind: unit
        ref: "src-tauri/src/lib.rs#resolve_data_asset_dir_rejects_symlinked_bundled_dir_and_files"
        status: pass
      - kind: unit
        ref: "src-tauri/src/lib.rs#resolve_runtime_data_assets_locates_committed_workspace_assets_and_matches_tauri_conf"
        status: pass
    human_judgment: false
  - id: D3
    description: "Signal-checked, coordinate-validated SafeInputController::move_mouse_normalized and SafeInputController::scroll_mouse wrappers with strict LIFO held-input cleanup on Paused/Stopped/FocusLost and zero stray driver emissions (crates/prism-core/src/input.rs, crates/prism-core/tests/safe_input.rs)"
    requirement: "VISN-03"
    verification:
      - kind: integration
        ref: "crates/prism-core/tests/safe_input.rs#safe_input_move_mouse_normalized_completes_for_valid_bounds_and_corners"
        status: pass
      - kind: integration
        ref: "crates/prism-core/tests/safe_input.rs#safe_input_move_mouse_normalized_rejects_non_finite_and_out_of_range_without_driver_call"
        status: pass
      - kind: integration
        ref: "crates/prism-core/tests/safe_input.rs#safe_input_move_mouse_normalized_pre_interrupted_releases_held_lifo_without_move"
        status: pass
      - kind: integration
        ref: "crates/prism-core/tests/safe_input.rs#safe_input_scroll_mouse_forwards_signed_notches_and_skips_zero_delta"
        status: pass
      - kind: integration
        ref: "crates/prism-core/tests/safe_input.rs#safe_input_scroll_mouse_pre_interrupted_releases_held_lifo_without_scroll"
        status: pass
      - kind: integration
        ref: "crates/prism-core/tests/safe_input.rs#safe_input_mouse_move_and_scroll_propagate_driver_errors"
        status: pass
      - kind: other
        ref: "cargo clippy -p prism-core -p prism-app --all-targets -- -D warnings"
        status: pass
    human_judgment: false

duration: 6min
completed: 2026-12-31
status: complete
---

# Phase 2 Plan 04: Tauri External Data Resources & SafeInputController Mouse/Scroll Wrappers Summary

**Tauri v2 object-map `bundle.resources` wiring for committed `.rten`/TOML assets with symlink-safe `DataAssetPaths` runtime resolution, plus signal-checked, coordinate-validated `SafeInputController::move_mouse_normalized` and `scroll_mouse` wrappers**

## Performance

- **Duration:** 6 min
- **Started:** 2026-12-31T21:49:33Z
- **Completed:** 2026-12-31T21:55:30Z
- **Tasks:** 2 (1 auto + 1 strict TDD RED → GREEN)
- **Files modified:** 4

## Accomplishments
- Configured Tauri v2 object-map `bundle.resources` in `src-tauri/tauri.conf.json` mapping all four Wave 1 external data assets (`../data/models/text-detection.rten` → `models/text-detection.rten`, `../data/models/text-recognition.rten` → `models/text-recognition.rten`, `../data/vision/default_profile.toml` → `vision/default_profile.toml`, `../data/dictionaries/bss_quests.toml` → `dictionaries/bss_quests.toml`) without `_up_` path mangling or binary weight embedding (`D-05`, `VISN-03`).
- Implemented pure, symlink-safe runtime data asset resolution (`DataAssetPaths`, `resolve_data_asset_dir`, `workspace_dev_data_root`, `resolve_runtime_data_assets`, and `RESOURCE_SUBDIR_*` / filename constants) in `src-tauri/src/lib.rs`, registered `DataAssetPaths` in Tauri managed state during `.setup()` with sanitized boolean readiness logging (zero raw host paths), and verified all 4 unit tests alongside `tauri::generate_context!()` compilation (`D-05`, `T-02-10`).
- Extended single-writer `SafeInputController` in `crates/prism-core/src/input.rs` with signal-checked, coordinate-validated `move_mouse_normalized` (rejecting non-finite and out-of-range coordinates with `InputError::InvalidCoordinate`, normalizing `-0.0` to `0.0`) and `scroll_mouse` (skipping no-op `0`-notch emissions while `Running`), both releasing all held keys and buttons in strict LIFO order with zero stray driver events on `Paused`, `Stopped`, or `FocusLost`, proven by 6 new TDD integration tests in `crates/prism-core/tests/safe_input.rs` (`D-13`, `VISN-03`, `PROHIB-04`, `T-02-11`).

## TDD Cycle Evidence

- **Task 2 (RED → GREEN):**
  - RED (`d58c871`): Extended `MockInputDriver` in `crates/prism-core/tests/safe_input.rs` with `MouseMoveNormalized`, `MouseScroll`, raw-coordinate tracking, and error-injection hooks, added all 6 mouse move/scroll integration tests plus minimal `todo!()` method stubs in `crates/prism-core/src/input.rs`; ran `cargo test -p prism-core --test safe_input` and confirmed 8 existing tests passed while all 6 new tests failed intentionally.
  - GREEN (`676969a`): Implemented `SafeInputController::move_mouse_normalized` and `SafeInputController::scroll_mouse` in `crates/prism-core/src/input.rs`; ran `cargo test -p prism-core --test safe_input` (14/14 passed), `cargo test -p prism-core -p prism-app` (43/43 + 17/17 passed), and `cargo clippy -p prism-core -p prism-app --all-targets -- -D warnings` (0 warnings).

## Task Commits

Each task/TDD step was committed atomically:

1. **Task 1: Wire Tauri bundle.resources and runtime DataAssetPaths resolver** - `a6dd4c7` (feat)
2. **Task 2 RED: Add TDD tests for SafeInputController mouse move and scroll** - `d58c871` (test)
3. **Task 2 GREEN: Implement signal-checked move_mouse_normalized and scroll_mouse on SafeInputController** - `676969a` (feat)

## Files Created/Modified
- `src-tauri/tauri.conf.json` - Added Tauri v2 object-map `bundle.resources` mapping all four Wave 1 `.rten`/TOML assets cleanly under `models/`, `vision/`, and `dictionaries/` while preserving `active: false`, icons, and CSP.
- `src-tauri/src/lib.rs` - Exported resource subdir/filename constants, `DataAssetPaths`, `resolve_data_asset_dir`, `workspace_dev_data_root`, and `resolve_runtime_data_assets`; registered `DataAssetPaths` in `.setup()` managed state with sanitized boolean availability logging; added 4 unit tests covering precedence, fallback, symlink/traversal rejection, and `tauri.conf.json` parity.
- `crates/prism-core/src/input.rs` - Added `SafeInputController::move_mouse_normalized` and `SafeInputController::scroll_mouse` with pre-action `RunSignal` LIFO cleanup, finite `0.0..=1.0` validation, `-0.0` canonicalization, and zero-delta no-op handling.
- `crates/prism-core/tests/safe_input.rs` - Extended `MockInputDriver` event recording and error injection and added 6 TDD integration tests verifying valid moves, invalid coordinate rejection, signed/zero scrolls, pre-interrupted LIFO release with zero stray driver events, and error propagation.

## Decisions Made
- Checked asset filenames via exact single-`Component::Normal` matching before `fs::symlink_metadata` so traversal patterns (`../escape.rten`, `.`, `""`, nested paths) are rejected uniformly across all platforms regardless of host symlink privilege level.
- Recorded raw `(f32, f32)` coordinates alongside rounded `x_milli`/`y_milli` in `safe_input.rs`'s `MockInputDriver` so Test 1 verifies `-0.0_f32` canonicalization to `+0.0_f32` at the bit level (`to_bits()`).

## Deviations from Plan

None - plan executed exactly as written.

## Issues Encountered

None.

## User Setup Required

None - no external service configuration required. All bundled resource mappings and input safety tests run 100% offline.

## Next Phase Readiness
- `src-tauri` now resolves and manages `DataAssetPaths` for committed `.rten` models, `default_profile.toml`, and `bss_quests.toml`, ready for runtime consumption in later UI/calibration and packaging phases (`07`, `08`).
- `SafeInputController` exposes signal-checked `move_mouse_normalized` and `scroll_mouse`, unblocking Wave 6 `QuestLogScanner` (`02-08`) with full single-writer LIFO interruption safety.
- Zero file overlap with parallel Wave 2 Plan `02-03`; `safety_boundaries` (10/10), `prism-core` (43/43), and `prism-app` (17/17) are all green.

## Self-Check: PASSED

- Verified all modified files exist on disk:
  - `src-tauri/tauri.conf.json`
  - `src-tauri/src/lib.rs`
  - `crates/prism-core/src/input.rs`
  - `crates/prism-core/tests/safe_input.rs`
- Verified all 3 atomic plan commits exist in `git log` with strict `feat` descending from `test` ancestry for TDD Task 2: `a6dd4c7`, `d58c871`, `676969a`.
- Verified all plan-level verification gates exited 0:
  - `cargo test -p prism-core --test safe_input` (14 passed, 0 failed)
  - `cargo test -p prism-core -p prism-app` (43 prism-core + 17 prism-app = 60 passed, 0 failed)
  - `cargo clippy -p prism-core -p prism-app --all-targets -- -D warnings` (0 errors, 0 clippy warnings)
  - `cargo test -p prism-sim-harness --test safety_boundaries` (10 passed, 0 failed)

---
*Phase: 02-dpi-aware-vision-pipeline-hud-detectors-offline-quest-ocr*
*Completed: 2026-12-31*
