---
phase: 02-dpi-aware-vision-pipeline-hud-detectors-offline-quest-ocr
plan: "01"
subsystem: vision
tags: [rust, prism-vision, image, imageproc, ocrs, rten, dpi, toml, safety-boundaries, cargo-deny]

requires:
  - phase: 01-workspace-foundation-external-safety-boundary-offline-test-h
    provides: "Pure-crate workspace structure, FrameBuffer port, EngineRunner::tick / select_gameplay_phase, and 3-layer safety guardrails"
provides:
  - "MSRV 1.94 workspace manifest with pinned pure-Rust vision/OCR crates (image, imageproc, ocrs[rten], rten[rten_format], strsim, ab_glyph) and opt-level = 2 dev profile tuning"
  - "Expanded backwards-compatible GameFacts, PixelRect, DisconnectReason, HivePromptKind, HudAnchors, SignalConfidences, expanded VisionError, and overflow-safe validate_frame_buffer"
  - "Exhaustive sanitized VisionError -> IpcError mapping in prism-core::engine::vision_error_detail with zero host path leakage"
  - "Declarative UTF-8 data/vision/default_profile.toml (schema_version = 1), bounded symlink-safe VisionProfile loader, DPI-aware anchor-refining ViewportMapper, and zero-clone BGRA8 color/HSV/luma/contrast helpers"
  - "Layer 1 safety_boundaries.rs and Layer 3 deny.toml isolation confining ocrs to prism-vision and rten to prism-vision/ocrs while preserving v1 ML/CV and Win32 bans"
affects:
  - 02-03-offline-ocr-engine
  - 02-04-tauri-bundle-input-wrappers
  - 02-05-hud-detectors-part-1
  - 02-06-hud-detectors-part-2
  - 02-07-quest-log-stitcher
  - 02-08-fixture-perturbation-suite
  - 03-navigation-and-hygiene
  - 07-calibration-ui

actuals:
  tokens: 34500
  tasks: 3
  commits: 5

tech-stack:
  added:
    - "image 0.25.10 (default-features = false, features = [\"png\", \"rayon\"])"
    - "imageproc 0.27.0 (default-features = false, features = [\"rayon\", \"text\"])"
    - "ocrs 0.14.0 (default-features = false, features = [\"rten\"])"
    - "rten 0.28.0 (default-features = false, features = [\"rten_format\"])"
    - "strsim 0.11.1"
    - "ab_glyph 0.2.33 (dev-dependency)"
  patterns:
    - "Declarative schema-versioned TOML vision profile embedded via include_str! with bounded <= 256 KiB symlink-safe runtime overrides"
    - "DPI-aware ViewportMapper with HudAnchors refinement and proportional fallback clamping safely down to 1x1 frames"
    - "Zero-clone BGRA8 ROI pixel/HSV/luma analysis and dark-UI polarity inversion with 5th-98th percentile contrast stretch"
    - "Incoming-edge dependency graph and source-token isolation matching cargo-deny wrappers semantics for pure-Rust OCR crates"

key-files:
  created:
    - data/vision/default_profile.toml
    - crates/prism-vision/src/profile.rs
    - crates/prism-vision/src/viewport.rs
    - crates/prism-vision/src/color.rs
  modified:
    - Cargo.toml
    - Cargo.lock
    - deny.toml
    - crates/prism-vision/Cargo.toml
    - crates/prism-vision/src/lib.rs
    - crates/prism-core/src/engine.rs
    - crates/prism-sim-harness/tests/safety_boundaries.rs

key-decisions:
  - "Bumped workspace rust-version to 1.94 (required by rten 0.28.0) and added [profile.dev.package.*] opt-level = 2 for ocrs/rten*/image/imageproc so debug tests remain fast."
  - "Preserved all 7 Phase 1 GameFacts fields unchanged while adding Phase 2 perception fields and SignalConfidences with finite 0.0..=1.0 sanitization."
  - "Rejected non-finite and non-positive dpi_scale in validate_frame_buffer via VisionError::InvalidDpiScale and clamped ViewportMapper effective DPI into 0.5..=4.0."
  - "Enforced incoming-edge isolation in safety_boundaries.rs (rather than transitive ban) for ocrs and rten so downstream pure crates depending on prism-vision pass cleanly while direct/unauthorized edges fail."

patterns-established:
  - "VisionError path-leak-free contract: all error variants use &'static str reason tags or numeric metadata, mapped exhaustively in prism-core::engine::vision_error_detail."
  - "Bounded symlink-safe TOML override loader: fs::symlink_metadata + is_file() + File::take(MAX_VISION_TOML_BYTES + 1) + UTF-8 + schema_version + finite range checks."
  - "Safe 1x1 frame clamping: ViewportMapper guarantees non-empty in-bounds PixelRect for all 13 RoiIds on every valid non-zero frame."

requirements-completed:
  - VISN-02

coverage:
  - id: D1
    description: "Workspace manifest bumped to MSRV 1.94 with pinned pure-Rust vision/OCR crates (image, imageproc, ocrs[rten], rten[rten_format], strsim, ab_glyph) and opt-level = 2 dev tuning resolved cleanly in Cargo.lock"
    requirement: "VISN-02"
    verification:
      - kind: unit
        ref: "cargo test -p prism-vision -p prism-core && cargo clippy -p prism-vision -p prism-core --all-targets -- -D warnings"
        status: pass
    human_judgment: false
  - id: D2
    description: "Backwards-compatible expanded GameFacts, PixelRect, DisconnectReason, HivePromptKind, HudAnchors, SignalConfidences, expanded VisionError, and overflow/DPI-validated FrameBuffer wired end-to-end into prism-core::engine::select_gameplay_phase and sanitized vision_error_detail"
    requirement: "VISN-02"
    verification:
      - kind: unit
        ref: "crates/prism-core/src/engine.rs#tracer_frame_buffer_to_expanded_game_facts_to_select_gameplay_phase"
        status: pass
      - kind: unit
        ref: "crates/prism-core/src/engine.rs#tracer_vision_error_variants_map_to_sanitized_ipc_details_without_paths"
        status: pass
      - kind: unit
        ref: "crates/prism-vision/src/lib.rs#validate_frame_buffer_rejects_zero_dims_overflow_wrong_len_and_bad_dpi"
        status: pass
    human_judgment: false
  - id: D3
    description: "Declarative data/vision/default_profile.toml (schema_version = 1) with 13 normalized ROIs and 7 threshold tables loaded via embedded_default() and bounded symlink-safe <= 256 KiB runtime override loader"
    requirement: "VISN-02"
    verification:
      - kind: unit
        ref: "crates/prism-vision/src/profile.rs#embedded_default_profile_loads_with_schema_v1_and_all_13_valid_rois"
        status: pass
      - kind: unit
        ref: "crates/prism-vision/src/profile.rs#runtime_override_rejects_oversized_malformed_wrong_schema_bad_bounds_and_accepts_valid"
        status: pass
      - kind: unit
        ref: "crates/prism-vision/src/profile.rs#runtime_override_rejects_symlinks"
        status: pass
    human_judgment: false
  - id: D4
    description: "DPI-aware ViewportMapper resolving and clamping all 13 ROIs across D-04 resolutions/scales (including 1x1 edge frames) with HudAnchors 4px shift refinement and proportional fallback, plus zero-clone BGRA8 HSV/luma/contrast helpers in color.rs"
    requirement: "VISN-02"
    verification:
      - kind: unit
        ref: "crates/prism-vision/src/viewport.rs#resolves_non_empty_clamped_rois_across_all_d04_resolutions_and_scales"
        status: pass
      - kind: unit
        ref: "crates/prism-vision/src/viewport.rs#anchor_refinement_absorbs_4px_shift_and_falls_back_when_absent"
        status: pass
      - kind: unit
        ref: "crates/prism-vision/src/viewport.rs#clamps_1x1_frame_safely_without_panicking_or_out_of_bounds_rects"
        status: pass
      - kind: unit
        ref: "crates/prism-vision/src/color.rs#bgra_to_hsv_decodes_bgra_byte_order_accurately"
        status: pass
      - kind: unit
        ref: "crates/prism-vision/src/color.rs#normalize_dark_ui_luma_inverts_dark_backgrounds_leaves_light_uninverted_and_stretches"
        status: pass
    human_judgment: false
  - id: D5
    description: "Layer 3 deny.toml and Layer 1 safety_boundaries.rs restrict ocrs exclusively to prism-vision and rten exclusively to prism-vision/ocrs while keeping v1 ML/CV and external safety bans intact"
    requirement: "VISN-02"
    verification:
      - kind: integration
        ref: "crates/prism-sim-harness/tests/safety_boundaries.rs#workspace_dependency_graph_satisfies_external_safety_boundaries"
        status: pass
      - kind: integration
        ref: "crates/prism-sim-harness/tests/safety_boundaries.rs#workspace_guardrail_configs_align_with_layer_1"
        status: pass
      - kind: unit
        ref: "crates/prism-sim-harness/tests/safety_boundaries.rs#negative_rejects_ocrs_and_rten_outside_prism_vision"
        status: pass
      - kind: unit
        ref: "crates/prism-sim-harness/tests/safety_boundaries.rs#negative_rejects_weakened_ocrs_rten_deny_wrappers"
        status: pass
    human_judgment: false

duration: 12min
completed: 2026-12-31
status: complete
---

# Phase 2 Plan 01: Vision Spine, Declarative Profile, ViewportMapper & Guardrails Summary

**Pure-Rust vision/OCR dependency spine (MSRV 1.94, opt-level = 2), expanded backwards-compatible GameFacts/VisionError contract, declarative data/vision/default_profile.toml + ViewportMapper + BGRA8 color primitives, and Layer 1/Layer 3 ocrs/rten isolation guardrails**

## Performance

- **Duration:** 12 min
- **Started:** 2026-12-31T17:30:00Z
- **Completed:** 2026-12-31T17:42:00Z
- **Tasks:** 3
- **Files modified:** 11

## Accomplishments
- Wired pinned pure-Rust vision and offline OCR crates (`image 0.25.10`, `imageproc 0.27.0`, `ocrs 0.14.0` with `features = ["rten"]`, `rten 0.28.0` with `features = ["rten_format"]`, `strsim 0.11.1`, `ab_glyph 0.2.33`) at MSRV `1.94` with `[profile.dev.package.*] opt-level = 2` tuning and verified transitive SPDX licenses across Linux and Windows targets.
- Expanded `prism-vision::GameFacts` backwards-compatibly with `DisconnectReason`, `HivePromptKind`, `HudAnchors`, `SignalConfidences`, `PixelRect`, overlay hygiene flags, and `VisionError` variants, wired end-to-end into `prism-core::engine::select_gameplay_phase` and sanitized `vision_error_detail` with zero path leakage.
- Authored declarative `data/vision/default_profile.toml` (`schema_version = 1`, 13 normalized ROIs, 7 threshold sub-tables) and implemented bounded (`<= 256 KiB`), symlink-safe `VisionProfile` loading and schema/bounds validation in `crates/prism-vision/src/profile.rs`.
- Implemented DPI-aware `ViewportMapper` (`crates/prism-vision/src/viewport.rs`) with `HudAnchors` 4 px shift refinement, graceful proportional fallback, and safe `1x1` clamping, alongside zero-clone BGRA8 pixel/HSV/luma/scanline/dark-UI contrast helpers in `crates/prism-vision/src/color.rs`.
- Enforced `ocrs` (`wrappers = ["prism-vision"]`) and `rten` (`wrappers = ["prism-vision", "ocrs"]`) isolation across Layer 3 `deny.toml` and Layer 1 `crates/prism-sim-harness/tests/safety_boundaries.rs` (incoming-edge graph audit, source-token scoping, `deny.toml` parity check, and negative tests).

## Task Commits

Each task was committed atomically:

1. **Task 1: Wire workspace vision/OCR crates, MSRV 1.94, opt-level = 2, expanded GameFacts/VisionError, and sanitized engine.rs mapping end-to-end** - `b0e1a20` (feat)
2. **Task 2 (RED): Add failing tests for VisionProfile, ViewportMapper, and BGRA8 color primitives** - `11da476` (test)
3. **Task 2 (GREEN): Implement declarative VisionProfile, DPI-aware ViewportMapper, and BGRA8 color primitives** - `b23291a` (feat)
4. **Task 3 (RED): Add Layer 1 ocrs/rten isolation and deny.toml parity guardrail tests** - `4de531a` (test)
5. **Task 3 (GREEN): Restrict ocrs and rten wrappers to prism-vision in deny.toml** - `22fd473` (feat)

## Files Created/Modified
- `Cargo.toml` - Bumped `rust-version = "1.94"`, pinned Phase 2 vision/OCR workspace dependencies with `.rten` features, and added `[profile.dev.package.*] opt-level = 2` sections.
- `Cargo.lock` - Locked resolved Phase 2 crate graph cleanly without wildcards or git dependencies.
- `deny.toml` - Added `{ crate = "ocrs", wrappers = ["prism-vision"] }` and `{ crate = "rten", wrappers = ["prism-vision", "ocrs"] }` while preserving all v1 ML/CV and external safety bans.
- `crates/prism-vision/Cargo.toml` - Wired workspace vision, OCR, hashing, RNG, TOML, and dev font dependencies while keeping zero Win32/Tauri/banned ML dependencies.
- `data/vision/default_profile.toml` - Declarative UTF-8 TOML profile (`schema_version = 1`) defining all 13 HUD ROIs and 7 detector threshold sub-tables (`D-09`).
- `crates/prism-vision/src/lib.rs` - Exported expanded `GameFacts`, `PixelRect`, `DisconnectReason`, `HivePromptKind`, `HudAnchors`, `SignalConfidences`, expanded `VisionError`, `validate_frame_buffer`, and module re-exports.
- `crates/prism-vision/src/profile.rs` - Implemented `VisionProfile` schema, embedded default loader, bounded symlink-safe runtime override loader, and finite/range validation.
- `crates/prism-vision/src/viewport.rs` - Implemented DPI-aware `ViewportMapper` with anchor refinement, proportional fallback, normalized center computation, and safe `1x1` clamping.
- `crates/prism-vision/src/color.rs` - Implemented zero-clone BGRA8 pixel accessors, BT.601 luminance, HSV conversion, wrap-around hue checks, ROI mean/row luma profiles, ROI RGB cropping, and dark-UI polarity/contrast normalization.
- `crates/prism-core/src/engine.rs` - Updated `vision_error_detail` to exhaustively map all 8 `VisionError` variants to sanitized static `reason=` tokens and added end-to-end tracer unit tests.
- `crates/prism-sim-harness/tests/safety_boundaries.rs` - Added Scope 4 incoming-edge `ocrs`/`rten` isolation, `ocrs::`/`rten::` source-token scoping, `deny.toml` wrapper parity verification, and negative unit tests.

## Decisions Made
- Checked active transitive crate licenses for both `x86_64-unknown-linux-gnu` and `x86_64-pc-windows-msvc` via `cargo metadata` and `cargo tree` (since `cargo-deny` CLI is not installed locally); all active transitive crates use existing allowlisted SPDX licenses (`MIT`, `Apache-2.0`, `BSD-3-Clause`, `Unicode-3.0`, `Zlib`), so `deny.toml` `[licenses]` required zero loosening.
- Handled Windows non-elevated symlink-creation `PermissionDenied` / OS error `1314` gracefully in `runtime_override_rejects_symlinks` while still exercising full symlink rejection on Unix CI and Developer-Mode Windows hosts.

## Deviations from Plan

None - plan executed exactly as written.

## Issues Encountered
- `cargo-deny` CLI is not installed in the local Windows environment; verified `deny.toml` structure via Layer 1 `workspace_guardrail_configs_align_with_layer_1` and audited resolved target-specific dependency trees (`x86_64-unknown-linux-gnu` and `x86_64-pc-windows-msvc`) via `cargo tree` and `cargo metadata`.
- Cargo 1.101 emits non-fatal manifest `unused_dependencies` warnings for `imageproc`, `ocrs`, `rand_chacha`, `sha2`, and `strsim` in `crates/prism-vision/Cargo.toml` because those crates are pre-wired in Wave 1 for Wave 2–4 plans (`02-03` through `02-08`); `cargo clippy --all-targets -- -D warnings` exits 0 cleanly.

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness
- Frozen `GameFacts`, `VisionError`, `VisionProfile`, `ViewportMapper`, and `color` primitives are ready for parallel Wave 2–4 plans (`02-03` offline OCR engine, `02-04` Tauri resource bundling & input wrappers, `02-05`/`02-06` HUD detectors, `02-07` Quest Log stitcher, and `02-08` fixture perturbation suite).

## Self-Check: PASSED

- Verified all 4 newly created files (`data/vision/default_profile.toml`, `crates/prism-vision/src/profile.rs`, `crates/prism-vision/src/viewport.rs`, `crates/prism-vision/src/color.rs`) and all 7 modified files exist on disk.
- Verified all 5 atomic plan commits (`b0e1a20`, `11da476`, `b23291a`, `4de531a`, `22fd473`) exist in `git log` with TDD `feat(02-01):` commits descending from `test(02-01):` commits.
- Verified `cargo test -p prism-vision -p prism-core` (52 passed), `cargo test -p prism-plugins-api` (3 passed), `cargo test -p prism-sim-harness --test safety_boundaries` (10 passed), and `cargo clippy -p prism-vision -p prism-core -p prism-sim-harness --all-targets -- -D warnings` all exit 0.

---
*Phase: 02-dpi-aware-vision-pipeline-hud-detectors-offline-quest-ocr*
*Completed: 2026-12-31*
