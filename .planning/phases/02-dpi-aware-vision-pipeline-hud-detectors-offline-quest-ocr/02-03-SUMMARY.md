---
phase: 02-dpi-aware-vision-pipeline-hud-detectors-offline-quest-ocr
plan: "03"
subsystem: vision-ocr
tags: [ocrs, rten, sha256, strsim, ocr, preprocessing, quest-dictionary, tdd]

requires:
  - phase: 02-dpi-aware-vision-pipeline-hud-detectors-offline-quest-ocr
    provides: "Plan 02-01 pure-Rust prism-vision foundation (PixelRect, VisionError, color::normalize_dark_ui_luma, opt-level=2 rten/ocrs profile) and Plan 02-02 committed data/models/*.rten weights, data/dictionaries/bss_quests.toml, and tests/fixtures/fonts/Roboto-Bold.ttf"
provides:
  - "Internal TextRecognizer Send+Sync port trait, RecognizedLine DTO, and AtomicUsize call-counting StubTextRecognizer in crates/prism-vision/src/ocr/mod.rs (D-06)"
  - "Symlink-safe, <= 32 MiB bounded, zero-TOCTOU SHA-256 .rten model loader and OnceLock-backed LazyOcrEngine in crates/prism-vision/src/ocr/model_loader.rs (D-05, D-06, T-02-07, T-02-08)"
  - "Game-UI 2x-3x Lanczos3/polarity/contrast/padding preprocessor (capped at 8192 px/axis), coordinate unmapper, and lazy OcrsRecognizer with 0.45 probability-mask line-band segmentation in crates/prism-vision/src/ocr/ocrs_recognizer.rs (D-06, D-08, T-02-09)"
  - "Declarative QuestDictionary backed by data/dictionaries/bss_quests.toml (embedded default + symlink-safe <= 256 KiB runtime override), V1Bear/QuestBearId fuzzy classification protecting non-v1 bears as Other(String), 17-field/mob/token/pollen strsim matching, and ReDoS-free UTF-8-safe numeric progress sanitization in crates/prism-vision/src/ocr/dictionary.rs (D-08, D-16, T-02-08, T-02-09)"
  - "End-to-end real-model offline OCR integration test suite in crates/prism-vision/tests/ocr_engine.rs verifying real SHA-256-checked data/models/*.rten lazy loading, tampered/oversized/symlink rejection, Roboto-Bold.ttf synthetic BSS quest & disconnect recognition, and QuestDictionary normalization (VISN-03)"
affects:
  - 02-06-disconnect-and-overlay-detectors
  - 02-07-quest-log-stitcher
  - 02-08-quest-log-scanner
  - 02-11-quest-ocr-fixture-corpus
  - 06-8-bear-quest-engine

actuals:
  tokens: 39500
  tasks: 3
  commits: 6

tech-stack:
  added: []
  patterns:
    - "Internal TextRecognizer port trait with StubTextRecognizer AtomicUsize call counter for zero-hot-path-OCR testing (D-06)"
    - "Single-read zero-TOCTOU symlink-safe <= 32 MiB SHA-256 .rten verification feeding exact in-memory bytes to rten::Model::load inside OnceLock (D-05, T-02-07, T-02-08)"
    - "Two-stage detect_text_pixels (0.45 mask threshold) line-band segmentation + per-band ocrs recognition eliminating blank-background CNN bias false positives on game-UI crops (D-08)"
    - "ReDoS-free O(N) char_indices numeric progress scanner with lookalike sanitization (0/O/o/D, 1/I/l/|, 5/S/s) and non-coercing KnownV1 vs Other(String) bear tie-breaking (D-08, D-15, D-16, T-02-09)"

key-files:
  created:
    - crates/prism-vision/src/ocr/mod.rs
    - crates/prism-vision/src/ocr/model_loader.rs
    - crates/prism-vision/src/ocr/ocrs_recognizer.rs
    - crates/prism-vision/src/ocr/dictionary.rs
    - crates/prism-vision/tests/ocr_engine.rs
  modified:
    - crates/prism-vision/src/lib.rs
    - crates/prism-vision/src/color.rs

key-decisions:
  - "Segmented multi-line game-UI crops via ocrs::OcrEngine::detect_text_pixels at 0.45 probability before per-band detect_words/recognize_text so text-detection.rten's ~0.204 flat-background bias never merges background blobs with short quest lines."
  - "Updated color::normalize_dark_ui_luma contrast stretch from 5th-98th percentile to 1st-95th percentile with min/max fallback so sparse (< 5% foreground ink) quest and disconnect cards stretch cleanly instead of short-circuiting."
  - "Broke bear-header fuzzy-match ties toward QuestBearId::Other(String) so non-core bears (Spirit Bear, Onett, Dapper Bear, etc.) are never coerced into any of the 8 V1Bear variants (D-15, D-16)."

patterns-established:
  - "Zero-TOCTOU model loader: symlink_metadata -> regular-file + 32 MiB ceiling -> File::take(MAX+1) -> SHA-256 verification -> rten::Model::load(bytes) with sanitized static VisionError reasons."
  - "Blank/empty ROI fast-path: 0x0 and uniform low-variance crops return Ok(Vec::new()) prior to LazyOcrEngine::get_or_load(), preserving is_loaded() == false."
  - "Bounded symlink-safe TOML dictionary override (<= 256 KiB) sharing embedded include_str! validation rules and strictly linear char_indices scanning."

requirements-completed:
  - VISN-03

coverage:
  - id: D1
    description: "TextRecognizer Send+Sync port trait, RecognizedLine DTO, StubTextRecognizer with AtomicUsize call counter, and symlink-safe <= 32 MiB zero-TOCTOU SHA-256 LazyOcrEngine loader (ocr/mod.rs, ocr/model_loader.rs)"
    requirement: "VISN-03"
    verification:
      - kind: unit
        ref: "crates/prism-vision/src/ocr/mod.rs#stub_text_recognizer_tracks_calls_clones_lines_and_propagates_errors"
        status: pass
      - kind: unit
        ref: "crates/prism-vision/src/ocr/model_loader.rs#read_verified_model_bytes_accepts_valid_and_rejects_tampered_empty_missing_oversized"
        status: pass
      - kind: unit
        ref: "crates/prism-vision/src/ocr/model_loader.rs#read_verified_model_bytes_rejects_directories_and_symlinks_without_leaking_paths"
        status: pass
      - kind: unit
        ref: "crates/prism-vision/src/ocr/model_loader.rs#lazy_ocr_engine_defers_disk_io_and_caches_verified_workspace_models"
        status: pass
    human_judgment: false
  - id: D2
    description: "Game-UI 2x-3x Lanczos3/polarity/contrast/padding preprocessor (capped at 8192 px/axis), coordinate unmapper, blank/empty fast-path, and lazy OcrsRecognizer with 0.45 mask line-band segmentation (ocr/ocrs_recognizer.rs, color.rs)"
    requirement: "VISN-03"
    verification:
      - kind: unit
        ref: "crates/prism-vision/src/ocr/ocrs_recognizer.rs#empty_and_uniform_blank_rois_return_empty_without_loading_models"
        status: pass
      - kind: unit
        ref: "crates/prism-vision/src/ocr/ocrs_recognizer.rs#preprocess_inverts_dark_ui_preserves_light_ui_adds_white_padding_and_caps_axis"
        status: pass
      - kind: unit
        ref: "crates/prism-vision/src/ocr/ocrs_recognizer.rs#map_rect_to_input_removes_padding_unscales_and_clamps_defensively"
        status: pass
      - kind: unit
        ref: "crates/prism-vision/src/ocr/ocrs_recognizer.rs#lazy_ocrs_recognizer_loads_real_models_and_returns_sorted_in_bounds_lines"
        status: pass
      - kind: unit
        ref: "crates/prism-vision/src/color.rs#normalize_dark_ui_luma_inverts_dark_backgrounds_leaves_light_uninverted_and_stretches"
        status: pass
    human_judgment: false
  - id: D3
    description: "Declarative QuestDictionary (bss_quests.toml embedded + symlink-safe <= 256 KiB override), non-coercing 8-V1Bear vs Other(String) fuzzy classification, 17-field/mob/token/pollen matching, and ReDoS-free UTF-8-safe numeric progress sanitization (ocr/dictionary.rs)"
    requirement: "VISN-03"
    verification:
      - kind: unit
        ref: "crates/prism-vision/src/ocr/dictionary.rs#embedded_dictionary_loads_and_runtime_override_enforces_security_and_schema_bounds"
        status: pass
      - kind: unit
        ref: "crates/prism-vision/src/ocr/dictionary.rs#match_bear_header_classifies_all_8_v1_bears_and_never_coerces_other_bears"
        status: pass
      - kind: unit
        ref: "crates/prism-vision/src/ocr/dictionary.rs#parse_progress_counts_sanitizes_ocr_digits_handles_utf8_and_prevents_redos_or_overflow"
        status: pass
      - kind: unit
        ref: "crates/prism-vision/src/ocr/dictionary.rs#normalize_objective_line_matches_fields_mobs_tokens_markers_and_preserves_unknowns"
        status: pass
    human_judgment: false
  - id: D4
    description: "End-to-end real-model offline OCR integration tests verifying SHA-256-checked data/models/*.rten lazy loading, tampered/oversized/symlink rejection, Roboto-Bold.ttf synthetic BSS quest & disconnect recognition, and QuestDictionary normalization (tests/ocr_engine.rs)"
    requirement: "VISN-03"
    verification:
      - kind: integration
        ref: "crates/prism-vision/tests/ocr_engine.rs#real_ocrs_lazy_loads_models_recognizes_bss_quest_and_disconnect_lines_and_normalizes"
        status: pass
      - kind: integration
        ref: "crates/prism-vision/tests/ocr_engine.rs#tampered_oversized_and_symlinked_models_or_dictionaries_fail_closed"
        status: pass
      - kind: other
        ref: "cargo clippy -p prism-vision --all-targets -- -D warnings && cargo test -p prism-sim-harness --test safety_boundaries"
        status: pass
    human_judgment: false

duration: 28min
completed: 2026-12-31
status: complete
---

# Phase 2 Plan 03: Offline OCR Engine, Hardened `.rten` Loader & BSS Quest Dictionary Summary

**Pure-Rust lazy `ocrs 0.14.0` OCR engine behind `TextRecognizer`, zero-TOCTOU SHA-256 `.rten` loader, sparse-text dark-UI preprocessor with `0.45`-mask line segmentation, and ReDoS-free `strsim` BSS `QuestDictionary`**

## Performance

- **Duration:** 28 min (across continuation session)
- **Started:** 2026-12-31T17:49:18Z
- **Completed:** 2026-12-31T21:47:58Z
- **Tasks:** 3 (6 strict TDD RED → GREEN commits)
- **Files modified:** 7

## Accomplishments
- Built the internal `TextRecognizer: Send + Sync` port trait, `RecognizedLine` DTO, `StubTextRecognizer` (`AtomicUsize` call counter), and symlink-safe `<= 32 MiB` zero-TOCTOU SHA-256 `LazyOcrEngine` in `crates/prism-vision/src/ocr/{mod,model_loader}.rs` with pinned `robertknight/ocrs` digests (`614aafab...`, `606d9a04...`), zero `include_bytes!`, and sanitized path-free `VisionError` variants (`D-05`, `D-06`, `T-02-07`, `T-02-08`).
- Built the game-UI `preprocess_for_ocr` pipeline (`2x`–`3x` Lanczos3 upscaling, dark-UI polarity inversion, sparse-safe percentile contrast stretch, `16 px` white padding, `MAX_PREPROCESSED_AXIS_PX = 8192` cap), defensive `map_rect_to_input` unmapper, blank/empty fast-path avoiding model load, and lazy `OcrsRecognizer` with `0.45` neural probability-mask line-band segmentation in `crates/prism-vision/src/ocr/ocrs_recognizer.rs` (`D-06`, `D-08`, `T-02-09`).
- Built declarative `QuestDictionary` in `crates/prism-vision/src/ocr/dictionary.rs` parsing embedded `data/dictionaries/bss_quests.toml` and symlink-safe `<= 256 KiB` runtime overrides, classifying all 8 `V1Bear` headers via `strsim` while keeping non-core bears (`Spirit Bear`, `Onett`, `Dapper Bear`, etc.) as `QuestBearId::Other(String)`, matching canonical 17 fields/mobs/token families/pollen colors, and sanitizing OCR lookalike digits (`0/O/o/D`, `1/I/l/|`, `5/S/s`, comma-grouped counts) in strictly linear `O(N)` UTF-8-safe code without regexes (`D-08`, `D-16`, `T-02-08`, `T-02-09`).
- Verified the complete real-model offline OCR pipeline end-to-end in `crates/prism-vision/tests/ocr_engine.rs` against committed `data/models/*.rten` weights and Apache-2.0 `tests/fixtures/fonts/Roboto-Bold.ttf` synthetic dark-UI BSS quest and Roblox Disconnect cards, plus tampered/oversized/symlinked fail-closed security tests (`VISN-03`).

## TDD Cycle Evidence

- **Task 1 (RED → GREEN):**
  - RED (`435b5c1`): Added unit tests covering `StubTextRecognizer` call tracking, SHA-256 valid/tampered/empty/missing/oversized rejection, symlink/directory rejection without path leaks, and `LazyOcrEngine` deferred loading; confirmed compilation and assertion failures against unimplemented stubs.
  - GREEN (`7cb5520`): Implemented `ocr/mod.rs` and `ocr/model_loader.rs` and wired `pub mod ocr` in `crates/prism-vision/src/lib.rs`; all Task 1 unit tests passed.
- **Task 2 (RED → GREEN):**
  - RED (`1d21123`): Added unit tests covering `0x0`/uniform blank fast-path (`is_loaded() == false`), dark-UI/light-UI `2x`–`3x` preprocessing + `8192 px` axis cap, defensive coordinate unmapping, and real-model sorted in-bounds `OcrsRecognizer` inference; confirmed assertion failures.
  - GREEN (`d3914e2`): Implemented `ocr/ocrs_recognizer.rs` and re-exports; all Task 2 unit tests passed.
- **Task 3 (RED → GREEN):**
  - RED (`5f09a6a`): Added `QuestDictionary` schema/security/fuzzy/UTF-8/ReDoS unit tests and `tests/ocr_engine.rs` real-model integration tests; confirmed compilation and assertion failures against stubs.
  - GREEN (`7a8eedb`): Implemented `ocr/dictionary.rs`, upgraded `ocrs_recognizer.rs` with `0.45` probability-mask horizontal line-band segmentation to eliminate `text-detection.rten`'s flat-background `~0.204` bias blobs, and auto-fixed sparse-text contrast stretching in `color.rs`; all 27 unit tests, 2 real-model integration tests, `clippy --all-targets -- -D warnings`, and 10 `safety_boundaries` tests passed cleanly.

## Task Commits

Each TDD phase was committed atomically:

1. **Task 1 RED: TextRecognizer and LazyOcrEngine tests** - `435b5c1` (test)
2. **Task 1 GREEN: TextRecognizer, StubTextRecognizer, and SHA-256 LazyOcrEngine** - `7cb5520` (feat)
3. **Task 2 RED: Game-UI preprocessor and OcrsRecognizer tests** - `1d21123` (test)
4. **Task 2 GREEN: Game-UI OCR preprocessor and lazy OcrsRecognizer** - `d3914e2` (feat)
5. **Task 3 RED: QuestDictionary and real-model ocr_engine tests** - `5f09a6a` (test)
6. **Task 3 GREEN: QuestDictionary normalizer, sparse-text contrast fix, and mask line-band segmentation** - `7a8eedb` (feat)

## Files Created/Modified
- `crates/prism-vision/src/ocr/mod.rs` - `TextRecognizer` port trait, `RecognizedLine` DTO, `StubTextRecognizer` call counter, and OCR submodule exports.
- `crates/prism-vision/src/ocr/model_loader.rs` - Pinned SHA-256 constants, `OcrModelPaths`, symlink-safe `<= 32 MiB` zero-TOCTOU `.rten` reader, and `OnceLock` `LazyOcrEngine`.
- `crates/prism-vision/src/ocr/ocrs_recognizer.rs` - `PreprocessConfig`, `preprocess_for_ocr`, `map_rect_to_input`, `0.45` probability-mask horizontal line-band segmenter, and lazy `OcrsRecognizer`.
- `crates/prism-vision/src/ocr/dictionary.rs` - `QuestDictionary`, `V1Bear`, `QuestBearId`, `ProgressCounts`, `NormalizedObjective`, symlink-safe `<= 256 KiB` TOML loader, `strsim` fuzzy matchers, and ReDoS-free UTF-8-safe numeric progress parser.
- `crates/prism-vision/src/lib.rs` - Exposed `pub mod ocr` and re-exported primary OCR and dictionary types.
- `crates/prism-vision/src/color.rs` - Fixed `normalize_dark_ui_luma` to use 1st–95th percentile with min/max fallback so sparse (< 5% foreground ink) text crops stretch properly, with unit test coverage.
- `crates/prism-vision/tests/ocr_engine.rs` - Real-model offline OCR integration tests covering `Roboto-Bold.ttf` dark-UI BSS quest & disconnect cards plus tampered/oversized/symlinked model and dictionary fail-closed checks.

## Decisions Made
- Used `ocrs::OcrEngine::detect_text_pixels` thresholded at `0.45` to segment horizontal text line bands prior to per-band `detect_words`/`recognize_text`, eliminating false-positive blank-background blobs caused by `text-detection.rten`'s `~0.204` constant-input bias exceeding `ocrs`'s internal `0.20` default threshold.
- Adjusted `color::normalize_dark_ui_luma` percentile bounds from `5..98` to `1..95` with min/max fallback so sparse dark-UI text panels reliably map background to pure white and foreground strokes to pure black.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] Fixed sparse-text contrast collapse in `color::normalize_dark_ui_luma`**
- **Found during:** Task 3 GREEN (real-model `tests/ocr_engine.rs` integration testing)
- **Issue:** Quest and disconnect cards with `< 5%` text pixel coverage caused the 5th and 98th luminance percentiles in `color::normalize_dark_ui_luma` to both equal the background luminance (`p_low == p_high`), skipping contrast stretching entirely and leaving inverted crops as low-contrast gray.
- **Fix:** Switched `normalize_dark_ui_luma` to 1st–95th percentile stretching with a non-zero histogram min/max fallback when `p_high <= p_low`, updated its doc comment, and added a `< 5%` sparse-text regression assertion in `color::tests`.
- **Files modified:** `crates/prism-vision/src/color.rs`
- **Verification:** `cargo test -p prism-vision --lib color::` and `cargo test -p prism-vision --test ocr_engine` both pass.
- **Committed in:** `7a8eedb`

**2. [Rule 1 - Bug] Mitigated `text-detection.rten` flat-background `~0.204` bias exceeding `ocrs 0.14.0` hardcoded `0.20` word threshold**
- **Found during:** Task 3 GREEN (real-model `tests/ocr_engine.rs` integration testing)
- **Issue:** On clean solid-background game-UI crops, `text-detection.rten` outputs `0.188..0.204` on empty background voids—crossing `ocrs`'s private `TextDetectorParams::default().text_threshold = 0.20` and producing large spurious background blobs that collided with short lines like `"Black Bear"` and `"Spirit Bear"`. Additionally, `ocrs 0.14.0`'s actual `OcrEngineParams` is a plain `pub` struct without builder methods or `assume_single_column`.
- **Fix:** Constructed `OcrEngineParams` via struct literal with `..OcrEngineParams::default()` in `model_loader.rs`, and updated `OcrsRecognizer::recognize_lines` to segment horizontal text line bands from `detect_text_pixels` at threshold `0.45` (well above the `0.204` bias and below `0.55..0.999` real text peaks) before running `detect_words` + `recognize_text` per tight line band.
- **Files modified:** `crates/prism-vision/src/ocr/model_loader.rs`, `crates/prism-vision/src/ocr/ocrs_recognizer.rs`
- **Verification:** `cargo test -p prism-vision --test ocr_engine` recognizes all 4 BSS quest lines and the Roblox Error 277 disconnect card accurately in ~3.1s.
- **Committed in:** `7cb5520`, `7a8eedb`

---

**Total deviations:** 2 auto-fixed (2 Rule 1 bugs)
**Impact on plan:** Both auto-fixes were required for real-model offline OCR accuracy on game-UI crops and compatibility with the actual `ocrs 0.14.0` crate API. Zero scope creep and zero overlap with parallel Wave 2 Plan `02-04`.

## Issues Encountered
- Initial real-model `tests/ocr_engine.rs` run exposed both the `< 5%` text contrast-stretch collapse and `text-detection.rten`'s `0.204` flat-background probability bias; both were diagnosed cleanly via `detect_text_pixels` inspection and resolved without adding any new dependencies.
- `cargo clippy -p prism-vision --all-targets -- -D warnings` flagged `clippy::chars_next_cmp` in `dictionary.rs` and `clippy::unwrap_used` in `tests/ocr_engine.rs`'s helper function; both were fixed (`starts_with` and `.expect(...)`) to achieve a 0-warning Clippy pass.

## User Setup Required

None - no external service configuration required. All OCR weights, dictionary data, and fixture fonts run 100% offline.

## Next Phase Readiness
- `prism-vision::ocr` is complete, verified offline with real `.rten` models, and ready for direct consumption by Wave 4 Disconnect modal OCR (`02-06`), Wave 5 `QuestLogStitcher` (`02-07`), and Wave 7 real-model Quest OCR fixture verification (`02-11`).
- Zero regressions across `prism-vision` (29/29 tests green) and `prism-sim-harness::safety_boundaries` (10/10 tests green).

## Self-Check: PASSED

- Verified all created/modified files exist on disk:
  - `crates/prism-vision/src/ocr/mod.rs`
  - `crates/prism-vision/src/ocr/model_loader.rs`
  - `crates/prism-vision/src/ocr/ocrs_recognizer.rs`
  - `crates/prism-vision/src/ocr/dictionary.rs`
  - `crates/prism-vision/src/lib.rs`
  - `crates/prism-vision/src/color.rs`
  - `crates/prism-vision/tests/ocr_engine.rs`
- Verified all 6 atomic TDD commits exist in `git log` with strict `feat` descending from `test` ancestry: `435b5c1`, `7cb5520`, `1d21123`, `d3914e2`, `5f09a6a`, `7a8eedb`.
- Verified all verification commands exited 0:
  - `cargo test -p prism-vision --test ocr_engine` (2 passed, 0 failed)
  - `cargo test -p prism-vision` (27 unit + 2 integration = 29 passed, 0 failed)
  - `cargo clippy -p prism-vision --all-targets -- -D warnings` (0 errors, 0 clippy warnings)
  - `cargo test -p prism-sim-harness --test safety_boundaries` (10 passed, 0 failed)
  - Zero `include_bytes!` occurrences in `crates/prism-vision/src/`

---
*Phase: 02-dpi-aware-vision-pipeline-hud-detectors-offline-quest-ocr*
*Completed: 2026-12-31*
