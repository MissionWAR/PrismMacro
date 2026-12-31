---
phase: 02-dpi-aware-vision-pipeline-hud-detectors-offline-quest-ocr
plan: "06"
subsystem: vision-hud
tags: [rust, prism-vision, haste, death, disconnect-modal, ocr-gating, debounce, hysteresis, tdd]

requires:
  - phase: 02-dpi-aware-vision-pipeline-hud-detectors-offline-quest-ocr
    provides: "Plan 02-03 TextRecognizer/StubTextRecognizer seam and Plan 02-05 core non-OCR HUD detectors + stateless DefaultVisionPipeline<R> foundation"
provides:
  - "Zero-OCR buff-strip Haste lightning icon NCC + 1..=10 bitmap stack-badge NCC detector in crates/prism-vision/src/detectors/haste.rs (D-07, D-10, D-12)"
  - "Day/night character death detector combining four-edge red perimeter vignette dominance and top-right empty/red health bar chrome checks in crates/prism-vision/src/detectors/death.rs (D-07, D-10, D-12)"
  - "Sub-1 ms centered charcoal disconnect modal geometry gate, UTF-8 scalar-safe case-insensitive classify_disconnect_text, and modal-gated on-demand TextRecognizer orchestrator in crates/prism-vision/src/detectors/disconnect.rs (D-06, D-07, D-10, D-12, PROHIB-02, T-02-14)"
  - "Complete stateless DefaultVisionPipeline<R> wiring all 7 Phase 2 HUD & modal detectors in crates/prism-vision/src/detectors/mod.rs staying strictly under 5.0 ms/frame on non-modal 1080p frames (D-06, D-07, D-11, D-12)"
  - "Composable DebouncedVisionPipeline<P: VisionPipeline> decorator with configurable N-frame hysteresis on bag-full, is_dead, is_disconnected (+ disconnect_reason), and hive_prompt plus explicit reset() in crates/prism-vision/src/debounce.rs and lib.rs (D-11, T-02-15)"
  - "End-to-end integration test suite in crates/prism-vision/tests/hud_state_and_debounce.rs verifying Haste 1..=10, death, OCR call-count gating (0 non-modal / 1 modal), UTF-8 disconnect classification, single-frame non-latching, reset(), and < 5.0 ms non-modal latency (VISN-02)"
affects:
  - 02-08-fixture-perturbation-suite
  - 02-10-hud-fixture-corpus
  - 03-navigation-and-movespeed
  - 04-gathering-and-conversion
  - 05-death-recovery-and-auto-reconnect

actuals:
  tokens: 37500
  tasks: 3
  commits: 7

tech-stack:
  added: []
  patterns:
    - "Single-pass column-run yellow HSV pre-filter + yellow-chroma (`min(R, G) - B`) 1:1 padded 16x16 icon NCC+ZNCC and 10x10 stack-badge NCC isolating Haste lightning bolts from white digit overlays under < 0.5 ms in debug builds (D-07)"
    - "Sub-1 ms modal geometry gate (charcoal card interior + bright contrasting bottom button bar + dimmed 4-edge exterior backdrop ring) enforcing 0 OCR calls on non-modal ticks and strictly 1 OCR call on disconnect modal ticks (D-06, D-07, PROHIB-02, T-02-14)"
    - "Linear UTF-8 scalar-safe whitespace-collapsing ASCII-folding disconnect text classifier with digit-boundary matching prioritizing IdleKick ahead of generic kicked without regexes (D-10, VISN-02 encoding edge)"
    - "Composable symmetric N-frame hysteresis decorator (DebouncedVisionPipeline<P>) preserving inner VisionError propagation without mutating streaks and exposing explicit reset() for pause/resume/focus-loss transitions (D-11, T-02-15)"

key-files:
  created:
    - crates/prism-vision/src/detectors/haste.rs
    - crates/prism-vision/src/detectors/death.rs
    - crates/prism-vision/src/detectors/disconnect.rs
    - crates/prism-vision/src/debounce.rs
    - crates/prism-vision/tests/hud_state_and_debounce.rs
  modified:
    - crates/prism-vision/src/detectors/mod.rs
    - crates/prism-vision/src/lib.rs
    - crates/prism-vision/src/ocr/dictionary.rs

key-decisions:
  - "Extracted yellow-chroma intensity (`min(R, G) - B`) for 16x16 Haste lightning icon NCC so white bottom-right stack-badge digits (`1..=10`) vanish cleanly during icon matching while keeping standard luma grayscale for 10x10 badge classification."
  - "Padded both the 16x16 icon crop (18x18 at 1:1 scale) and 10x10 stack-badge crop (12x12 at 1:1 scale) so imageproc match_template preserves exact glyph scale while retaining +-1 px translation slack across 720p..4K."
  - "Replaced overlapping 31-window Haste pre-scan with a single strided column-run scan plus stack-allocated single-pass ZNCC on top-2 CCN peaks, cutting full 7-detector 1080p active-Haste debug latency from 15.91 ms/frame to < 5.0 ms/frame."
  - "Preserved full disconnect modal confidence when modal geometry fires even though Roblox dims primary HUD anchors behind the modal backdrop, while still applying anchor_loss_confidence_scale ceiling to all anchor-dependent HUD signals."

patterns-established:
  - "Modal-gated OCR contract: non-modal frames return Ok with 0 TextRecognizer calls; modal frames crop DisconnectModalText once, fail closed on VisionError::ModelIntegrityMismatch, and degrade safely to is_disconnected=true + DisconnectReason::Unknown on transient OCR/load errors."
  - "Symmetric N-frame BoolHysteresis + enum candidate hysteresis in DebouncedVisionPipeline<P> guaranteeing N == 1 (DebounceConfig::disabled()) is an exact pass-through and N > 1 never prematurely latches on a single frame."

requirements-completed:
  - VISN-02

coverage:
  - id: D1
    description: "Zero-OCR Haste buff stack detector (0..=10) scanning BuffStrip via yellow HSV pre-filtering, 16x16 lightning icon NCC+ZNCC, and 10x10 stack-badge bitmap NCC across resolutions, DPI scales, and day/night lighting (detectors/haste.rs)"
    requirement: "VISN-02"
    verification:
      - kind: unit
        ref: "crates/prism-vision/src/detectors/haste.rs#detects_haste_stacks_1_to_10_and_bare_tile_across_dpi_slots_and_day_night"
        status: pass
      - kind: unit
        ref: "crates/prism-vision/src/detectors/haste.rs#rejects_non_haste_buffs_uniform_screens_1x1_and_scales_confidence_on_anchor_loss"
        status: pass
    human_judgment: false
  - id: D2
    description: "Day/night character death detector combining four-edge red perimeter vignette dominance with top-right empty/red health bar chrome verification while ignoring Rose/Pepper red foliage, uniform screens, and 1x1 frames (detectors/death.rs)"
    requirement: "VISN-02"
    verification:
      - kind: unit
        ref: "crates/prism-vision/src/detectors/death.rs#detects_day_and_night_character_death_and_ignores_rose_pepper_field_scenery"
        status: pass
      - kind: unit
        ref: "crates/prism-vision/src/detectors/death.rs#rejects_uniform_screens_and_1x1_frames_and_scales_confidence_on_anchor_loss"
        status: pass
    human_judgment: false
  - id: D3
    description: "Sub-1 ms centered charcoal disconnect modal geometry gate, UTF-8 scalar-safe case-insensitive classify_disconnect_text, and modal-gated on-demand TextRecognizer orchestrator with fail-closed integrity checking and safe transient fallback (detectors/disconnect.rs)"
    requirement: "VISN-02"
    verification:
      - kind: unit
        ref: "crates/prism-vision/src/detectors/disconnect.rs#non_modal_frames_overlays_dark_scenes_blanks_and_1x1_invoke_zero_ocr"
        status: pass
      - kind: unit
        ref: "crates/prism-vision/src/detectors/disconnect.rs#disconnect_modal_triggers_single_ocr_call_across_dpi_and_maps_reason"
        status: pass
      - kind: unit
        ref: "crates/prism-vision/src/detectors/disconnect.rs#classify_disconnect_text_handles_codes_keywords_priority_utf8_and_empty"
        status: pass
      - kind: unit
        ref: "crates/prism-vision/src/detectors/disconnect.rs#disconnect_ocr_integrity_mismatch_fails_closed_while_transient_errors_degrade_safely"
        status: pass
    human_judgment: false
  - id: D4
    description: "Complete stateless DefaultVisionPipeline<R> wiring all 7 Phase 2 HUD/modal detectors, composable DebouncedVisionPipeline<P> with N-frame hysteresis & reset(), and end-to-end integration verification of PROHIB-02 OCR gating, VISN-02 empty/encoding edges, and < 5.0 ms non-modal 1080p latency (detectors/mod.rs, debounce.rs, lib.rs, tests/hud_state_and_debounce.rs)"
    requirement: "VISN-02"
    verification:
      - kind: integration
        ref: "crates/prism-vision/tests/hud_state_and_debounce.rs#full_stateless_pipeline_enforces_modal_ocr_gating_extracts_all_signals_and_meets_5ms_budget"
        status: pass
      - kind: integration
        ref: "crates/prism-vision/tests/hud_state_and_debounce.rs#debounced_pipeline_enforces_single_frame_non_latching_and_n_frame_hysteresis"
        status: pass
      - kind: integration
        ref: "crates/prism-vision/tests/hud_state_and_debounce.rs#debounced_pipeline_reset_clears_partial_streaks_and_latched_state"
        status: pass
      - kind: integration
        ref: "crates/prism-vision/tests/hud_state_and_debounce.rs#debounce_config_sanitizes_zero_counts_supports_disabled_and_preserves_streaks_on_error"
        status: pass
      - kind: other
        ref: "cargo test -p prism-vision && cargo clippy -p prism-vision --all-targets -- -D warnings && cargo test -p prism-sim-harness --test safety_boundaries"
        status: pass
    human_judgment: false

duration: 18min
completed: 2026-12-31
status: complete
---

# Phase 2 Plan 06: Secondary HUD Detectors, Modal-Gated Disconnect OCR & `DebouncedVisionPipeline` Summary

**Zero-OCR Haste `0..=10` stack and day/night character death detectors, sub-1 ms modal-gated on-demand disconnect OCR with UTF-8 classification, full 7-detector stateless `DefaultVisionPipeline<R>` under 5 ms/frame, and composable N-frame `DebouncedVisionPipeline<P>` with `reset()`**

## Performance

- **Duration:** 18 min
- **Started:** 2026-12-31T22:18:15Z
- **Completed:** 2026-12-31T22:36:15Z
- **Tasks:** 3 (7 atomic TDD RED → GREEN → REFACTOR commits)
- **Files modified:** 8

## Accomplishments
- Implemented the zero-OCR Haste buff stack detector (`crates/prism-vision/src/detectors/haste.rs`) using single-pass yellow-bright HSV column-run pre-filtering, yellow-chroma `16x16` lightning-bolt icon NCC+ZNCC, and `10x10` bitmap stack-badge NCC returning exact `haste_stacks` (`0..=10`) across `720p`/`1080p`/`1440p@1.5` and day/night palettes while rejecting non-Haste buffs, uniform screens, and `1x1` frames (`D-07`, `D-10`, `D-12`).
- Implemented the day/night character death detector (`crates/prism-vision/src/detectors/death.rs`) combining four-edge red perimeter vignette dominance with top-right empty/red health bar chrome contrast checks while ignoring healthy Rose/Pepper red field scenery, uniform solid screens (including flat red), and `1x1` frames (`D-07`, `D-10`, `D-12`).
- Implemented the sub-1 ms Roblox disconnect modal geometry gate, linear UTF-8 scalar-safe case-insensitive `classify_disconnect_text` classifier (prioritizing `IdleKick` ahead of generic `kicked`, enforcing ASCII digit boundaries, and handling empty/multi-byte UTF-8 text without regexes), and modal-gated `detect_disconnect_modal` invoking `TextRecognizer` strictly once ONLY when modal geometry fires (`D-06`, `D-07`, `D-10`, `D-12`, `PROHIB-02`, `T-02-14`).
- Wired all 7 Phase 2 HUD and modal detectors into stateless `DefaultVisionPipeline<R>` (`crates/prism-vision/src/detectors/mod.rs`), built composable `DebouncedVisionPipeline<P>` with configurable symmetric N-frame hysteresis (`bag_full`, `is_dead`, `is_disconnected` + `disconnect_reason`, `hive_prompt`) and `reset()` (`crates/prism-vision/src/debounce.rs`, `crates/prism-vision/src/lib.rs`), and verified the complete contract plus `< 5.0 ms` non-modal 1080p hot-path budget in `crates/prism-vision/tests/hud_state_and_debounce.rs` (`D-11`, `T-02-15`, `VISN-02`).

## TDD Cycle Evidence

- **Task 1 (RED → GREEN):**
  - RED (`62ce8ab`): Added stub `detect_haste_stacks` and `detect_character_death` plus 4 unit tests covering multi-DPI/day-night Haste `1..=10` stacks & bare tile, non-Haste/uniform/`1x1`/anchor-loss rejection, day/night character death vs Rose/Pepper scenery, and uniform/`1x1`/anchor-loss checks; confirmed compilation and 4 behavioral assertion failures.
  - GREEN (`760f9be`): Implemented `detectors/haste.rs` (1:1 padded yellow-chroma `16x16` icon NCC+ZNCC and `10x10` stack-badge NCC) and `detectors/death.rs` (4-edge red vignette + exterior-margin health bar chrome verification); all 12 detector unit tests passed with 0 Clippy warnings.
- **Task 2 (RED → GREEN):**
  - RED (`733e5bf`): Added stub `detect_disconnect_modal_geometry`, `classify_disconnect_text`, and `detect_disconnect_modal` plus 4 unit tests covering zero-OCR non-modal rejection, single-call modal OCR across DPI scales, UTF-8/case/whitespace/priority classification, and `ModelIntegrityMismatch` fail-closed vs transient fallback; confirmed compilation and 3 behavioral assertion failures.
  - GREEN (`9778ae9`): Implemented `detectors/disconnect.rs`; all 4 disconnect unit tests passed on the first run (`0.24s`) with 0 Clippy warnings.
- **Task 3 (RED → GREEN → REFACTOR):**
  - RED (`477a9aa`): Added stub `DebouncedVisionPipeline<P>` (pass-through + no-op `reset()`), re-exports in `lib.rs`, and 4 integration tests in `tests/hud_state_and_debounce.rs`; confirmed compilation and 4/4 integration assertion failures.
  - GREEN (`0a8f96c`): Wired Haste, death, and modal-gated disconnect into `DefaultVisionPipeline::analyze` and implemented symmetric N-frame `DebouncedVisionPipeline<P>` with `reset()`; all functional assertions passed and exposed a debug-mode active-Haste latency of `15.91 ms/frame` against the `5.0 ms` hot-path budget.
  - REFACTOR (`8fecb28`): Refactored `detectors/haste.rs` to single-pass column-run yellow scanning, integer-decimated ROI extraction, and zero-allocation single-pass ZNCC on top-2 CCN peaks (cutting `hud_state_and_debounce` total runtime to `0.16s` and active-Haste 1080p latency strictly `< 5.0 ms/frame`), and auto-fixed `ocr/dictionary.rs`'s `parse_progress_counts` allocation bottleneck under 43-test parallel execution; all 52 `prism-vision` tests, `clippy --all-targets -- -D warnings`, and 10 `safety_boundaries` tests passed cleanly.

## Task Commits

Each TDD phase was committed atomically:

1. **Task 1 RED: Haste stack and character death detector tests** - `62ce8ab` (test)
2. **Task 1 GREEN: Zero-OCR Haste stack and day/night character death detectors** - `760f9be` (feat)
3. **Task 2 RED: Disconnect modal gate and UTF-8 classifier tests** - `733e5bf` (test)
4. **Task 2 GREEN: Sub-1 ms disconnect modal gate and on-demand OCR classifier** - `9778ae9` (feat)
5. **Task 3 RED: Full pipeline and DebouncedVisionPipeline integration tests** - `477a9aa` (test)
6. **Task 3 GREEN: DefaultVisionPipeline wiring and DebouncedVisionPipeline with reset()** - `0a8f96c` (feat)
7. **Task 3 REFACTOR: Haste hot-path optimization and zero-allocation dictionary numeric parser** - `8fecb28` (refactor)

## Files Created/Modified
- `crates/prism-vision/src/detectors/haste.rs` - Zero-OCR buff-strip Haste lightning icon NCC+ZNCC (`HASTE_ICON_TEMPLATE_16X16`) and `1..=10` stack-badge bitmap NCC (`STACK_BADGE_TEMPLATES_10X10`) detector.
- `crates/prism-vision/src/detectors/death.rs` - Day/night character death detector combining four-edge red perimeter vignette dominance and top-right empty/red health bar chrome checks.
- `crates/prism-vision/src/detectors/disconnect.rs` - Sub-1 ms centered charcoal modal geometry gate, linear UTF-8 scalar-safe `classify_disconnect_text`, and modal-gated on-demand `TextRecognizer` detector.
- `crates/prism-vision/src/detectors/mod.rs` - Complete stateless `DefaultVisionPipeline<R>` wiring all 7 Phase 2 HUD & modal detectors with modal-gated OCR.
- `crates/prism-vision/src/debounce.rs` - Composable `DebouncedVisionPipeline<P>` decorator with `DEFAULT_BAG_FULL_THRESHOLD_PCT`, `DebounceConfig`, symmetric N-frame hysteresis, error-safe streak preservation, and `reset()`.
- `crates/prism-vision/src/lib.rs` - Exposed `pub mod debounce;` and re-exported Wave 4 debounce and detector DTOs/functions.
- `crates/prism-vision/tests/hud_state_and_debounce.rs` - End-to-end integration test suite covering full 7-detector pipeline, `PROHIB-02` OCR call-count invariants (`0` vs `1`), UTF-8 disconnect classification, `< 5.0 ms` non-modal 1080p budget, single-frame non-latching, N-frame hysteresis, `reset()`, and error propagation.
- `crates/prism-vision/src/ocr/dictionary.rs` - Auto-fixed `parse_numeric_token_inner` and `parse_progress_counts` to accumulate digits via `checked_mul`/`checked_add` without per-slash `String` allocations and exit early when no ASCII digits exist.

## Decisions Made
- Used yellow-chroma grayscale (`min(R, G) - B`) for Haste `16x16` icon matching so bright white `1..=10` stack badges in the bottom-right corner never degrade lightning icon NCC scores.
- Used 1:1 scale padded search crops (`18x18` for `16x16` icon, `12x12` for `10x10` badge) so `imageproc::template_matching::match_template` matches at exact template scale with `+-1 px` shift tolerance across `720p..4K`.
- Preserved full modal disconnect confidence when `detect_disconnect_modal` fires (since Roblox intentionally dims primary HUD anchors behind the modal overlay) while enforcing `anchor_loss_confidence_scale` on all anchor-dependent HUD signals.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] Eliminated per-slash heap allocations in `QuestDictionary::parse_progress_counts` causing flaky 50 ms timing failures under 43-test parallel execution**
- **Found during:** Task 3 GREEN (`cargo test -p prism-vision` full suite verification)
- **Issue:** Adding Wave 4's unit tests expanded the `prism-vision` unit test binary to 43 parallel tests; under full-suite Windows CPU/allocator contention, `ocr::dictionary::tests::parse_progress_counts_sanitizes_ocr_digits_handles_utf8_and_prevents_redos_or_overflow` exceeded its `< 50 ms` wall-clock budget (`56–177 ms`) because `parse_numeric_token_inner` allocated a `String` twice for every `/` in `"/,".repeat(5_000)` (10,000 heap allocations) even though the input contained zero ASCII digits.
- **Fix:** Replaced `String` accumulation in `parse_numeric_token_inner` with zero-allocation `checked_mul(10)` + `checked_add` integer accumulation, and added an O(N) early exit in `parse_progress_counts` when `!line.bytes().any(|b| b.is_ascii_digit())` (mathematically invariant since `parse_progress_counts` already requires at least one ASCII digit across left/right tokens).
- **Files modified:** `crates/prism-vision/src/ocr/dictionary.rs`
- **Verification:** `cargo test -p prism-vision` passed 52/52 tests cleanly (`43` unit + `3` `hud_core_detectors` + `4` `hud_state_and_debounce` + `2` `ocr_engine`), with `ocr::dictionary::tests` completing in `< 1 ms`.
- **Committed in:** `8fecb28`

---

**Total deviations:** 1 auto-fixed (1 Rule 1 bug)
**Impact on plan:** Eliminated a real debug-mode allocation bottleneck in adversarial progress scanning without altering any public API or parsing semantics. Zero scope creep.

## Issues Encountered
- Initial unpadded `18x18` / `12x12` resize in `detectors/haste.rs` introduced an 11–17% template scale mismatch that dropped stack-`10` `icon_ncc` to `0.61` and shifted badge crops; switching to 1:1 scale padded search crops and yellow-chroma (`min(R, G) - B`) icon extraction resolved both cleanly.
- Initial debug-mode full 7-detector active-Haste `1080p` benchmark averaged `15.91 ms/frame` due to 31 overlapping pre-filter windows and unoptimized multi-pass ZNCC; refactoring to a single strided column-run yellow scan + stack-allocated single-pass ZNCC brought active-Haste `1080p` latency strictly below `< 5.0 ms/frame`.
- Clippy flagged `clippy::too_many_arguments` (8/7) on the test helper `build_farming_frame` in `tests/hud_state_and_debounce.rs`; grouped parameters into `FarmingFrameSpec` for a 0-warning Clippy pass.

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness
- Complete `VISN-02` HUD perception pipeline (`anchors`, `pollen`, `hive_prompt`, `hive_balloon`, `haste_stacks`, `is_dead`, modal-gated `is_disconnected` + `disconnect_reason`) and composable `DebouncedVisionPipeline<P>` with `reset()` are verified green offline.
- Ready for Wave 5 `QuestLogStitcher` (`02-07`), Wave 6 `QuestLogScanner` (`02-08`) + Perturbation/PII Scrub (`02-09`), and Wave 7 HUD/Quest fixture verification suites (`02-10`, `02-11`).

## Self-Check: PASSED

- Verified all 7 planned files in `files_modified` (plus Rule 1 auto-fix `ocr/dictionary.rs`) exist on disk:
  - `crates/prism-vision/src/detectors/haste.rs`
  - `crates/prism-vision/src/detectors/death.rs`
  - `crates/prism-vision/src/detectors/disconnect.rs`
  - `crates/prism-vision/src/detectors/mod.rs`
  - `crates/prism-vision/src/debounce.rs`
  - `crates/prism-vision/src/lib.rs`
  - `crates/prism-vision/tests/hud_state_and_debounce.rs`
  - `crates/prism-vision/src/ocr/dictionary.rs`
- Verified all 7 atomic TDD commits exist in `git log` with strict `feat(02-06):` descending from `test(02-06):` ancestry: `62ce8ab`, `760f9be`, `733e5bf`, `9778ae9`, `477a9aa`, `0a8f96c`, `8fecb28`.
- Verified all verification commands exited 0:
  - `cargo test -p prism-vision --test hud_state_and_debounce` (4 passed, 0 failed, 0.16s)
  - `cargo test -p prism-vision` (43 unit + 3 hud_core_detectors + 4 hud_state_and_debounce + 2 ocr_engine = 52 passed, 0 failed)
  - `cargo clippy -p prism-vision --all-targets -- -D warnings` (0 errors, 0 Clippy warnings)
  - `cargo test -p prism-sim-harness --test safety_boundaries` (10 passed, 0 failed)

---
*Phase: 02-dpi-aware-vision-pipeline-hud-detectors-offline-quest-ocr*
*Completed: 2026-12-31*
