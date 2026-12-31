---
phase: 02-dpi-aware-vision-pipeline-hud-detectors-offline-quest-ocr
plan: "09"
subsystem: vision-perturbation-and-pii-scrubbing
tags: [rust, prism-vision, perturbation, chacha8rng, pii-scrub, atomic-io, security, tdd]

requires:
  - phase: 02-dpi-aware-vision-pipeline-hud-detectors-offline-quest-ocr
    provides: "Plan 02-01 ViewportMapper/VisionProfile/validate_frame_buffer foundation, Plan 02-06 complete stateless DefaultVisionPipeline HUD & overlay detectors, and Plan 02-07 QuestLogStitcher/lib.rs baseline"
provides:
  - "Deterministic ChaCha8Rng-seeded BGRA8 vision perturbation engine in crates/prism-vision/src/perturb.rs (brightness/contrast, shadow-preserving night-tint, edge-clamped 2–4 px positional jitter, and DPI-aware Chat/Leaderboard/TopBanner HUD occlusions) (D-03, FOUND-03, VISN-02)"
  - "DPI-aware forced-opaque PII username-zone redactor (`resolve_pii_zones`, `scrub_frame_buffer`, `scrub_rgba_image`) and fail-first mechanical coverage verifiers (`verify_frame_pii_zones_masked`, `verify_rgba_pii_zones_masked`) covering RoiId::ChatOverlay and RoiId::LeaderboardOverlay across all 7 D-04 resolutions and DPI scales in crates/prism-vision/src/scrub.rs (D-03, PROHIB-01, T-02-20)"
  - "Traversal-safe, symlink-rejecting, PNG-bomb-guarded (`<= 32 MiB`, pre-decode `<= 8192x8192`), atomic `NamedTempFile` PNG file scrubber (`validate_scrub_path`, `reject_if_symlink_flag`, `scrub_png_file`) with path-leak-free `ScrubError` in crates/prism-vision/src/scrub.rs (D-03, T-02-21)"
  - "Public `pub mod perturb;` and `pub mod scrub;` module exports and symbol re-exports in crates/prism-vision/src/lib.rs plus end-to-end integration test suite in crates/prism-vision/tests/perturb_and_scrub_unit.rs ready for Wave 7 `tests/perturbations.rs` and `prism-sim scrub-fixture` CLI"
affects:
  - 02-10-hud-fixture-corpus-and-perturbations
  - 02-11-quest-ocr-fixture-corpus

actuals:
  tokens: 24500
  tasks: 2
  commits: 4

tech-stack:
  added: []
  patterns:
    - "Deterministic ChaCha8Rng (`rand 0.10.5` `RngExt` + `rand_chacha 0.10.1`) 7-preset vision perturbation generator with non-finite parameter sanitization, edge-clamped positional jitter, quadratic shadow-preserving moonlight night-tint, and frosted-luminance HUD occlusions (D-03)"
    - "Forced-opaque direct pixel PII redaction (`ScrubConfig::sanitized` forces alpha = 255, zero alpha blending) paired with row-interval union pixel accounting and independent post-scrub 100% pixel verification (PROHIB-01, T-02-20)"
    - "Defense-in-depth contributor PNG file scrubbing: `Component::ParentDir` + `fs::symlink_metadata` ancestor traversal guard, `File::take(32 MiB + 1)` read cap, header-only `no_limits().into_dimensions()` `8192x8192` pre-decode bomb guard, post-scrub PII audit, and `NamedTempFile::new_in` + `flush` + `sync_all` + `persist` atomic replacement (T-02-21)"

key-files:
  created:
    - crates/prism-vision/src/perturb.rs
    - crates/prism-vision/src/scrub.rs
    - crates/prism-vision/tests/perturb_and_scrub_unit.rs
  modified:
    - crates/prism-vision/src/lib.rs

key-decisions:
  - "Weighted additive night-tint blue boost quadratically by normalized pixel max channel (`blue_boost * (max_ch / 255.0)^2`) so daytime scenes gain a cool blue night cast while dark neutral HUD tracks and borders stay below `unfilled_max_saturation = 0.22` and preserve DefaultVisionPipeline pollen-bar detection."
  - "Blended Chat/Leaderboard/TopBanner HUD occlusions against frosted source pixel luminance (`0.80 * overlay_bgr + 0.20 * src_luma`) with inner-band light-gray text accents so translucent overlays remain within `detect_overlay_open`'s low-saturation charcoal bounds over vivid sky/field backgrounds while keeping pixels outside the ROI byte-identical."
  - "Called `ImageReader::no_limits()` exclusively on the zero-pixel-allocation `into_dimensions()` header pass in `scrub_png_file` so PNG headers declaring dimensions beyond `8192x8192` deterministically return `ScrubError::ImageDimensionsTooLarge` before any pixel buffer allocation."

patterns-established:
  - "Dedicated sanitized `ScrubError` enum keeping filesystem/PNG redaction failures strictly disjoint from `prism-core`'s exhaustive `VisionError` mapping while guaranteeing zero raw path separators (`/` or `\\`) in error displays."
  - "Fail-first PII verification pattern: every scrubbed PNG or frame is audited by `verify_*_pii_zones_masked` before encoding/persistence, rejecting even a single unmasked or semi-transparent pixel (`alpha == 254`)."

requirements-completed:
  - FOUND-03
  - VISN-02

coverage:
  - id: D1
    description: "Deterministic ChaCha8Rng perturbation transforms (`apply_brightness_contrast`, `apply_night_tint`, `apply_positional_jitter`, `apply_hud_occlusion`, `apply_perturbation`, `generate_seeded_perturbations`) in crates/prism-vision/src/perturb.rs with bit-exact reproducibility, non-finite sanitization, 1x1 safety, edge-clamped 2–4 px jitter, and ROI-bounded HUD occlusions (D-03)"
    requirement: "FOUND-03"
    verification:
      - kind: unit
        ref: "crates/prism-vision/src/perturb.rs#seeded_perturbations_are_bit_exact_reproducible_distinct_across_seeds_and_bounded_jitter"
        status: pass
      - kind: unit
        ref: "crates/prism-vision/src/perturb.rs#brightness_contrast_and_night_tint_transform_bgra_clamp_and_sanitize_non_finite"
        status: pass
      - kind: unit
        ref: "crates/prism-vision/src/perturb.rs#positional_jitter_edge_clamps_handles_1x1_and_rejects_malformed_frames"
        status: pass
      - kind: unit
        ref: "crates/prism-vision/src/perturb.rs#hud_occlusion_renders_strictly_inside_dpi_roi_and_preserves_metadata"
        status: pass
    human_judgment: false
  - id: D2
    description: "End-to-end DefaultVisionPipeline resilience under all 7 seeded perturbation presets verifying pollen fill stability under lighting/night-tint/jitter, zero false disconnects, zero OCR invocations on non-modal frames, and `chat_open` / `leaderboard_open` overlay hygiene detection (D-03, FOUND-03, VISN-02)"
    requirement: "VISN-02"
    verification:
      - kind: integration
        ref: "crates/prism-vision/tests/perturb_and_scrub_unit.rs#seeded_perturbations_preserve_default_vision_pipeline_accuracy_and_trigger_overlay_hygiene"
        status: pass
    human_judgment: false
  - id: D3
    description: "DPI-aware 100% forced-opaque PII username-zone redactor (`resolve_pii_zones`, `scrub_frame_buffer`, `scrub_rgba_image`) and fail-first coverage verifiers (`verify_frame_pii_zones_masked`, `verify_rgba_pii_zones_masked`) masking both `RoiId::ChatOverlay` and `RoiId::LeaderboardOverlay` across all 7 D-04 resolution/DPI combinations with zero unmasked or semi-transparent pixel residue (D-03, PROHIB-01, T-02-20)"
    requirement: "FOUND-03"
    verification:
      - kind: integration
        ref: "crates/prism-vision/tests/perturb_and_scrub_unit.rs#pii_scrubber_opaque_masks_chat_and_leaderboard_across_all_d04_resolutions_and_dpi_scales"
        status: pass
    human_judgment: false
  - id: D4
    description: "Traversal-safe, symlink-rejecting, size/dimension-bomb-guarded (`<= 32 MiB`, `<= 8192x8192`), atomic `NamedTempFile` PNG file scrubber (`validate_scrub_path`, `reject_if_symlink_flag`, `scrub_png_file`) with path-leak-free `ScrubError`, full `lib.rs` exports, and clean Clippy/`safety_boundaries` verification (D-03, T-02-21)"
    requirement: "FOUND-03"
    verification:
      - kind: integration
        ref: "crates/prism-vision/tests/perturb_and_scrub_unit.rs#scrub_path_validation_and_png_file_reject_traversal_symlink_oversized_bomb_and_bad_dpi"
        status: pass
      - kind: integration
        ref: "crates/prism-vision/tests/perturb_and_scrub_unit.rs#scrub_png_file_writes_atomically_and_passes_roundtrip_pii_verification"
        status: pass
      - kind: other
        ref: "cargo test -p prism-vision --test perturb_and_scrub_unit && cargo test -p prism-vision && cargo clippy -p prism-vision --all-targets -- -D warnings && cargo test -p prism-sim-harness --test safety_boundaries"
        status: pass
    human_judgment: false

duration: 11min
completed: 2026-12-31
status: complete
---

# Phase 2 Plan 09: Deterministic `ChaCha8Rng` Perturbations & Traversal-Safe Atomic PII Scrubber Summary

**Deterministic `ChaCha8Rng` vision perturbation transforms (brightness/contrast, shadow-preserving night-tint, edge-clamped 2–4 px jitter, and DPI-aware HUD occlusions) paired with a 100% forced-opaque, traversal/symlink/PNG-bomb-hardened, atomic PII username-zone scrubber in `prism-vision`**

## Performance

- **Duration:** 11 min
- **Started:** 2026-12-31T23:00:20Z
- **Completed:** 2026-12-31T23:11:30Z
- **Tasks:** 2 (4 strict TDD RED → GREEN commits)
- **Files modified:** 4

## Accomplishments
- Implemented the deterministic `ChaCha8Rng` BGRA8 perturbation engine in `crates/prism-vision/src/perturb.rs` (`apply_brightness_contrast`, `apply_night_tint`, `apply_positional_jitter`, `apply_hud_occlusion`, `apply_perturbation`, `generate_seeded_perturbations`) with non-finite float sanitization, `1x1` frame safety, edge-clamped 2–4 px positional jitter, and DPI-aware Chat/Leaderboard/TopBanner HUD occlusions (`D-03`, `FOUND-03`).
- Verified end-to-end `DefaultVisionPipeline` resilience across all 7 seeded perturbation presets in `crates/prism-vision/tests/perturb_and_scrub_unit.rs`, preserving pollen-bar accuracy under lighting/night-tint/jitter while cleanly triggering `chat_open` / `leaderboard_open` hygiene flags with zero false disconnects and zero non-modal OCR calls (`D-03`, `VISN-02`).
- Implemented the DPI-aware forced-opaque PII username-zone redactor (`resolve_pii_zones`, `scrub_frame_buffer`, `scrub_rgba_image`) and fail-first mechanical verifiers (`verify_frame_pii_zones_masked`, `verify_rgba_pii_zones_masked`) in `crates/prism-vision/src/scrub.rs`, proving 100% opaque masking of both `RoiId::ChatOverlay` and `RoiId::LeaderboardOverlay` across all 7 D-04 resolution/DPI combinations with zero unmasked or semi-transparent pixel residue (`D-03`, `PROHIB-01`, `T-02-20`).
- Implemented traversal/symlink/directory path validation (`validate_scrub_path`, `reject_if_symlink_flag`), bounded `32 MiB` PNG reads, pre-decode `8192x8192` dimension-bomb guards, atomic `NamedTempFile` persistence (`scrub_png_file`) with path-leak-free `ScrubError`, and full `crates/prism-vision/src/lib.rs` public re-exports for Wave 7 (`D-03`, `T-02-21`).

## TDD Cycle Evidence

- **Task 1 (RED → GREEN):**
  - RED (`0d78aea`): Declared `pub mod perturb;` in `crates/prism-vision/src/lib.rs` and added public types, stubbed transform functions, and 4 unit tests in `crates/prism-vision/src/perturb.rs`; ran `cargo test -p prism-vision --lib perturb` and confirmed clean compilation with 4/4 behavioral assertion failures (`0 passed; 4 failed`).
  - GREEN (`7eebac4`): Implemented all BGRA8 transforms, frosted-luminance HUD occlusions, and 7-preset `ChaCha8Rng` generator; ran `cargo test -p prism-vision --lib perturb` (`4 passed; 0 failed`) and `cargo clippy -p prism-vision --all-targets -- -D warnings` (0 warnings).
- **Task 2 (RED → GREEN):**
  - RED (`226b61a`): Declared `pub mod scrub;` and all Wave 6 re-exports in `crates/prism-vision/src/lib.rs`, added stubbed `crates/prism-vision/src/scrub.rs`, and created 4 integration tests in `crates/prism-vision/tests/perturb_and_scrub_unit.rs`; ran `cargo test -p prism-vision --test perturb_and_scrub_unit` and confirmed clean compilation with 4/4 behavioral assertion failures (`0 passed; 4 failed`).
  - GREEN (`72fadee`): Implemented forced-opaque `scrub_frame_buffer` / `scrub_rgba_image`, row-interval union pixel counting, fail-first `verify_*_pii_zones_masked`, `validate_scrub_path`, `reject_if_symlink_flag`, and atomic `scrub_png_file`, plus shadow-preserving quadratic night-tint blue boost in `perturb.rs`; ran `cargo test -p prism-vision --test perturb_and_scrub_unit` (`4 passed`), `cargo test -p prism-vision` (`68 passed`), `cargo clippy -p prism-vision --all-targets -- -D warnings` (0 warnings), and `cargo test -p prism-sim-harness --test safety_boundaries` (`10 passed`).
- **REFACTOR:** Cleaned 10 test-only Clippy lints (`clippy::bool_assert_comparison` and helper `.expect(...)`) directly prior to the Task 2 GREEN commit; zero production refactoring needed.

## Task Commits

Each TDD step was committed atomically:

1. **Task 1 RED: Add failing unit tests for ChaCha8Rng vision perturbations** - `0d78aea` (test)
2. **Task 1 GREEN: Implement deterministic ChaCha8Rng perturbation transforms** - `7eebac4` (feat)
3. **Task 2 RED: Add failing integration tests for PII scrubber and perturbation pipeline** - `226b61a` (test)
4. **Task 2 GREEN: Implement traversal-safe atomic PII scrubber and night-tint shadow preservation** - `72fadee` (feat)

## Files Created/Modified
- `crates/prism-vision/src/perturb.rs` - Deterministic `ChaCha8Rng` 7-preset generator and pure BGRA8 brightness/contrast, shadow-preserving night-tint, edge-clamped 2–4 px jitter, and DPI-aware HUD occlusion transforms plus 4 unit tests.
- `crates/prism-vision/src/scrub.rs` - DPI-aware forced-opaque PII username-zone redactor (`RoiId::ChatOverlay` + `RoiId::LeaderboardOverlay`), mechanical post-scrub pixel coverage verifiers, path-traversal/symlink/PNG-bomb guards, path-free `ScrubError`, and atomic `NamedTempFile` PNG writer.
- `crates/prism-vision/src/lib.rs` - Exported `pub mod perturb;` and `pub mod scrub;` along with all Wave 6 public constants, types, and functions.
- `crates/prism-vision/tests/perturb_and_scrub_unit.rs` - Integration tests proving 100% opaque PII masking across all 7 D-04 resolutions/DPI scales (`PROHIB-01`, `T-02-20`), traversal/symlink/oversized/dimension-bomb/bad-DPI rejection and atomic round-trip PNG persistence (`T-02-21`), and `DefaultVisionPipeline` resilience under all 7 seeded perturbations (`D-03`, `FOUND-03`, `VISN-02`).

## Decisions Made
- Weighted the additive `blue_boost` in `apply_night_tint` quadratically by normalized max pixel value (`(max_ch / 255.0)^2`) so daytime colors shift into a realistic blue night cast while dark neutral UI tracks (`[38, 38, 42]`) remain below `unfilled_max_saturation = 0.22` instead of turning high-saturation blue and collapsing pollen-bar anchor width.
- Used frosted source-luminance blending (`0.80 * overlay_bgr + 0.20 * src_luma`) with inner-band light-gray text-line accents in `apply_hud_occlusion` so Chat/Leaderboard overlays remain reliably detectable (`chat_open`/`leaderboard_open == true`) over vivid daytime backgrounds while leaving pixels outside the ROI byte-identical.
- Applied `ImageReader::no_limits()` strictly to the zero-pixel-allocation `into_dimensions()` header read in `scrub_png_file` so oversized PNG dimension bombs deterministically report `ScrubError::ImageDimensionsTooLarge` rather than an opaque header decode failure.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] Weighted `apply_night_tint` additive blue boost by squared pixel value so dark pollen bar tracks do not turn high-saturation blue**
- **Found during:** Task 2 RED (`seeded_perturbations_preserve_default_vision_pipeline_accuracy_and_trigger_overlay_hygiene`)
- **Issue:** Adding a flat `+16..+28` blue offset directly to dark neutral HUD track pixels (`[38, 38, 42]`) raised their HSV saturation to `52%` (`> unfilled_max_saturation = 0.22`), causing `detect_pollen_bar_anchor` to crop only the warm 60% filled section and report `bag_fill_pct = 100.0%`.
- **Fix:** Scaled `blue_boost` by `(max_channel / 255.0)^2` inside `apply_night_tint` so daytime sky/scenery receives full moonlight blue tinting while dark neutral UI tracks and borders stay neutral charcoal.
- **Files modified:** `crates/prism-vision/src/perturb.rs`
- **Verification:** Both `perturb::tests::brightness_contrast_and_night_tint_transform_bgra_clamp_and_sanitize_non_finite` and `seeded_perturbations_preserve_default_vision_pipeline_accuracy_and_trigger_overlay_hygiene` pass with `bag_fill_pct` within tolerance on `night_tint` and `lighting_and_jitter`.
- **Committed in:** `72fadee`

---

**Total deviations:** 1 auto-fixed (1 Rule 1 bug)
**Impact on plan:** Essential for `VISN-02` night-tint resilience against `DefaultVisionPipeline`; zero scope creep.

## Issues Encountered
- Initial minimal PNG dimension-bomb fixture in `tests/perturb_and_scrub_unit.rs` omitted an `IDAT` chunk before `IEND`, causing `png::Decoder::read_info()` to fail before returning header dimensions; adding a 0-length `IDAT` marker before `IEND` made `into_dimensions()` return `(9000, 9000)` cleanly with zero pixel allocation.
- Clippy (`-D warnings`) flagged 8 `bool_assert_comparison` assertions and 2 `.unwrap()` calls inside a non-`#[test]` helper in `tests/perturb_and_scrub_unit.rs`; converted to `assert!(...)` / `.expect(...)` before committing Task 2 GREEN.

## User Setup Required

None - no external service configuration required. All tests run 100% offline.

## Next Phase Readiness
- Wave 6 is complete (`02-08` and `02-09` both green with zero file overlap).
- `prism-vision::perturb` and `prism-vision::scrub` public exports are ready for direct consumption by Wave 7 Plan `02-10` (`tests/perturbations.rs` and `prism-sim scrub-fixture` CLI) and Plan `02-11` (`quest_ocr_fixtures.rs`).

## Self-Check: PASSED

- Verified all 4 files in `files_modified` exist on disk:
  - `crates/prism-vision/src/perturb.rs`
  - `crates/prism-vision/src/scrub.rs`
  - `crates/prism-vision/src/lib.rs`
  - `crates/prism-vision/tests/perturb_and_scrub_unit.rs`
- Verified all 4 atomic TDD commits exist in `git log` with strict `feat(02-09):` descending from `test(02-09):` ancestry: `0d78aea`, `7eebac4`, `226b61a`, `72fadee`.
- Verified all plan-level verification gates exited 0:
  - `cargo test -p prism-vision --test perturb_and_scrub_unit` (4 passed, 0 failed)
  - `cargo test -p prism-vision` (51 unit + 3 `hud_core_detectors` + 4 `hud_state_and_debounce` + 2 `ocr_engine` + 4 `perturb_and_scrub_unit` + 4 `quest_stitcher` = 68 passed, 0 failed)
  - `cargo clippy -p prism-vision --all-targets -- -D warnings` (0 errors, 0 warnings)
  - `cargo test -p prism-sim-harness --test safety_boundaries` (10 passed, 0 failed)

---
*Phase: 02-dpi-aware-vision-pipeline-hud-detectors-offline-quest-ocr*
*Completed: 2026-12-31*
