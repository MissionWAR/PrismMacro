---
phase: 02-dpi-aware-vision-pipeline-hud-detectors-offline-quest-ocr
plan: "08"
subsystem: core-quest-scanner-and-virtual-scroll-sim
tags: [rust, prism-core, prism-sim-harness, quest-scanner, hexagonal, safe-input, virtual-scroll, tdd]

requires:
  - phase: 02-dpi-aware-vision-pipeline-hud-detectors-offline-quest-ocr
    provides: "Plan 02-04 signal-checked SafeInputController::move_mouse_normalized and scroll_mouse wrappers, and Plan 02-07 pure input-free QuestLogStitcher and lossless ParsedQuestLog"
provides:
  - "Hexagonal QuestLogScanner coordinator in crates/prism-core/src/quest_scanner.rs (re-exported in crates/prism-core/src/lib.rs) driving cursor hover positioning, bounded reset-to-top, downward scroll steps, and settle waits strictly through SafeInputController while capturing via ScreenCapture and delegating plateau checks and stitching/OCR to pure prism-vision::QuestLogStitcher (D-13, VISN-03, PROHIB-04)"
  - "Sanitized QuestScanConfig enforcing hard DoS ceilings (HARD_MAX_SCROLL_STEPS = 64, HARD_MAX_RESET_TOP_STEPS = 32, MAX_SCROLL_SETTLE_MS = 2_000), path-leak-free QuestScanError::sanitized_detail, QuestScanReport, QuestScanOutcome, and non-scrollbar QuestLogScanner::compute_panel_hover_point ROI helper (D-13, T-02-18, T-02-19)"
  - "Reusable pure-BGRA VirtualScrollViewport, VirtualScrollHandle, VirtualScrollCapture (ScreenCapture), and VirtualScrollInputDriver (InputDriver wrapping RecordingInputDriver) in crates/prism-sim-harness/src/lib.rs with checked dimension bounds, moving scrollbar thumb synthesis, cursor-in-panel gating, and optional non-plateauing infinite-scroll mode (D-13, VISN-03)"
  - "Wave 0 closure integration test suite in crates/prism-sim-harness/tests/quest_log_scan.rs proving end-to-end 10-quest (8 V1Bear + Spirit Bear + Onett) virtual scroll-and-stitch, mid-scrolled reset-to-top recovery, single-frame already-at-bottom plateau early exit, infinite-scroll ceiling bounding, and pre-/mid-scroll Stop/Pause/FocusLost/SimulatedPanic zero-stuck-key LIFO safety (D-13, VISN-03, PROHIB-04, T-02-18, T-02-19)"
affects:
  - 02-11-quest-ocr-fixture-corpus
  - 06-8-bear-quest-engine
  - 07-quest-progress-ui

actuals:
  tokens: 26000
  tasks: 2
  commits: 4

tech-stack:
  added: []
  patterns:
    - "Hexagonal Quest Log scan coordination: prism-core::quest_scanner::QuestLogScanner drives all cursor moves, wheel scrolls, and settle waits exclusively through SafeInputController while keeping prism-vision::QuestLogStitcher 100% pure and input-free (D-13, PROHIB-04)"
    - "Hard iteration/allocation DoS bounding: QuestScanConfig::sanitized clamps max_scroll_steps (1..=64), reset_to_top_steps (0..=32), scroll notches (1..=24 signed), settle_delay (<= 2000ms), and plateau_consecutive_frames (2..=8), intersected with stitcher.config().max_frames - 1 (T-02-18)"
    - "Zero-stuck-key interruption & error gate: every capture, move, scroll, wait, and OCR boundary checks RunSignal::interrupted_state() and releases all held inputs via SafeInputController::release_all_held() on interruption or error while Drop handles unwind panics in strict LIFO order (T-02-19, PROHIB-04)"
    - "Pure-BGRA virtual-scroll harness: VirtualScrollCapture + VirtualScrollInputDriver couple normalized hover coordinates and wheel notches to a scrollable multi-viewport BGRA canvas with a moving far-right scrollbar thumb outside QuestLogStitcher's scrollbar margin"

key-files:
  created:
    - crates/prism-core/src/quest_scanner.rs
    - crates/prism-sim-harness/tests/quest_log_scan.rs
  modified:
    - crates/prism-core/src/lib.rs
    - crates/prism-sim-harness/src/lib.rs

key-decisions:
  - "Checked RunSignal::interrupted_state() before every capture, scroll, and final OCR invocation and routed every Capture/Vision/Input Err path through input.release_all_held() so neither mid-scroll faults nor transient adapter errors can strand held keys or invoke OCR on cancelled scans (PROHIB-04, T-02-19)."
  - "Rendered the simulated moving scrollbar thumb strictly inside the rightmost 5% of panel_rect in VirtualScrollCapture so end-to-end tests prove QuestLogStitcher's 9% scrollbar_margin_frac exclusion prevents thumb motion from disrupting MAD plateau detection or 1D+2D vertical NCC seams (D-13, D-14)."

patterns-established:
  - "Single-writer coordinator pattern: domain multi-step workflows in prism-core accept &mut SafeInputController<I, C>, &S (ScreenCapture), and &RunSignal rather than owning raw InputDriver handles, guaranteeing LIFO release and zero stray post-fault input."
  - "Offline virtual-scroll simulation: VirtualScrollCapture + VirtualScrollInputDriver provide a zero-new-dependency reusable harness for testing scrollable UI workflows across resolutions and DPI scales."

requirements-completed:
  - VISN-03

coverage:
  - id: D1
    description: "Hexagonal QuestLogScanner coordinator, sanitized QuestScanConfig with hard DoS ceilings (HARD_MAX_SCROLL_STEPS = 64, HARD_MAX_RESET_TOP_STEPS = 32, MAX_SCROLL_SETTLE_MS = 2_000), path-leak-free QuestScanError::sanitized_detail, non-scrollbar ROI hover resolver, and prism-core/src/lib.rs barrel re-exports (D-13, T-02-18, T-02-19, PROHIB-04)"
    requirement: "VISN-03"
    verification:
      - kind: unit
        ref: "crates/prism-core/src/quest_scanner.rs#config_sanitization_enforces_hard_dos_ceilings_and_cursor_validation"
        status: pass
      - kind: unit
        ref: "crates/prism-core/src/quest_scanner.rs#compute_panel_hover_point_excludes_scrollbar_and_honors_anchors_and_overrides"
        status: pass
      - kind: unit
        ref: "crates/prism-core/src/quest_scanner.rs#scan_exits_cleanly_on_already_at_bottom_plateau_and_caps_non_plateauing_panels"
        status: pass
      - kind: unit
        ref: "crates/prism-core/src/quest_scanner.rs#scan_handles_pre_and_mid_scroll_interruptions_and_errors_with_zero_stuck_keys"
        status: pass
    human_judgment: false
  - id: D2
    description: "Pure-BGRA VirtualScrollViewport, VirtualScrollHandle, VirtualScrollCapture, and VirtualScrollInputDriver in crates/prism-sim-harness/src/lib.rs with checked dimension bounds, moving scrollbar thumb, cursor-in-panel gating, and infinite-scroll mode (D-13, VISN-03)"
    requirement: "VISN-03"
    verification:
      - kind: integration
        ref: "crates/prism-sim-harness/tests/quest_log_scan.rs#quest_log_scan_8plus_quests_scrolls_stitches_and_stops_on_plateau"
        status: pass
      - kind: integration
        ref: "crates/prism-sim-harness/tests/quest_log_scan.rs#quest_log_scan_resets_mid_scrolled_panel_to_top_before_scanning"
        status: pass
    human_judgment: false
  - id: D3
    description: "Single-frame already-at-bottom / empty Quest Panel clean plateau termination and non-plateauing max_scroll_steps DoS ceiling enforcement in crates/prism-sim-harness/tests/quest_log_scan.rs (VISN-03 empty edge, T-02-18)"
    requirement: "VISN-03"
    verification:
      - kind: integration
        ref: "crates/prism-sim-harness/tests/quest_log_scan.rs#quest_log_scan_already_at_bottom_single_frame_exits_cleanly_on_plateau"
        status: pass
      - kind: integration
        ref: "crates/prism-sim-harness/tests/quest_log_scan.rs#quest_log_scan_enforces_max_scroll_steps_cap_on_non_plateauing_panel"
        status: pass
    human_judgment: false
  - id: D4
    description: "Pre-interrupted and mid-scroll Stop/Pause/FocusLost/SimulatedPanic zero-stuck-key LIFO invariants with zero stray post-fault scrolls and zero OCR invocations, plus full prism-core/prism-sim-harness/safety_boundaries/Clippy verification (PROHIB-04, T-02-19)"
    requirement: "VISN-03"
    verification:
      - kind: integration
        ref: "crates/prism-sim-harness/tests/quest_log_scan.rs#quest_log_scan_mid_scroll_interruptions_leave_zero_stuck_keys_and_no_stray_scrolls"
        status: pass
      - kind: other
        ref: "cargo test -p prism-core -p prism-sim-harness && cargo clippy -p prism-core -p prism-sim-harness --all-targets -- -D warnings"
        status: pass
    human_judgment: false

duration: 8min
completed: 2026-12-31
status: complete
---

# Phase 2 Plan 08: Hexagonal `QuestLogScanner` & Virtual-Scroll 8+ Quest Integration Suite Summary

**Hexagonal `QuestLogScanner` scroll coordinator in `prism-core` driving `SafeInputController` + `ScreenCapture` into pure `prism-vision::QuestLogStitcher`, verified end-to-end by pure-BGRA `VirtualScrollCapture` / `VirtualScrollInputDriver` 10-quest and mid-scroll interruption integration tests in `prism-sim-harness`**

## Performance

- **Duration:** 8 min
- **Started:** 2026-12-31T22:50:21Z
- **Completed:** 2026-12-31T22:59:30Z
- **Tasks:** 2 (4 strict TDD RED → GREEN commits)
- **Files modified:** 4

## Accomplishments
- Implemented the Hexagonal `QuestLogScanner` coordinator, sanitized `QuestScanConfig` (`HARD_MAX_SCROLL_STEPS = 64`, `HARD_MAX_RESET_TOP_STEPS = 32`, `MAX_SCROLL_SETTLE_MS = 2_000`), path-leak-free `QuestScanError::sanitized_detail`, `QuestScanReport`, `QuestScanOutcome`, and non-scrollbar `compute_panel_hover_point` ROI helper in `crates/prism-core/src/quest_scanner.rs` with full re-exports in `crates/prism-core/src/lib.rs` (`D-13`, `VISN-03`, `PROHIB-04`, `T-02-18`, `T-02-19`).
- Implemented reusable pure-BGRA `VirtualScrollViewport`, `VirtualScrollHandle`, `VirtualScrollCapture` (`ScreenCapture`), and `VirtualScrollInputDriver` (`InputDriver` wrapping `RecordingInputDriver`) in `crates/prism-sim-harness/src/lib.rs` with checked dimension validation, moving rightmost-5% scrollbar thumb synthesis, cursor-in-panel gating, and non-plateauing infinite-scroll mode (`D-13`, `VISN-03`).
- Closed the Wave 0 validation gap in `crates/prism-sim-harness/tests/quest_log_scan.rs` proving end-to-end 10-quest (`8 V1Bear + Spirit Bear + Onett`) virtual scroll-and-stitch with bottom-plateau early exit, mid-scrolled reset-to-top recovery, single-frame already-at-bottom / empty Quest Panel clean termination after 1 scroll check (`VISN-03` empty edge), and infinite-scroll `max_scroll_steps` ceiling enforcement (`T-02-18`).
- Proved zero-stuck-key strict LIFO cleanup (`held_count == 0`), zero stray post-fault scrolls, and zero OCR invocations across pre-interrupted and mid-scroll `Stop`, `Pause`, `FocusLost`, and `SimulatedPanic` unwinds (`PROHIB-04`, `T-02-19`), with all 47 `prism-core` tests, all 30 `prism-sim-harness` tests (including 10/10 `safety_boundaries`), and `cargo clippy --all-targets -- -D warnings` exiting 0.

## TDD Cycle Evidence

- **Task 1 (RED → GREEN):**
  - RED (`8a2f231`): Declared `pub mod quest_scanner;` and re-exports in `crates/prism-core/src/lib.rs`, added stubbed `QuestLogScanner` / `QuestScanConfig` / `QuestScanError` APIs and 4 unit tests in `crates/prism-core/src/quest_scanner.rs`; ran `cargo test -p prism-core --lib quest_scanner` and confirmed clean compilation with 4/4 behavioral assertion failures.
  - GREEN (`f2f4ac0`): Implemented `QuestScanError::sanitized_detail`, `QuestScanConfig::sanitized`, `QuestLogScanner::compute_panel_hover_point`, and `QuestLogScanner::scan`; ran `cargo test -p prism-core --lib quest_scanner` (4/4 passed), `cargo test -p prism-core` (47/47 passed), and `cargo clippy -p prism-core --all-targets -- -D warnings` (0 warnings).
- **Task 2 (RED → GREEN):**
  - RED (`8b18193`): Added `VirtualScrollViewport`, `VirtualScrollHandle`, `VirtualScrollCapture`, and `VirtualScrollInputDriver` stubs in `crates/prism-sim-harness/src/lib.rs` and all 5 end-to-end integration tests in `crates/prism-sim-harness/tests/quest_log_scan.rs`; ran `cargo test -p prism-sim-harness --test quest_log_scan` and confirmed clean compilation with 5/5 behavioral assertion failures.
  - GREEN (`91a1168`): Implemented checked-bounds `VirtualScrollCapture`, moving scrollbar thumb rendering, infinite-scroll pattern generation, and cursor-gated `VirtualScrollInputDriver` in `crates/prism-sim-harness/src/lib.rs`; ran `cargo test -p prism-sim-harness --test quest_log_scan` (5/5 passed), `cargo test -p prism-core -p prism-sim-harness` (77/77 passed), and `cargo clippy -p prism-core -p prism-sim-harness --all-targets -- -D warnings` (0 warnings).
- **REFACTOR:** No further refactoring required — both production modules compiled cleanly on the first GREEN pass with zero Clippy warnings, zero `.unwrap()` in production code, and zero `std::thread::sleep`.

## Task Commits

Each TDD step was committed atomically:

1. **Task 1 RED: Add failing unit tests for Hexagonal QuestLogScanner coordinator** - `8a2f231` (test)
2. **Task 1 GREEN: Implement Hexagonal QuestLogScanner coordinator in prism-core** - `f2f4ac0` (feat)
3. **Task 2 RED: Add failing integration tests for virtual-scroll 8+ quest log scanning** - `8b18193` (test)
4. **Task 2 GREEN: Implement VirtualScrollCapture and VirtualScrollInputDriver in prism-sim-harness** - `91a1168` (feat)

## Files Created/Modified
- `crates/prism-core/src/quest_scanner.rs` - Hexagonal `QuestLogScanner` scroll coordinator, sanitized `QuestScanConfig`, `QuestScanReport`, `QuestScanOutcome`, path-free `QuestScanError`, non-scrollbar ROI hover helper, and 4 unit tests.
- `crates/prism-core/src/lib.rs` - Declared `pub mod quest_scanner;` and re-exported all public `quest_scanner` constants and types.
- `crates/prism-sim-harness/src/lib.rs` - Added reusable pure-BGRA `VirtualScrollViewport`, `VirtualScrollHandle`, `VirtualScrollCapture`, and `VirtualScrollInputDriver`.
- `crates/prism-sim-harness/tests/quest_log_scan.rs` - Added 5 end-to-end integration tests covering 10-quest virtual scroll-and-stitch, reset-to-top recovery, single-frame already-at-bottom plateau exit, non-plateauing `max_scroll_steps` ceiling, and pre-/mid-scroll `Stop`/`Pause`/`FocusLost`/`SimulatedPanic` zero-stuck-key invariants.

## Decisions Made
- Checked `RunSignal::interrupted_state()` before every capture, scroll, and OCR boundary and drained held inputs via `SafeInputController::release_all_held()` on every `Capture`, `Vision`, or `Input` error path so cancelled or errored scans never strand held keys or run unnecessary OCR (`PROHIB-04`, `T-02-19`).
- Synthesized the moving scrollbar thumb strictly inside the rightmost 5% of `panel_rect` in `VirtualScrollCapture` so the end-to-end test suite directly verifies `QuestLogStitcher`'s 9% `scrollbar_margin_frac` exclusion against real scrollbar motion (`D-13`, `D-14`).

## Deviations from Plan

None - plan executed exactly as written.

## Issues Encountered
- During Task 2 RED authoring, the initial integration test draft referenced `V1Bear::BuckoBee`/`V1Bear::RileyBee` instead of the canonical `V1Bear::GiftedBuckoBee`/`V1Bear::GiftedRileyBee` enum variants defined in `prism-vision::ocr::dictionary`; aligned immediately before confirming 5/5 RED assertion failures.
- In `VirtualScrollCapture::capture_client_frame`, writing to a 4-byte slice from `get_mut(idx..idx + 4)` required `px.copy_from_slice(&[236, 236, 236, 255])` rather than array deref assignment; fixed immediately before GREEN verification.

## User Setup Required

None - no external service configuration required. All tests run 100% offline.

## Next Phase Readiness
- The full Hexagonal Quest Log scanning stack (`prism-core::QuestLogScanner` + `SafeInputController` + `prism-vision::QuestLogStitcher` + `prism-sim-harness` virtual-scroll fixtures) is verified green and ready for Wave 7 real-`ocrs` multi-frame Quest Log fixture integration (`02-11`) and Phase 6's 8-bear quest orchestration (`QUST-01`..`QUST-05`).
- Zero file overlap with parallel Wave 6 Plan `02-09` (`perturb.rs`, `scrub.rs`, `prism-vision/src/lib.rs`, `perturb_and_scrub_unit.rs`).

## Self-Check: PASSED

- Verified all 4 files in `files_modified` exist on disk:
  - `crates/prism-core/src/quest_scanner.rs`
  - `crates/prism-core/src/lib.rs`
  - `crates/prism-sim-harness/src/lib.rs`
  - `crates/prism-sim-harness/tests/quest_log_scan.rs`
- Verified all 4 atomic TDD commits exist in `git log` with strict `feat(02-08):` descending from `test(02-08):` ancestry: `8a2f231`, `f2f4ac0`, `8b18193`, `91a1168`.
- Verified all plan-level verification gates exited 0:
  - `cargo test -p prism-sim-harness --test quest_log_scan` (5 passed, 0 failed)
  - `cargo test -p prism-core -p prism-sim-harness` (47 `prism-core` + 30 `prism-sim-harness` = 77 passed, 0 failed, including 10/10 `safety_boundaries`)
  - `cargo clippy -p prism-core -p prism-sim-harness --all-targets -- -D warnings` (0 errors, 0 clippy warnings)

---
*Phase: 02-dpi-aware-vision-pipeline-hud-detectors-offline-quest-ocr*
*Completed: 2026-12-31*
