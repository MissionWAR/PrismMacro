---
phase: 02-dpi-aware-vision-pipeline-hud-detectors-offline-quest-ocr
plan: "05"
subsystem: vision-hud
tags: [rust, prism-vision, hud-detectors, hsv, ncc, imageproc, dpi, stateless-pipeline, tdd]

requires:
  - phase: 02-dpi-aware-vision-pipeline-hud-detectors-offline-quest-ocr
    provides: "Plan 02-01 GameFacts/VisionProfile/ViewportMapper/color primitives and Plan 02-03 TextRecognizer/StubTextRecognizer seam"
provides:
  - "Non-OCR Roblox topbar, pollen bar, and quest panel anchor locator plus chat_open/leaderboard_open HUD hygiene detectors with uniform loading-screen rejection in crates/prism-vision/src/detectors/anchors.rs (D-07, D-09, D-10, D-12)"
  - "Day/night HSV pollen fill scanline estimator with upper/lower interior sampling and centered white numeric text gap bridging in crates/prism-vision/src/detectors/pollen.rs (D-07, D-09, D-12)"
  - "Scale-invariant 16x16 [E] keycap NCC + ZNCC and green/amber accent-hue HivePromptKind classifier plus adaptive-strided iterative-BFS contiguous HSV-cluster hive balloon detector in crates/prism-vision/src/detectors/hive.rs (D-07, D-09, D-10, T-02-13)"
  - "Stateless DefaultVisionPipeline<R: TextRecognizer = StubTextRecognizer> orchestrating validate_frame_buffer and strictly non-OCR core HUD detectors with zero TextRecognizer calls on core ticks in crates/prism-vision/src/detectors/mod.rs and lib.rs (D-07, D-11, D-12, PROHIB-02)"
  - "Multi-DPI/day-night/overlay/blank-frame/1x1/zero-OCR/sub-5ms integration suite in crates/prism-vision/tests/hud_core_detectors.rs (VISN-02)"
affects:
  - 02-06-secondary-hud-detectors-and-debouncing
  - 02-08-fixture-perturbation-suite
  - 02-10-hud-fixture-corpus
  - 03-navigation-and-hygiene
  - 04-gathering-and-conversion
  - 05-win32-capture-and-recovery

actuals:
  tokens: 34000
  tasks: 3
  commits: 6

tech-stack:
  added: []
  patterns:
    - "Zero-clone BGRA8 direct row-slice integer pre-filtering before HSV conversion so 1080p core HUD analysis runs strictly under 5.0 ms even in debug builds (D-07)"
    - "Two-stage [E] keycap verification combining imageproc CrossCorrelationNormalized with zero-mean ZNCC and banner accent pre-gating to eliminate uncentered-NCC false positives on uniform bright boxes (T-02-13)"
    - "Non-aliasing top/side edge-band verification separating ChatOverlay from overlapping QuestPanel geometry while rejecting uniform loading screens and dark night skies (D-10, D-12)"
    - "Adaptive-strided iterative 4-connected BFS with pre-allocated buffers for Buoyant Bee hive balloon canopy detection immune to scattered single-pixel sparkles and stack overflow (T-02-12)"

key-files:
  created:
    - crates/prism-vision/src/detectors/mod.rs
    - crates/prism-vision/src/detectors/anchors.rs
    - crates/prism-vision/src/detectors/pollen.rs
    - crates/prism-vision/src/detectors/hive.rs
    - crates/prism-vision/tests/hud_core_detectors.rs
  modified:
    - crates/prism-vision/src/lib.rs

key-decisions:
  - "Combined imageproc::template_matching::match_template (CrossCorrelationNormalized) with zero-mean ZNCC verification on top CCN peaks because imageproc's CrossCorrelationNormalized is uncentered and otherwise scores uniform bright squares artificially high."
  - "Checked top and inner-edge bands on ChatOverlay/LeaderboardOverlay and upper+lower halves on QuestPanel so an open QuestPanel (overlapping ~74% of ChatOverlay's interior) never false-triggers chat_open, and an open ChatOverlay never false-triggers quest_panel."
  - "Used integer-stride row-slice luminance/saturation pre-filters and fast red>=green>=blue warm-sector classification before invoking bgr_to_hsv, dropping 1080p debug-mode analyze() latency from 57.9 ms/frame to < 5.0 ms/frame without losing accuracy."
  - "Gated [E] keycap NCC behind a fast banner accent-hue check and integer decimation (ds = (height / 20).max(1)) so 720p preserves 1:1 stroke fidelity while 1080p..4K stay compact and non-prompt frames exit in microseconds."

patterns-established:
  - "Stateless DefaultVisionPipeline<R: TextRecognizer = StubTextRecognizer> constructor seam (embedded_default, with_profile, with_recognizer, with_profile_and_recognizer) ready for Wave 4 Plan 02-06 extensions without breaking signatures."
  - "Anchor-loss confidence ceiling enforcement: whenever hud_anchors_detected is false on valid blank, 1x1, or occluded frames, DefaultVisionPipeline returns Ok(GameFacts) with every core signal confidence bounded by profile.anchor_loss_confidence_scale."

requirements-completed:
  - VISN-02

coverage:
  - id: D1
    description: "HUD anchor locator (topbar, pollen_bar, quest_panel) and chat_open/leaderboard_open hygiene detectors tracking 2-4 px jitter across DPI scales and day/night lighting while rejecting uniform loading screens and 1x1 frames (detectors/anchors.rs)"
    requirement: "VISN-02"
    verification:
      - kind: unit
        ref: "crates/prism-vision/src/detectors/anchors.rs#detects_primary_hud_anchors_across_dpi_scales_and_day_night_lighting"
        status: pass
      - kind: unit
        ref: "crates/prism-vision/src/detectors/anchors.rs#tracks_pollen_bar_positional_jitter_within_3px"
        status: pass
      - kind: unit
        ref: "crates/prism-vision/src/detectors/anchors.rs#classifies_chat_and_leaderboard_hygiene_overlays_and_handles_occlusion"
        status: pass
      - kind: unit
        ref: "crates/prism-vision/src/detectors/anchors.rs#rejects_uniform_loading_screens_and_handles_1x1_frames_safely"
        status: pass
    human_judgment: false
  - id: D2
    description: "Day/night HSV pollen fill scanline detector accurately measuring 0%-100% bag_fill_pct within +/- 2.5% with centered white numeric text gap bridging, anchor-loss confidence scaling, and blank/1x1 resilience (detectors/pollen.rs)"
    requirement: "VISN-02"
    verification:
      - kind: unit
        ref: "crates/prism-vision/src/detectors/pollen.rs#measures_day_and_night_pollen_fill_accurately_with_text_gap_bridging"
        status: pass
      - kind: unit
        ref: "crates/prism-vision/src/detectors/pollen.rs#falls_back_on_anchor_loss_and_handles_blank_and_1x1_frames_safely"
        status: pass
    human_judgment: false
  - id: D3
    description: "Non-OCR scale-invariant 16x16 [E] keycap NCC+ZNCC + accent-hue HivePromptKind classifier (ClaimHive, MakeHoney, None) and adaptive-strided iterative-BFS contiguous HSV-cluster hive_balloon_present detector rejecting scenery and scattered sparkles (detectors/hive.rs)"
    requirement: "VISN-02"
    verification:
      - kind: unit
        ref: "crates/prism-vision/src/detectors/hive.rs#classifies_claim_hive_make_honey_and_none_across_dpi_and_rejects_false_prompts"
        status: pass
      - kind: unit
        ref: "crates/prism-vision/src/detectors/hive.rs#detects_contiguous_hive_balloon_under_day_night_and_rejects_scattered_noise"
        status: pass
    human_judgment: false
  - id: D4
    description: "Stateless DefaultVisionPipeline<R> orchestration and multi-DPI/day-night/blank/1x1/occluded/zero-OCR/sub-5ms integration suite verifying PROHIB-02, VISN-02 empty edge, stateless determinism, and workspace safety guardrails (detectors/mod.rs, lib.rs, tests/hud_core_detectors.rs)"
    requirement: "VISN-02"
    verification:
      - kind: integration
        ref: "crates/prism-vision/tests/hud_core_detectors.rs#stateless_pipeline_extracts_core_hud_facts_across_d04_resolutions_and_day_night"
        status: pass
      - kind: integration
        ref: "crates/prism-vision/tests/hud_core_detectors.rs#handles_blank_loading_screens_1x1_and_occluded_anchors_without_error_and_rejects_malformed"
        status: pass
      - kind: integration
        ref: "crates/prism-vision/tests/hud_core_detectors.rs#core_hud_pipeline_makes_zero_ocr_calls_and_meets_sub_5ms_hot_path_budget"
        status: pass
      - kind: other
        ref: "cargo test -p prism-vision && cargo clippy -p prism-vision --all-targets -- -D warnings && cargo test -p prism-sim-harness --test safety_boundaries"
        status: pass
    human_judgment: false

duration: 21min
completed: 2026-12-31
status: complete
---

# Phase 2 Plan 05: Core Non-OCR HUD Detectors & Stateless `DefaultVisionPipeline` Summary

**Sub-5 ms pure-Rust non-OCR HUD anchor/hygiene, day/night pollen fill, scale-invariant `[E]` keycap NCC hive prompt, and iterative-BFS hive balloon detectors orchestrated by stateless `DefaultVisionPipeline<R>`**

## Performance

- **Duration:** 21 min
- **Started:** 2026-12-31T21:56:31Z
- **Completed:** 2026-12-31T22:17:30Z
- **Tasks:** 3 (6 atomic TDD RED → GREEN commits)
- **Files modified:** 6

## Accomplishments
- Implemented the pure non-OCR HUD anchor locator (`topbar`, `pollen_bar`, `quest_panel`) and overlay hygiene detector (`chat_open`, `leaderboard_open`) in `crates/prism-vision/src/detectors/anchors.rs` tracking `2–4 px` positional jitter across DPI scales and day/night lighting, disambiguating overlapping `QuestPanel` and `ChatOverlay` ROIs, and rejecting uniform black/charcoal/gray/white loading screens and `1x1` minimal frames (`D-07`, `D-09`, `D-10`, `D-12`, `T-02-12`, `T-02-13`).
- Implemented the day/night HSV pollen fill scanline detector in `crates/prism-vision/src/detectors/pollen.rs` sampling upper and lower interior bands with linear centered white text gap bridging (`bag_fill_pct` within `+/- 2.5%` across `0%..100%`), proportional fallback with `anchor_loss_confidence_scale` reduction, and safe blank/`1x1` handling (`D-07`, `D-09`, `D-12`).
- Implemented the non-OCR `[E]` keycap NCC+ZNCC + green/amber accent-hue `HivePromptKind` classifier (`ClaimHive`, `MakeHoney`, `None`) and adaptive-strided iterative 4-connected BFS Buoyant Bee `hive_balloon_present` detector in `crates/prism-vision/src/detectors/hive.rs` immune to scenery without keycaps, keycaps without banners, scattered single-pixel sparkles, and night lighting (`D-07`, `D-09`, `D-10`, `T-02-12`, `T-02-13`).
- Wired stateless `DefaultVisionPipeline<R: TextRecognizer = StubTextRecognizer>` in `crates/prism-vision/src/detectors/mod.rs` and `crates/prism-vision/src/lib.rs`, verified end-to-end across all 7 `D-04` resolutions/DPI scales, day/night palettes, blank/loading/`1x1`/occluded frames (`VISN-02` empty edge), zero `TextRecognizer` calls (`PROHIB-02`), stateless determinism (`D-11`), and `< 5.0 ms` mean per-frame `1920x1080` hot-path latency (`D-07`) in `crates/prism-vision/tests/hud_core_detectors.rs`.

## TDD Cycle Evidence

- **Task 1 (RED → GREEN):**
  - RED (`ef0a3e1`): Added stub `detect_hud_anchors_and_hygiene` and 4 unit tests covering multi-DPI/day-night primary anchors, `2-4 px` pollen jitter tracking, chat/leaderboard overlays & occlusion, and blank/`1x1` rejection; confirmed compilation and 3 behavioral assertion failures.
  - GREEN (`e5203c7`): Implemented `detectors/anchors.rs` using `VisionProfile` thresholds, clamped BGRA8 reads, `roi_row_luma_profile` contrast checks, and edge-band overlay disambiguation; all 4 tests passed with 0 Clippy warnings.
- **Task 2 (RED → GREEN):**
  - RED (`a7e437a`): Added stub `detect_pollen_fill`, `detect_hive_prompt`, and `detect_hive_balloon` plus 4 unit tests covering day/night `0%..100%` pollen fill with text gaps, anchor-loss fallback & blank/`1x1` safety, multi-DPI `ClaimHive`/`MakeHoney`/`None` keycap NCC + accent classification, and contiguous balloon cluster detection vs scattered sparkles; confirmed all 4 new tests compiled and failed on assertions.
  - GREEN (`4783bb9`): Implemented `detectors/pollen.rs` and `detectors/hive.rs` (combining `imageproc::template_matching::match_template` `CrossCorrelationNormalized` with zero-mean ZNCC and iterative 4-connected BFS); all 8 detector unit tests passed with 0 Clippy warnings.
- **Task 3 (RED → GREEN + REFACTOR):**
  - RED (`c7c656f`): Added stub `DefaultVisionPipeline<R>` returning `Ok(GameFacts::default())` and 3 integration tests in `crates/prism-vision/tests/hud_core_detectors.rs`; confirmed all 3 integration tests compiled and failed on assertions.
  - GREEN + REFACTOR (`62fedc5`): Implemented stateless `DefaultVisionPipeline<R>::analyze` with `validate_frame_buffer` and anchor-loss confidence ceiling enforcement, and profiled/optimized the hot path (direct row-slice integer luma/saturation pre-filters, fast `r >= g >= b` warm-sector check, banner accent pre-gate, and integer-stride keycap decimation), reducing 1080p debug-mode latency from `57.90 ms/frame` to `< 5.0 ms/frame` and cutting `hud_core_detectors` total runtime to `0.52 s` with 0 Clippy warnings.

## Task Commits

Each TDD phase was committed atomically:

1. **Task 1 RED: HUD anchor and overlay hygiene tests** - `ef0a3e1` (test)
2. **Task 1 GREEN: HUD anchor locator and chat/leaderboard hygiene detectors** - `e5203c7` (feat)
3. **Task 2 RED: Pollen fill and hive prompt/balloon tests** - `a7e437a` (test)
4. **Task 2 GREEN: Day/night pollen fill and non-OCR hive prompt/balloon detectors** - `4783bb9` (feat)
5. **Task 3 RED: DefaultVisionPipeline core HUD integration tests** - `c7c656f` (test)
6. **Task 3 GREEN + REFACTOR: Stateless DefaultVisionPipeline and sub-5 ms hot-path optimization** - `62fedc5` (feat)

## Files Created/Modified
- `crates/prism-vision/src/detectors/anchors.rs` - Non-OCR Roblox topbar, pollen bar, and quest panel anchor locator plus `chat_open`/`leaderboard_open` hygiene detector with uniform loading-screen rejection.
- `crates/prism-vision/src/detectors/pollen.rs` - Day/night HSV pollen fill scanline estimator with upper/lower interior sampling and centered white numeric text gap bridging.
- `crates/prism-vision/src/detectors/hive.rs` - Scale-invariant `16x16` `[E]` keycap NCC+ZNCC + accent-hue `HivePromptKind` classifier and adaptive-strided iterative-BFS contiguous HSV-cluster `hive_balloon_present` detector.
- `crates/prism-vision/src/detectors/mod.rs` - Stateless `DefaultVisionPipeline<R: TextRecognizer = StubTextRecognizer>` orchestrating `validate_frame_buffer` and core non-OCR HUD detectors with zero hot-path OCR calls.
- `crates/prism-vision/src/lib.rs` - Exported `pub mod detectors;` and re-exported `DefaultVisionPipeline`, `AnchorDetectionResult`, `PollenDetectionResult`, `HivePromptDetection`, and `HiveBalloonDetection`.
- `crates/prism-vision/tests/hud_core_detectors.rs` - Multi-DPI (`D-04`), day/night, overlay, blank/loading-screen, `1x1`, occluded anchor fallback, zero-OCR (`PROHIB-02`), stateless determinism (`D-11`), and `< 5.0 ms` hot-path integration tests.

## Decisions Made
- Combined `imageproc::template_matching::match_template(..., CrossCorrelationNormalized)` with zero-mean ZNCC on top CCN peaks in `hive.rs` because uncentered CCN scores uniform bright patches artificially high.
- Used odd/bounded vertical step `<= 5 px` in `detect_overlay_open` to prevent stride aliasing against 6 px Roblox chat/leaderboard text rows under dark night sky backdrops.
- Kept `DefaultVisionPipeline<R: TextRecognizer = StubTextRecognizer>` generic over `R` right from Plan `02-05` so Wave 4 Plan `02-06` plugs in Haste, death, and modal-gated on-demand disconnect OCR with zero breaking constructor changes.

## Deviations from Plan

None - plan executed exactly as written (including the planned Task 3 REFACTOR hot-path profiling/tuning step).

## Issues Encountered
- Initial unoptimized debug-mode (`opt-level = 0`) run of `DefaultVisionPipeline::analyze` averaged `57.90 ms/frame` on `1920x1080` due to ~90,000 uninlined `bgra_pixel_at`/`bgra_to_hsv` calls per frame. Refactoring to direct row-slice integer luma/saturation pre-filtering, `r >= g >= b` warm-sector fast-pathing, banner accent pre-gating, and integer keycap decimation (`ds = (height / 20).max(1)`) dropped latency below `< 5.0 ms/frame` in debug mode while preserving `720p..4K` detection accuracy.
- Vertical stride `10 px` in `detect_overlay_open` briefly aliased with `20 px`-pitched `6 px` synthetic overlay text rows under nighttime sky; tightening vertical stride to `<= 5 px` eliminated aliasing cleanly.
- Rust 1.101 Clippy flagged `clippy::chunks_exact_to_as_chunks` on test frame-builder helpers; switched to `tile.as_chunks_mut::<4>().0` for a 0-warning Clippy pass.

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness
- Stateless `DefaultVisionPipeline<R>` and all core non-OCR HUD detectors (`anchors`, `pollen`, `hive`) are verified green across all `D-04` resolutions/DPI scales, day/night lighting, blank/`1x1`/occluded frames, zero OCR calls, and `< 5.0 ms` hot-path latency.
- Ready for Wave 4 Plan `02-06` to add Haste stack detection, character death detection, modal-gated on-demand disconnect OCR, and `DebouncedVisionPipeline`.

## Self-Check: PASSED

- Verified all 6 files in `files_modified` exist on disk:
  - `crates/prism-vision/src/detectors/mod.rs`
  - `crates/prism-vision/src/detectors/anchors.rs`
  - `crates/prism-vision/src/detectors/pollen.rs`
  - `crates/prism-vision/src/detectors/hive.rs`
  - `crates/prism-vision/src/lib.rs`
  - `crates/prism-vision/tests/hud_core_detectors.rs`
- Verified all 6 atomic TDD commits exist in `git log` with strict `feat(02-05):` descending from `test(02-05):` ancestry: `ef0a3e1`, `e5203c7`, `a7e437a`, `4783bb9`, `c7c656f`, `62fedc5`.
- Verified all verification commands exited 0:
  - `cargo test -p prism-vision --test hud_core_detectors` (3 passed, 0 failed, 0.52s)
  - `cargo test -p prism-vision` (35 unit + 3 hud_core_detectors + 2 ocr_engine = 40 passed, 0 failed)
  - `cargo clippy -p prism-vision --all-targets -- -D warnings` (0 errors, 0 clippy warnings)
  - `cargo test -p prism-sim-harness --test safety_boundaries` (10 passed, 0 failed)

---
*Phase: 02-dpi-aware-vision-pipeline-hud-detectors-offline-quest-ocr*
*Completed: 2026-12-31*
