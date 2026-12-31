---
phase: 02-dpi-aware-vision-pipeline-hud-detectors-offline-quest-ocr
plan: "07"
subsystem: vision-quest-log
tags: [rust, prism-vision, quest-log, ncc-stitching, plateau-detection, visual-progress-bar, lossless-parsing, tdd]

requires:
  - phase: 02-dpi-aware-vision-pipeline-hud-detectors-offline-quest-ocr
    provides: "Plan 02-03 TextRecognizer/StubTextRecognizer seam and QuestDictionary normalizer, and Plan 02-06 full prism-vision HUD/debounce pipeline foundation"
provides:
  - "Pure, input-free scrollbar-excluded Quest Panel cropper (`crop_quest_panel_excluding_scrollbar`), frame-diff MAD bottom-plateau detector (`panel_crop_mad`, `is_panel_crop_plateau`), 1D vertical row-signature NCC + strided 2D verification seam matcher (`compute_row_signature`, `find_vertical_seam_ncc`), and OOM-bounded continuous RGB strip stitcher (`stitch_panel_crops`, `QuestStitchConfig`) in crates/prism-vision/src/quest_log.rs (D-13, D-14, PROHIB-04, T-02-16)"
  - "Y-band HSV green progress-bar cue sampler (`measure_visual_progress_bar`) and strict partial-count non-completion guard preventing partial objectives like `49,999 / 50,000` from ever completing even at 99.5% green fill or spurious `Complete!` markers (D-16, PROHIB-03, T-02-17)"
  - "Lossless `ParsedQuestLog`, `ParsedQuest`, `ParsedObjective`, and `QuestLogStitcher<R: TextRecognizer>` retaining all 8 `KnownV1(V1Bear)` bears, `Other(String)` NPCs (Spirit Bear, Onett, unknown event bears, multi-byte UTF-8 headers), `unrecognized = true` future update lines, `orphan_lines`, and fuzzy fallback-split deduplication in crates/prism-vision/src/quest_log.rs and crates/prism-vision/src/lib.rs (D-13, D-14, D-15, D-16, VISN-03)"
  - "End-to-end integration test suite in crates/prism-vision/tests/quest_stitcher.rs proving 4-frame 11-quest overlapping NCC stitching, scrollbar-excluded bottom plateau detection, OOM bounds, partial-count non-completion protection, lossless bear/line retention, fallback dedup, and empty/UTF-8 edge cases (VISN-03)"
affects:
  - 02-08-quest-log-scanner
  - 02-11-quest-ocr-fixture-corpus
  - 06-8-bear-quest-engine
  - 07-quest-progress-ui

actuals:
  tokens: 28500
  tasks: 2
  commits: 4

tech-stack:
  added: []
  patterns:
    - "Scrollbar-excluded Quest Panel cropping (`scrollbar_margin_frac = 0.09`) prior to both MAD plateau checks and vertical NCC stitching so moving scrollbar thumbs never corrupt seam alignment or scroll-bottom termination (D-13, D-14)"
    - "Two-stage vertical seam alignment: 1D row luminance+gradient signature zero-mean NCC top-4 candidates verified by strided 2D grayscale zero-mean NCC (`min(ncc_1d, ncc_2d)`), falling back cleanly to segmented fuzzy text dedup on non-overlapping jumps (D-14)"
    - "Hard pre-allocation OOM DoS ceilings (`max_frames <= 64`, default `32`; `max_stitched_height_px <= 6144`) with explicit `frames_truncated` and `height_capped` telemetry flags (T-02-16)"
    - "Strict numeric precedence for completion (`current < target => is_complete == false`, `ready_for_turn_in` requires `!objectives.is_empty()` and all `is_complete && !unrecognized`) paired with lossless `KnownV1` / `Other(String)` / `unrecognized` / `orphan_lines` retention (D-15, D-16, PROHIB-03, T-02-17)"

key-files:
  created:
    - crates/prism-vision/src/quest_log.rs
    - crates/prism-vision/tests/quest_stitcher.rs
  modified:
    - crates/prism-vision/src/lib.rs

key-decisions:
  - "Verified top-4 1D row-signature NCC candidates with a fast strided 2D grayscale zero-mean NCC (`score = min(ncc_1d, ncc_2d)`) so distinct quest cards with coincidental row-mean profiles cannot false-stitch while uniform blank overlaps return `None` without `NaN`."
  - "Counted alphabetic words separately from decorative Unicode symbols in `detect_unknown_other_bear_header` so multi-byte UTF-8 headers like `Étoile — Bear ✨` preserve cleanly as `QuestBearId::Other(String)` without misclassifying action-verb objectives."
  - "Matched duplicate objectives across fallback-split segments using both `normalized_description` and `raw_ocr_text` fuzzy similarity gated on compatible numeric `(current, target)` counts, preventing accidental merging of distinct objectives with different targets."

patterns-established:
  - "Pure perception Quest Log contract: `QuestLogStitcher<R>` inside `prism-vision` owns zero `InputDriver`, `ScreenCapture`, Win32, or sleep dependencies (`PROHIB-04`) and exposes `is_bottom_plateau` and `stitch_and_parse_frames` directly for `prism-core::quest_scanner::QuestLogScanner`."
  - "Lossless Quest Log quarantine safety: unknown future event bears, `unrecognized = true` objective rows, and headerless `orphan_lines` are never dropped, and `ready_for_turn_in` stays `false` whenever any objective is incomplete or unrecognized."

requirements-completed:
  - VISN-03

coverage:
  - id: D1
    description: "Scrollbar-excluded Quest Panel cropping (`crop_quest_panel_excluding_scrollbar`), frame-diff MAD bottom-plateau detection (`panel_crop_mad`, `is_panel_crop_plateau`), 1D+2D vertical NCC seam alignment (`compute_row_signature`, `find_vertical_seam_ncc`), and OOM-bounded continuous RGB strip stitching (`stitch_panel_crops`, `QuestStitchConfig`) in crates/prism-vision/src/quest_log.rs (D-13, D-14, PROHIB-04, T-02-16)"
    requirement: "VISN-03"
    verification:
      - kind: unit
        ref: "crates/prism-vision/src/quest_log.rs#crop_quest_panel_validates_frame_excludes_scrollbar_and_handles_1x1"
        status: pass
      - kind: unit
        ref: "crates/prism-vision/src/quest_log.rs#panel_crop_mad_and_plateau_ignore_scrollbar_motion_and_reject_mismatches"
        status: pass
      - kind: unit
        ref: "crates/prism-vision/src/quest_log.rs#vertical_ncc_recovers_exact_shift_stitches_continuous_strip_and_rejects_flat_blanks"
        status: pass
      - kind: unit
        ref: "crates/prism-vision/src/quest_log.rs#stitch_panel_crops_handles_empty_single_fallback_split_plateau_and_oom_caps"
        status: pass
    human_judgment: false
  - id: D2
    description: "Y-band HSV green progress-bar cue sampler (`measure_visual_progress_bar`) and strict `current < target` partial-count non-completion guard preventing `49,999 / 50,000` objectives from marking complete or ready_for_turn_in even with 99.5% green fill or `Complete!` cues (D-16, PROHIB-03, T-02-17)"
    requirement: "VISN-03"
    verification:
      - kind: integration
        ref: "crates/prism-vision/tests/quest_stitcher.rs#visual_progress_bar_pairing_and_partial_count_non_completion_guard"
        status: pass
    human_judgment: false
  - id: D3
    description: "Lossless `ParsedQuestLog`, `ParsedQuest`, `ParsedObjective`, and pure `QuestLogStitcher<R>` preserving all 8 `KnownV1` bears, `Other(String)` bears, `unrecognized` future BSS update lines, quarantine keywords, and hybrid fallback-split fuzzy deduplication with public `lib.rs` re-exports (D-13..D-16, PROHIB-03, PROHIB-04, T-02-16, T-02-17)"
    requirement: "VISN-03"
    verification:
      - kind: integration
        ref: "crates/prism-vision/tests/quest_stitcher.rs#stitches_4_overlapping_frames_preserving_10_plus_quests_known_v1_other_and_unrecognized"
        status: pass
      - kind: integration
        ref: "crates/prism-vision/tests/quest_stitcher.rs#hybrid_fallback_split_deduplicates_noisy_bear_headers_and_objectives"
        status: pass
    human_judgment: false
  - id: D4
    description: "Empty/0-frame/1-frame/blank-panel/missing-count resilience, headerless `orphan_lines` retention, UTF-8 char-boundary safety on multi-byte headers and objectives, and full `prism-vision` / Clippy / `safety_boundaries` verification (VISN-03 empty & encoding edges, PROHIB-04)"
    requirement: "VISN-03"
    verification:
      - kind: integration
        ref: "crates/prism-vision/tests/quest_stitcher.rs#handles_empty_degenerate_orphan_and_multibyte_utf8_inputs_purely"
        status: pass
      - kind: other
        ref: "cargo test -p prism-vision --test quest_stitcher && cargo test -p prism-vision && cargo clippy -p prism-vision --all-targets -- -D warnings && cargo test -p prism-sim-harness --test safety_boundaries"
        status: pass
    human_judgment: false

duration: 10min
completed: 2026-12-31
status: complete
---

# Phase 2 Plan 07: Pure `QuestLogStitcher`, 1D Vertical NCC Strip Stitching & Lossless `ParsedQuestLog` Summary

**Pure, input-free scrollbar-excluded Quest Panel cropper, MAD bottom-plateau detector, 1D+2D vertical NCC continuous strip stitcher with OOM guards, Y-band green-bar cue pairing with `49,999 / 50,000` non-completion protection, and lossless `ParsedQuestLog` parser inside `prism-vision`**

## Performance

- **Duration:** 10 min
- **Started:** 2026-12-31T22:37:45Z
- **Completed:** 2026-12-31T22:47:30Z
- **Tasks:** 2 (4 strict TDD RED → GREEN commits)
- **Files modified:** 3

## Accomplishments
- Implemented scrollbar-excluded Quest Panel cropping (`crop_quest_panel_excluding_scrollbar`), frame-diff MAD bottom-plateau detection (`panel_crop_mad`, `is_panel_crop_plateau`), 1D row luminance+gradient signature NCC verified by strided 2D grayscale NCC (`compute_row_signature`, `find_vertical_seam_ncc`), and OOM-bounded strip stitching (`stitch_panel_crops`, `QuestStitchConfig`) in `crates/prism-vision/src/quest_log.rs` (`D-13`, `D-14`, `PROHIB-04`, `T-02-16`).
- Implemented Y-band HSV green progress-bar fill measurement (`measure_visual_progress_bar`) and strict partial-count precedence (`compute_objective_is_complete`) ensuring partial numeric objectives such as `49,999 / 50,000` are never marked `is_complete == true` or `ready_for_turn_in == true` even with a `99.5%` green bar or trailing `Complete!` marker (`D-16`, `PROHIB-03`, `T-02-17`).
- Implemented lossless `ParsedObjective`, `ParsedQuest`, `ParsedQuestLog`, and pure `QuestLogStitcher<R: TextRecognizer>` (plus public `lib.rs` re-exports) preserving all 8 `KnownV1(V1Bear)` bears, `Other(String)` NPCs (`Spirit Bear`, `Onett`, unknown event bears), `unrecognized = true` future BSS update lines, quarantine keywords, and hybrid fallback-split fuzzy bear/objective deduplication (`D-13`..`D-16`, `PROHIB-03`, `PROHIB-04`).
- Verified empty/0-frame/1-frame/uniform-blank/missing-numeric-count resilience, `orphan_lines` capture, multi-byte UTF-8 char-boundary safety (`Étoile — Bear ✨`, emoji/accented objectives), and full `prism-vision` (60/60 tests), Clippy (`-D warnings`), and `safety_boundaries` (10/10 tests) compliance in `crates/prism-vision/tests/quest_stitcher.rs` (`VISN-03`).

## TDD Cycle Evidence

- **Task 1 (RED → GREEN):**
  - RED (`7165162`): Added `pub mod quest_log;` and stubbed Task 1 symbols in `crates/prism-vision/src/quest_log.rs` with 4 unit tests covering frame validation + scrollbar exclusion + `1x1` clamping, MAD bottom plateau immunity to scrollbar motion, 4-frame `260x840` 1D vertical NCC stitching + flat-blank `None` rejection, and empty/single/fallback-split/plateau/`max_frames`/`max_stitched_height_px` OOM bounds; confirmed compilation and 4/4 behavioral assertion failures.
  - GREEN (`35bfed7`): Implemented scrollbar-excluded cropping, MAD plateau detection, 1D row-signature + strided 2D verification NCC seam matching, and checked-allocation bounded strip stitching; all 4 unit tests passed (`0.82s`) with 0 Clippy warnings.
- **Task 2 (RED → GREEN):**
  - RED (`6104dd1`): Added stubbed `ParsedObjective`, `ParsedQuest`, `ParsedQuestLog`, `measure_visual_progress_bar`, and `QuestLogStitcher<R>`, wired `lib.rs` re-exports, and created 4 integration tests in `crates/prism-vision/tests/quest_stitcher.rs`; confirmed compilation and 4/4 integration test failures on behavioral assertions.
  - GREEN (`078199f`): Implemented HSV Y-band `measure_visual_progress_bar`, strict partial-count `compute_objective_is_complete`, UTF-8-safe `detect_unknown_other_bear_header`, `QuestLogStitcher<R>` with fuzzy bear/objective deduplication, and cleaned 2 minor Clippy lints in `tests/quest_stitcher.rs` (`as_chunks_mut::<4>().0`, `std::slice::from_ref`); all 4 `quest_stitcher` integration tests, all 60 `prism-vision` tests, `cargo clippy -p prism-vision --all-targets -- -D warnings`, and all 10 `safety_boundaries` tests passed cleanly.

## Task Commits

Each TDD phase was committed atomically:

1. **Task 1 RED: Quest Panel crop, MAD plateau, and 1D vertical NCC unit tests** - `7165162` (test)
2. **Task 1 GREEN: Scrollbar-excluded Quest Panel crop, MAD plateau, and 1D vertical NCC stitcher** - `35bfed7` (feat)
3. **Task 2 RED: QuestLogStitcher, visual progress bar, and lossless ParsedQuestLog integration tests** - `6104dd1` (test)
4. **Task 2 GREEN: Visual progress bar cue pairing, lossless ParsedQuestLog, and pure QuestLogStitcher** - `078199f` (feat)

## Files Created/Modified
- `crates/prism-vision/src/quest_log.rs` - Pure input-free `QuestLogStitcher<R>`, `QuestStitchConfig`, scrollbar-excluded Quest Panel cropper, frame-diff MAD plateau detector, 1D+2D vertical NCC strip stitcher with OOM bounds, HSV Y-band visual green-bar sampler, fuzzy bear/objective deduplicator, and lossless `ParsedQuestLog` DTOs.
- `crates/prism-vision/src/lib.rs` - Declared `pub mod quest_log;` and re-exported all Wave 5 Quest Log stitching and `ParsedQuestLog` symbols.
- `crates/prism-vision/tests/quest_stitcher.rs` - Integration tests covering visual green-bar pairing + `49,999 / 50,000` non-completion guard, 4-frame 11-quest overlapping NCC stitching + scrollbar-excluded plateau + OOM truncation, fallback-split fuzzy deduplication, and empty/degenerate/orphan/multi-byte UTF-8 inputs.

## Decisions Made
- Combined 1D row-signature NCC top-4 candidate selection with strided 2D grayscale zero-mean NCC (`min(ncc_1d, ncc_2d)`) so distinct quest cards with similar row means cannot false-match while uniform blank overlaps cleanly return `None`.
- Counted alphabetic words separately from decorative Unicode punctuation/emoji in `detect_unknown_other_bear_header` so multi-byte UTF-8 non-v1 headers (`Étoile — Bear ✨`) are preserved losslessly without misclassifying action-verb objectives.
- Gated fallback-split objective deduplication on identical `(current, target)` counts alongside `QuestDictionary::is_duplicate_line` over both `normalized_description` and `raw_ocr_text` so distinct objectives with different targets never collapse together.

## Deviations from Plan

None - plan executed exactly as written.

## Issues Encountered
- Clippy (`-D warnings`) flagged 2 test-helper style lints in `crates/prism-vision/tests/quest_stitcher.rs` (`clippy::chunks_exact_to_as_chunks` and `clippy::cloned_ref_to_slice_refs`); updated both to `as_chunks_mut::<4>().0` and `std::slice::from_ref(&blank_frame)` before the Task 2 GREEN commit for a 0-warning pass.

## User Setup Required

None - no external service configuration required. All tests run 100% offline.

## Next Phase Readiness
- Pure, input-free `QuestLogStitcher<R>`, `ParsedQuestLog`, and `is_bottom_plateau` are verified green and ready for direct consumption by Wave 6 `prism-core::quest_scanner::QuestLogScanner` (`02-08`), Wave 7 real-`ocrs` 8+ quest fixture regression tests (`02-11`), Phase 6's 3-tier safety quarantine (`QUST-05`), and Phase 7's Quest Progress UI cards.

## Self-Check: PASSED

- Verified all 3 files in `files_modified` exist on disk:
  - `crates/prism-vision/src/quest_log.rs`
  - `crates/prism-vision/src/lib.rs`
  - `crates/prism-vision/tests/quest_stitcher.rs`
- Verified all 4 atomic TDD commits exist in `git log` with strict `feat(02-07):` descending from `test(02-07):` ancestry: `7165162`, `35bfed7`, `6104dd1`, `078199f`.
- Verified non-comment production code in `crates/prism-vision/src/quest_log.rs` contains zero `InputDriver`, `ScreenCapture`, `std::thread::sleep`, `windows::`, or `.unwrap()` occurrences (`PROHIB-04`).
- Verified all verification commands exited 0:
  - `cargo test -p prism-vision --test quest_stitcher` (4 passed, 0 failed)
  - `cargo test -p prism-vision` (47 unit + 3 `hud_core_detectors` + 4 `hud_state_and_debounce` + 2 `ocr_engine` + 4 `quest_stitcher` = 60 passed, 0 failed)
  - `cargo clippy -p prism-vision --all-targets -- -D warnings` (0 errors, 0 Clippy warnings)
  - `cargo test -p prism-sim-harness --test safety_boundaries` (10 passed, 0 failed)

---
*Phase: 02-dpi-aware-vision-pipeline-hud-detectors-offline-quest-ocr*
*Completed: 2026-12-31*
