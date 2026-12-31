# Phase 2: DPI-Aware Vision Pipeline, HUD Detectors & Offline Quest OCR - Research

**Researched:** 2026-12-31
**Domain:** Pure-Rust DPI-Aware Game Vision, Declarative HUD Detection, Bundled Offline Neural OCR (`ocrs`/`rten`), Scroll-Stitched Quest Parsing, and Perturbed Multi-DPI Fixture Testing
**Confidence:** HIGH (crates, APIs, model checksums, workspace boundaries, and Tauri v2 resource bundling verified directly from official registries, crate source, and repository files; MEDIUM only on synthetic-to-real BSS visual threshold transfer, which is explicitly staged for drop-in real captures at Milestone Checkpoint 1 per D-01)

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions

#### Screenshot Fixture Corpus & Sourcing (`FOUND-03`)
- **D-01:** Seed Phase 2 with deterministic, BSS-accurate synthetic PNG fixtures covering all required resolutions, DPI scales, lighting modes, modals, and 8+ quest scrolled logs so offline CI runs green immediately, paired with a uniform drop-in manifest harness so real Roblox screenshots slot directly into the same verification suite later (or at Milestone Checkpoint 1) without rewriting tests.
- **D-02:** Store the versioned screenshot fixture corpus directly in Git under `tests/fixtures/` as compact PNGs alongside typed ground-truth manifests (no Git LFS), tagging each fixture's `source` (`synthetic` vs `real`), resolution, `dpi_scale`, lighting condition, and expected `GameFacts` / parsed quests. — **Reversibility:** costly — Changing the fixture manifest schema or moving fixtures to Git LFS later requires migrating existing fixtures, CI checkout config, and vision integration tests.
- **D-03:** Run an automated deterministic perturbation suite inside `cargo test` against every vision fixture — exercising seeded brightness/contrast/night-tint shifts, 2–4 px positional jitter, and HUD occlusions (chat/leaderboard/banners) — and include a small CLI/helper that scrubs/masks Roblox username zones (chat and leaderboard) so future real contributor captures stay PII-free in a public repo.
- **D-04:** Lock the Phase 2 baseline fixture matrix to cover `1080p@100%`, `1080p@125%`, `1440p@125%`, `1440p@150%`, `4K@150%`, and non-16:9 windowed layouts (e.g., `1280x720` / `1366x768`), exercising day lighting, night lighting, hive balloons, open chat/leaderboard overlays, character death, Roblox disconnect modals (`Error 267`, `Error 277`, `Error 279`, idle kick), and a multi-frame scrolled 8+ active-quest Quest Log.

#### OCR Model Packaging & Text Recognition Strategy (`VISN-03`)
- **D-05:** Commit the bundled `ocrs` neural model weights (`text-detection.rten` and `text-recognition.rten`, ~12.2 MB total) under `data/models/` with pinned SHA-256 verification and wire them as external Tauri bundle resources (`bundle.resources`) rather than `include_bytes!`, ensuring 100% offline execution across dev, dual-OS CI, and Phase 8 NSIS installs while keeping compiled Rust binaries lean. — **Reversibility:** costly — Switching between committed repo assets, on-demand downloads, or embedded binaries affects `src-tauri/tauri.conf.json`, CI caching, and runtime resource resolution across Phases 2–8.
- **D-06:** Lazy-load the `ocrs` / `rten` models once on the first OCR invocation behind an internal `TextRecognizer` trait in `prism-vision`, so hot-path farming ticks incur zero OCR startup time or memory overhead until a Quest Log scan or Disconnect modal check runs, while fast unit tests can substitute stub recognizers alongside real `ocrs` fixture tests.
- **D-07:** Keep per-tick HUD detection (`bag_fill_pct`, hive claim/conversion prompts, hive balloons, Haste stacks, character death, HUD anchors, overlay hygiene flags) strictly on sub-5 ms non-OCR pixel/HSV/template/scanline detectors; reserve `ocrs` strictly for on-demand Quest Log scans and Disconnect modal error-code confirmation so overnight CPU stays low on modest laptops.
- **D-08:** Apply a dedicated game-UI preprocessing stage (2×–3× integer/Lanczos upscaling, contrast stretching, and light/dark polarity normalization) plus domain-aware post-processing (canonical BSS dictionary fuzzy matching and numeric sanitization for `0`/`O`, `1`/`I`/`l`, and comma-grouped counts like `50,000`), and explicitly allowlist pure-Rust `ocrs` + `rten` in `safety_boundaries.rs` and `deny.toml` while preserving the strict v1 ban on `ort`, `opencv`, `candle-core`, and `tch`.

#### HUD Detection Contract, Anchors & Noise Resilience (`VISN-02`)
- **D-09:** Define Roblox topbar / BSS HUD anchor geometry, normalized client-relative ROIs, HSV/luminance thresholds, and template metadata in versioned declarative TOML profiles under `data/vision/` (with embedded defaults compiled in and optional runtime override), so Roblox UI updates require a clean data patch and Phase 7's Calibration UI can inspect and override them. — **Reversibility:** costly — Changing the vision profile TOML schema later requires migrating `data/vision/` assets and Phase 7 calibration bindings.
- **D-10:** Expand `prism-vision::GameFacts` (preserving all Phase 1 fields for backwards compatibility with `prism-core::engine::select_gameplay_phase`) to expose per-signal confidence scores (`0.0..=1.0`), typed `DisconnectReason` (`Error267`, `Error277`, `Error279`, `IdleKick`, `Unknown`), typed `HivePromptKind` (`ClaimHive`, `MakeHoney`, `None`), `hive_balloon_present`, detected `HudAnchors` bounding boxes (topbar, pollen bar, quest panel), and HUD hygiene flags (`chat_open`, `leaderboard_open`). — **Reversibility:** costly — `GameFacts` is the shared perception contract consumed by `prism-core` across Phases 3–6 and `prism-plugins-api`.
- **D-11:** Keep the core `VisionPipeline` implementation stateless per-frame so single-frame fixture tests remain pure and deterministic, and provide a composable `DebouncedVisionPipeline` decorator that applies configurable consecutive-frame stabilization (e.g., 2–3 frames for bag-full, death, and disconnect) with explicit `reset()` support on pause, resume, or focus loss.
- **D-12:** Handle missing or occluded primary HUD anchors gracefully — never fail valid frames with `VisionError`; instead fall back to DPI-scaled proportional ROIs from the active profile, lower affected signal confidences, and emit `hud_anchors_detected = false` plus `chat_open` / `leaderboard_open` flags so Phase 3 HUD hygiene and Phase 5 reconnect loading-screen detection can react cleanly.

#### Quest Log Scroll-Stitching & Normalization (`VISN-03`)
- **D-13:** Partition Quest Log scanning across the Hexagonal boundary: keep `QuestLogStitcher` in `prism-vision` 100% pure and input-free (stitching overlapping Quest Panel frames, detecting scroll-bottom frame-diff plateaus, invoking `TextRecognizer`, and normalizing results), and build a thin `QuestLogScanner` coordinator in `prism-core` that drives scrolling through `SafeInputController` + `ScreenCapture` and is verified end-to-end against a scrollable 8+ quest virtual-scroll fixture in `prism-sim-harness`. — **Reversibility:** costly — Preserves Phase 1's single-writer `SafeInputController` invariant and pure-crate boundary enforced by `safety_boundaries.rs`.
- **D-14:** Implement hybrid vertical stitching in `QuestLogStitcher`: align consecutive overlapping scroll frames via 1D vertical Normalized Cross-Correlation (NCC) to build a seam-aligned continuous panel strip *before* running `ocrs` (preventing clipped mid-line text at scroll edges), backed by a text-level fuzzy bear/objective deduplication safety net when scroll jitter prevents an exact pixel seam.
- **D-15:** Preserve the full Quest Log losslessly in `ParsedQuestLog`: classify bear headers as `QuestBearId::KnownV1(V1Bear)` (the 8 v1 bears) vs `QuestBearId::Other(String)` (Spirit Bear, Onett, Dapper Bear, event NPCs), and record every objective with normalized description, parsed `current`/`target` progress counts, raw OCR text, confidence score, and an explicit `unrecognized` flag — never silently dropping unknown lines so Phase 6's 3-tier safety quarantine (`QUST-05`) never false-completes a quest on new BSS update tasks. — **Reversibility:** costly — `ParsedQuestLog` is the direct input contract to Phase 6's 8-bear quest engine and Phase 7's quest progress cards.
- **D-16:** Store canonical BSS quest vocabulary (all 8 v1 bear aliases, 17 field names, mob names, token families, pollen colors, and treat/goo keywords) in a declarative TOML dictionary at `data/dictionaries/bss_quests.toml` shared between Phase 2 normalization and Phase 6 quest planning, and capture both OCR `current`/`target` progress and visual completion cues (green progress bar fill / `Complete!` marker) on every parsed objective so partial counts like `49,999 / 50,000` are never misclassified as ready for turn-in.

### the agent's Discretion
- Exact `image`, `imageproc`, `ocrs`, `rten`, and fuzzy-matching crate dependency versions (aligned with `.planning/research/STACK.md` and `deny.toml` license allowlist), `[profile.dev.package.*]` `opt-level = 2` tuning for `rten`/`ocrs` so debug tests stay fast, internal module layout inside `crates/prism-vision/src/`, exact synthetic PNG renderer implementation details, and specific HSV/NCC numerical thresholds calibrated against the fixture corpus.

### Deferred Ideas (OUT OF SCOPE)
None — discussion stayed within Phase 2 scope.
</user_constraints>

## Project Constraints (from GEMINI.md & Workspace Guardrails)

The following project-level constraints were extracted directly from `GEMINI.md`, `Cargo.toml`, `clippy.toml`, `deny.toml`, and `crates/prism-sim-harness/tests/safety_boundaries.rs` and carry the same authority as locked decisions:

1. **100% External Safety & Pure-Crate Isolation:** `prism-vision`, `prism-core`, `prism-ports`, `prism-protocol`, `prism-plugins-api`, and `prism-sim-harness` are strictly OS-agnostic pure crates (`PURE_CRATES` in [VERIFIED: `crates/prism-sim-harness/tests/safety_boundaries.rs:31-38`]: `"prism-protocol", "prism-ports", "prism-plugins-api", "prism-vision", "prism-core", "prism-sim-harness"`). Zero direct Win32/Tauri imports, zero forbidden hook/memory/driver tokens, and zero v1 banned ML/CV crates (`"ort", "opencv", "candle-core", "candle-nn", "tch"` [VERIFIED: `crates/prism-sim-harness/tests/safety_boundaries.rs:78-97`]).
2. **Workspace Clippy Lints:** All production code across the workspace enforces `[workspace.lints.clippy]` `unwrap_used = "deny"` and `disallowed_methods = "deny"` [VERIFIED: `Cargo.toml:14-16`], with `std::thread::sleep` disallowed globally in `clippy.toml` [VERIFIED: `clippy.toml:4-6`] (`allow-unwrap-in-tests = true`, `allow-expect-in-tests = true` [VERIFIED: `clippy.toml:1-2`]).
3. **Supply-Chain & License Policy (`deny.toml`):** `wildcards = "deny"`, `unknown-registry = "deny"`, `unknown-git = "deny"`, and SPDX license allowlist (`MIT`, `Apache-2.0`, `Apache-2.0 WITH LLVM-exception`, `BSD-2-Clause`, `BSD-3-Clause`, `ISC`, `Unicode-3.0`, `Zlib`, `BSL-1.0`, `MPL-2.0`, `CC0-1.0`, `CDLA-Permissive-2.0`) [VERIFIED: `deny.toml:14-63`]. Every new crate and transitive dependency must pass `cargo-deny check` on both `x86_64-unknown-linux-gnu` and `x86_64-pc-windows-msvc` [VERIFIED: `deny.toml:3-7`].
4. **Dual-OS CI:** Pure crates (`prism-vision`, `prism-core`, `prism-sim-harness`) run on `ubuntu-latest` AND `windows-latest` in `.github/workflows/ci.yml` [VERIFIED: `.github/workflows/ci.yml:20-131`]. Vision tests and fixture generators MUST NOT depend on Windows system fonts, OS OCR language packs, or platform-specific paths.
5. **Lightweight v1 Performance Budget:** Hot-path per-tick HUD vision stays strictly sub-5 ms on pure HSV/luminance/scanline/template checks; `ocrs` / `rten` models load lazily on first OCR call only (D-06, D-07) and live as external Tauri bundle resources rather than `include_bytes!` (D-05).

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| FOUND-03 | Developer and CI can verify vision and OCR detectors automatically against versioned multi-DPI and day/night BSS screenshot fixtures | Committed PNG + TOML/JSON manifest corpus under `tests/fixtures/` covering `1080p@100%`, `1080p@125%`, `1440p@125%`, `1440p@150%`, `4K@150%`, and `1280x720`/`1366x768` windowed layouts, deterministic `ChaCha8Rng` perturbation suite (brightness/contrast/night-tint, 2–4 px jitter, chat/leaderboard/banner occlusions), and PII username-masking CLI helper. |
| VISN-02 | Vision pipeline detects HUD anchors, backpack pollen fill percentage, hive claim/conversion prompts, hive balloons, active Haste stacks, character death, and Roblox disconnect modals under day and night lighting | Declarative `data/vision/default_profile.toml` + `ViewportMapper` DPI/anchor resolver, HSV/luminance/scanline/NCC detectors (`image` `0.25.10` + `imageproc` `0.27.0`), expanded backwards-compatible `GameFacts` with per-signal confidences and graceful anchor-loss fallback, plus `DebouncedVisionPipeline` decorator. |
| VISN-03 | Bundled offline OCR scrolls and stitches the full BSS Quest Log (8+ active quests) into structured bear names, objective descriptions, and current/target progress counts without requiring Windows OS language packs | Pure-Rust `ocrs` `0.14.0` (`features = ["rten"]`) + `rten` `0.28.0` (`features = ["rten_format"]`) with verified `.rten` models in `data/models/`, SHA-256 integrity check before `rten::Model::load`, lazy `OnceLock` initialization behind `TextRecognizer`, hybrid 1D vertical NCC strip stitching + fuzzy dedup in `QuestLogStitcher`, declarative `data/dictionaries/bss_quests.toml` (`strsim` `0.11.1`), visual green-bar/completion cue pairing, and `QuestLogScanner` in `prism-core` verified via `prism-sim-harness` virtual-scroll fixture. |
</phase_requirements>

## Summary

Phase 2 transforms `prism-vision` from its Phase 1 BGRA validation stub into Prism Macro's production pure-Rust perception and offline OCR engine, backed by declarative data assets (`data/vision/`, `data/dictionaries/`, `data/models/`), a thin `QuestLogScanner` coordinator in `prism-core`, and a deterministic multi-DPI/day-night fixture + perturbation suite under `tests/fixtures/`. All six required Rust crates (`image 0.25.10`, `imageproc 0.27.0`, `ocrs 0.14.0`, `rten 0.28.0`, `strsim 0.11.1`, `ab_glyph 0.2.33`) passed registry and legitimacy verification (`OK`), use `MIT`/`Apache-2.0` licenses compatible with `deny.toml`, and remain 100% pure Rust so `ubuntu-latest` and `windows-latest` CI run identically without Win32 or OS OCR dependencies.

Three critical technical findings from live crate/source verification must shape the Phase 2 plans:
1. **`ocrs 0.14.0` feature-flag & API trap:** Starting in `ocrs 0.13.1`/`0.14.0`, the crate's default features are `default = ["export-wasm", "onnx"]` — `.rten` format support is **disabled by default** and requires explicitly opting into `ocrs = { version = "0.14.0", default-features = false, features = ["rten"] }` and `rten = { version = "0.28.0", default-features = false, features = ["rten_format"] }` [VERIFIED: `cargo info ocrs`, `cargo info rten`, `robertknight/ocrs/ocrs/Cargo.toml`]. Furthermore, `OcrEngineParams` is `#[non_exhaustive]`, requiring builder methods (`OcrEngineParams::default().with_detection_model(...).with_recognition_model(...).with_assume_single_column(true)`) rather than struct literals [VERIFIED: `robertknight/ocrs/ocrs/src/lib.rs`]. Also, `rten 0.28.0` declares MSRV `1.94.0` (`rust-version = "1.94.0"`), so root `Cargo.toml`'s `rust-version = "1.88"` should be bumped to `"1.94"` (local and CI toolchains are `1.101.0`).
2. **Exact official `.rten` model provenance & zero-TOCTOU loading:** Both official `.rten` weights remain actively published on Hugging Face (`robertknight/ocrs`): `text-detection-ssfbcj81.rten` (2,523,564 bytes, SHA-256 `614aafabf27c94d386f7aa036c967c2e47e4b9938fa11531ca8f5698c1ca4c36`) and `text-rec-checkpoint-s52qdbqt.rten` (9,716,444 bytes, SHA-256 `606d9a0414c6b73c99df75b707c11c70d1c8b12e1d4f900922e185fc37bfca65`) [VERIFIED: Hugging Face API `huggingface.co/api/models/robertknight/ocrs/tree/main`]. Reading each file once into `Vec<u8>` (with a 32 MiB size cap), checking SHA-256 with workspace `sha2`, and passing the verified buffer directly to `rten::Model::load(bytes)` eliminates TOCTOU races and fulfills D-05 and ASVS L2. In `src-tauri/tauri.conf.json`, Tauri v2's object-map `bundle.resources` syntax (`"../data/models/text-detection.rten": "models/text-detection.rten"`) avoids `_up_` path mangling; the `.rten` files must be committed before `tauri.conf.json` references them because `tauri::generate_context!()` checks paths at compile time.
3. **Existing workspace integration seams:** `SafeInputController` (`crates/prism-core/src/input.rs`) does not yet expose `move_mouse_normalized` or `scroll_mouse` methods — Phase 2 must add signal-checked wrappers for `QuestLogScanner` (D-13). `prism-core/src/engine.rs::vision_error_detail` exhaustively matches `VisionError`, so any new `VisionError` variants must be handled cleanly there without leaking host filesystem paths. And `[profile.dev.package.*]` `opt-level = 2` for `ocrs`, `rten`, `rten-gemm`, `rten-tensor`, `rten-imageproc`, `rten-vecmath`, `image`, and `imageproc` is mandatory so debug `cargo test` OCR runs complete in seconds rather than timing out.

**Primary recommendation:** Build Phase 2 in four crisp vertical layers: (1) workspace/crate wiring, pinned `.rten` model assets + Tauri resources, `safety_boundaries.rs` & `deny.toml` `ocrs`/`rten` allowlist, and declarative `data/vision/` + `data/dictionaries/` schemas; (2) DPI-aware `ViewportMapper`, HSV/scanline/NCC HUD detectors, expanded `GameFacts`, and `DebouncedVisionPipeline`; (3) lazy `OcrsRecognizer` (`TextRecognizer`), BSS UI preprocessor, hybrid NCC + fuzzy `QuestLogStitcher`, and `prism-core::quest_scanner::QuestLogScanner` with virtual-scroll simulator tests; and (4) deterministic multi-DPI/day-night synthetic PNG fixture corpus, seeded perturbation suite, and PII username-masking CLI helper.

## Architectural Responsibility Map

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|-------------|----------------|-----------|
| DPI/anchor ROI normalization (`ViewportMapper`), BGRA↔RGB/HSV transforms, sub-5 ms HUD detectors, `DebouncedVisionPipeline` | `crates/prism-vision` (Pure Perception) | `data/vision/` (Declarative Profiles) | Pure OS-agnostic image analysis operating solely on `prism_ports::FrameBuffer`; profile geometry lives in versioned TOML so Roblox UI updates and Phase 7 Calibration UI never require code forks (D-09, D-11). |
| Lazy neural OCR (`TextRecognizer` / `OcrsRecognizer`), SHA-256 model integrity check, game-UI preprocessing, `QuestLogStitcher`, BSS fuzzy normalization | `crates/prism-vision` (Pure Perception) | `data/models/`, `data/dictionaries/` | Keeps OCR weights external (`data/models/*.rten`) and vocabulary declarative (`data/dictionaries/bss_quests.toml`), while confining `ocrs`/`rten` strictly to `prism-vision` via `deny.toml` wrappers (D-05, D-06, D-08, D-13, D-16). |
| Quest Log scroll orchestration (`QuestLogScanner`) & `SafeInputController` mouse move/scroll wrappers | `crates/prism-core` (Pure Domain) | `crates/prism-ports` (Trait Ports) | Preserves Phase 1's single-writer `SafeInputController` invariant; `prism-vision` never touches input drivers or capture traits (D-13). |
| Virtual-scroll 8+ quest capture simulator, Layer 1 safety boundary enforcement (`ocrs`/`rten` allowlist) | `crates/prism-sim-harness` (Offline Test Harness) | `tests/fixtures/` (Versioned Corpus) | Verifies end-to-end scroll-and-stitch and safety guardrails deterministically in dual-OS CI without launching Roblox (D-08, D-13). |
| Multi-DPI/day-night PNG fixture corpus, ground-truth manifests, seeded perturbation suite, PII username scrubber CLI | `tests/fixtures/` + `prism-vision` test/bin harness | `crates/prism-sim-harness` | Keeps committed fixtures compact and uniform so real Roblox screenshots drop in with `source = "real"` at Milestone Checkpoint 1 without test rewrites (D-01..D-04). |
| External model & data resource bundling (`bundle.resources`) + runtime resource resolution helper | `src-tauri` (`prism-app` Host) | `data/models/`, `data/vision/`, `data/dictionaries/` | Wires `data/models/*.rten` into Tauri v2's `$RESOURCE/models/` layout without `include_bytes!`, preserving lean Rust binaries for Phase 8 NSIS packaging (D-05). |

## Standard Stack

### Core
| Library | Version | Purpose | Why Standard |
|---------|---------|---------|--------------|
| `image` | `0.25.10` | BGRA→RGB/Luma buffer conversion, ROI cropping, Lanczos3/Nearest upscaling, PNG fixture decoding/encoding | De facto Rust imaging crate (9.3M weekly downloads, MIT/Apache-2.0); enable `default-features = false, features = ["png", "rayon"]` to avoid heavyweight `avif`/`exr`/`tiff` transitive trees [VERIFIED: `cargo info image`, crates.io legitimacy check `OK`]. |
| `imageproc` | `0.27.0` | Normalized cross-correlation template matching (`match_template` + `MatchTemplateMethod::CrossCorrelationNormalized`), morphological/contrast ops, synthetic fixture drawing (`draw_text_mut`) | Pure-Rust CV primitives with zero OpenCV C++ DLL bloat (278k weekly downloads, MIT); enable `default-features = false, features = ["rayon", "text"]` (or keep `text` in dev-dependencies/feature for fixture generation) [VERIFIED: `cargo info imageproc`, crates.io legitimacy check `OK`]. |
| `ocrs` | `0.14.0` | Pure-Rust neural text detection & recognition (`OcrEngine`, `OcrEngineParams`, `ImageSource`, `TextLine`, `TextItem`) | 100% deterministic offline OCR with zero Windows language-pack dependencies and identical Linux/Windows CI behavior (57k weekly downloads, MIT/Apache-2.0); MUST use `default-features = false, features = ["rten"]` to load `.rten` models per D-05 [VERIFIED: `cargo info ocrs`, `robertknight/ocrs/ocrs/Cargo.toml`, crates.io legitimacy check `OK`]. |
| `rten` | `0.28.0` | Pure-Rust tensor inference runtime backing `ocrs` (`Model::load`) | Explicit paired runtime for `ocrs 0.14.0` (130k weekly downloads, MIT/Apache-2.0); MUST use `default-features = false, features = ["rten_format"]` to support `.rten` files via `flatbuffers` (Apache-2.0) and `rten-model-file` [VERIFIED: `cargo info rten`, `robertknight/rten/crates/rten/Cargo.toml`, crates.io legitimacy check `OK`]. |

### Supporting
| Library | Version | Purpose | When to Use |
|---------|---------|---------|-------------|
| `strsim` | `0.11.1` | Normalized Levenshtein / Damerau-Levenshtein / Jaro-Winkler fuzzy string similarity | Canonical BSS dictionary matching for bear headers, 17 fields, mobs, token families, and fuzzy quest-line deduplication fallback (27.9M weekly downloads, MIT) [VERIFIED: `cargo info strsim`, crates.io legitimacy check `OK`]. |
| `ab_glyph` | `0.2.33` | OpenType/TrueType font rasterization paired with `imageproc::drawing::draw_text_mut` | Deterministic cross-OS rendering of synthetic BSS Quest Log & Disconnect modal PNG fixtures (already pulled by `imageproc`'s `text` feature; 1.78M weekly downloads, Apache-2.0) [VERIFIED: `cargo info ab_glyph`, `cargo info imageproc`, crates.io legitimacy check `OK`]. |
| `sha2` *(already in workspace)* | `0.11.3` | Pinned SHA-256 verification of `data/models/*.rten` bytes before `rten::Model::load` | Reuse existing workspace dependency [VERIFIED: `Cargo.toml:35`] — zero new crypto crate needed. |
| `serde` / `toml` / `serde_json` *(already in workspace)* | `1.0.230` / `1.2.3` / `1.0.157` | Declarative `data/vision/*.toml`, `data/dictionaries/bss_quests.toml`, and `tests/fixtures/` manifest parsing | Reuse existing workspace dependencies [VERIFIED: `Cargo.toml:20-22`]. |
| `rand` / `rand_chacha` *(already in workspace)* | `0.10.5` / `0.10.1` | Seeded deterministic perturbation suite (`ChaCha8Rng`) in `cargo test` | Reuse existing workspace dependencies [VERIFIED: `Cargo.toml:33-34`]. |

### Alternatives Considered
| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| `ocrs 0.14.0` (`features = ["rten"]`) + `.rten` models | `ocrs 0.14.0` (`features = ["onnx"]`) + `.onnx` models | Upstream `ocrs 0.13.1` noted `.rten` will eventually be phased out in favor of `.onnx` inside `rten`, **however** D-05 explicitly locks `text-detection.rten` and `text-recognition.rten` under `data/models/`. Both `.rten` models are verified live on Hugging Face and fully supported by `ocrs 0.14.0` + `rten 0.28.0` with `features = ["rten"]` / `rten_format`. Plan MUST honor D-05 now; a future post-v1 upgrade can switch to `.onnx` behind the same `TextRecognizer` trait. |
| `image` (`default-features = false, features = ["png", "rayon"]`) | `image` default features | Default features compile `avif` (`ravif`/`rav1e`), `exr`, `tiff`, `webp`, `gif`, `jpeg`, slowing CI compiles and risking extra transitive licenses. Phase 2 only decodes/encodes PNG fixtures and processes in-memory BGRA buffers. |
| `strsim 0.11.1` | Hand-rolled Levenshtein DP | `strsim` is battle-tested, tiny, MIT-licensed, zero transitive deps, and provides `normalized_damerau_levenshtein` + `jaro_winkler` out of the box. |
| Committed Apache-2.0 TTF font (`tests/fixtures/fonts/`) for synthetic fixture generation | OS system fonts (`C:\Windows\Fonts\arial.ttf`) | OS fonts break cross-platform `ubuntu-latest` CI determinism and produce font-metric drift across machines. |

**Installation (`Cargo.toml` workspace additions):**
```toml
# Root Cargo.toml — bump MSRV from "1.88" to "1.94" (required by rten 0.28.0)
[workspace.package]
rust-version = "1.94"

[workspace.dependencies]
image = { version = "0.25.10", default-features = false, features = ["png", "rayon"] }
imageproc = { version = "0.27.0", default-features = false, features = ["rayon", "text"] }
ocrs = { version = "0.14.0", default-features = false, features = ["rten"] }
rten = { version = "0.28.0", default-features = false, features = ["rten_format"] }
strsim = "0.11.1"
ab_glyph = "0.2.33"

# CRITICAL: Without opt-level = 2 on rten/ocrs/imageproc, debug `cargo test` OCR takes 15-60s per image!
[profile.dev.package.ocrs]
opt-level = 2
[profile.dev.package.rten]
opt-level = 2
[profile.dev.package.rten-gemm]
opt-level = 2
[profile.dev.package.rten-tensor]
opt-level = 2
[profile.dev.package.rten-imageproc]
opt-level = 2
[profile.dev.package.rten-vecmath]
opt-level = 2
[profile.dev.package.rten-simd]
opt-level = 2
[profile.dev.package.image]
opt-level = 2
[profile.dev.package.imageproc]
opt-level = 2
```

**Version verification:** All crate versions and licenses were verified on 2026-12-31 via `cargo search`, `cargo info`, and `gsd-tools.cjs query package-legitimacy check --ecosystem crates`. Transitive dependencies checked (`png 0.18.1`, `flatbuffers 26.12.11`, `rten-model-file 0.28.0`, `rten-imageproc 0.28.0`, `rten-tensor 0.28.0`, `owned_ttf_parser 0.25.3`, `rayon 1.12.0`) all carry `MIT` or `Apache-2.0` licenses compatible with `deny.toml` [VERIFIED: `cargo info`].

## Package Legitimacy Audit

> Verified via `node "C:\Users\gokha\.agents\gsd-core\bin\gsd-tools.cjs" query package-legitimacy check --ecosystem crates image imageproc ocrs rten strsim ab_glyph` and `cargo info` on 2026-12-31.

| Package | Registry | Age (Published) | Downloads | Source Repo | Verdict | Disposition |
|---------|----------|-----------------|-----------|-------------|---------|-------------|
| `image` (`0.25.10`) | crates.io | 12 yrs (`2014-11-20`) | 9,317,659/wk | `https://github.com/image-rs/image` | `OK` | Approved (`MIT OR Apache-2.0`) |
| `imageproc` (`0.27.0`) | crates.io | 10 yrs (`2016-01-10`) | 278,440/wk | `https://github.com/image-rs/imageproc.git` | `OK` | Approved (`MIT`) |
| `ocrs` (`0.14.0`) | crates.io | 3 yrs (`2023-12-31`) | 57,471/wk | `https://github.com/robertknight/ocrs` | `OK` | Approved (`MIT OR Apache-2.0`, restrict to `prism-vision` via `deny.toml` wrappers) |
| `rten` (`0.28.0`) | crates.io | 3 yrs (`2023-12-31`) | 130,198/wk | `https://github.com/robertknight/rten` | `OK` | Approved (`MIT OR Apache-2.0`, restrict to `prism-vision`/`ocrs` via `deny.toml` wrappers) |
| `strsim` (`0.11.1`) | crates.io | 11 yrs (`2015-02-10`) | 27,920,799/wk | `https://github.com/rapidfuzz/strsim-rs` | `OK` | Approved (`MIT`) |
| `ab_glyph` (`0.2.33`) | crates.io | 6 yrs (`2020-04-10`) | 1,778,820/wk | `https://github.com/alexheretic/ab-glyph` | `OK` | Approved (`Apache-2.0`) |

**Packages removed due to `[SLOP]` verdict:** none
**Packages flagged as suspicious `[SUS]`:** none

## Architecture Patterns

### System Architecture Diagram

```text
                    [data/vision/default_profile.toml]     [data/dictionaries/bss_quests.toml]
                                    │                                       │
                                    ▼                                       │
  ┌─────────────────────────────────────────────────────────────────────┐   │
  │                     prism-vision (Pure Crate)                       │   │
  │                                                                     │   │
  │  FrameBuffer (BGRA8, W, H, dpi_scale, ts_ms)                        │   │
  │       │                                                             │   │
  │       ├──► 1. Buffer Validation (non-zero dims, exact 4*W*H bytes)  │   │
  │       │                                                             │   │
  │       ├──► 2. ViewportMapper (client-relative + DPI-scaled ROIs)    │   │
  │       │       │                                                     │   │
  │       │       ▼                                                     │   │
  │       │    3. HUD Anchor & Hygiene Pass (< 1 ms, non-OCR)           │   │
  │       │       • Roblox Topbar, Pollen Bar, Quest Panel bounds       │   │
  │       │       • chat_open / leaderboard_open flags                  │   │
  │       │       • Missing/occluded anchor? ──► Proportional DPI       │   │
  │       │         fallback + hud_anchors_detected=false (never Err)   │   │
  │       │                                                             │   │
  │       ├──► 4. Hot-Path Non-OCR Detectors (< 4 ms total)             │   │
  │       │       • Pollen Bar scanline HSV ratio ──► bag_fill_pct      │   │
  │       │       • Hive Prompt (ClaimHive / MakeHoney / None)          │   │
  │       │       • Hive Balloon HSV cluster ──► hive_balloon_present   │   │
  │       │       • Haste Buff icon/digit template ──► haste_stacks     │   │
  │       │       • Death vignette / health-0 cue ──► is_dead           │   │
  │       │       • Disconnect Modal geometry gate ──┐                  │   │
  │       │                                          │ (only if true)   │   │
  │       │                                          ▼                  │   │
  │       │                          [On-Demand TextRecognizer] ◄───────┼───┼── data/models/*.rten
  │       │                           (OnceLock lazy OcrsRecognizer +   │   │   (SHA-256 verified)
  │       │                            2x-3x Lanczos + contrast norm)   │   │
  │       │                                          │                  │   │
  │       │                                          ▼                  │   │
  │       │                          DisconnectReason (267/277/279/Idle)│   │
  │       │                                          │                  │   │
  │       ▼                                          ▼                  │   │
  │  GameFacts (+ SignalConfidences, HudAnchors)                        │   │
  │       │                                                             │   │
  │       ▼ (optional decorator)                                        │   │
  │  DebouncedVisionPipeline (N-frame stability + reset())              │   │
  └───────┬─────────────────────────────────────────────────────────────┘   │
          │                                                                 │
          │  On-Demand Quest Log Scan (Hexagonal Boundary - D-13)           │
  ┌───────▼─────────────────────────────────────────────────────────────┐   │
  │  prism-core::quest_scanner::QuestLogScanner                         │   │
  │   • Moves cursor into Quest Panel ROI via SafeInputController       │   │
  │   • Scrolls to top, then steps mouse_scroll(-N) + captures frames   │   │
  │   • Feeds frames to pure QuestLogStitcher until plateau/max_steps   │   │
  └──────────────────────────┬──────────────────────────────────────────┘   │
                             ▼                                              │
  ┌─────────────────────────────────────────────────────────────────────┐   │
  │  prism-vision::quest_log::QuestLogStitcher (100% Pure)              │   │
  │   • Crop Quest Panel ROI per frame ──► Detect bottom plateau (MAD)  │   │
  │   • 1D Vertical NCC seam alignment ──► Continuous panel strip       │   │
  │   • Game-UI preprocess (2x-3x upscale, polarity/contrast stretch)   │   │
  │   • TextRecognizer::recognize_lines() ──► (text, bounding_rect)     │   │
  │   • Correlate each line Y-band with visual green bar / Complete!    │   │
  │   • Fuzzy normalize via QuestDictionary (strsim) + numeric sanitize ◄───┘
  │   • Fuzzy dedup safety net ──► Lossless ParsedQuestLog              │
  └─────────────────────────────────────────────────────────────────────┘
```

### Recommended Project Structure

```text
data/
├── models/
│   ├── README.md                        # Upstream provenance, license (MIT/Apache-2.0), pinned SHA-256s
│   ├── text-detection.rten              # 2,523,564 bytes (pinned SHA-256)
│   └── text-recognition.rten            # 9,716,444 bytes (pinned SHA-256)
├── vision/
│   └── default_profile.toml             # Versioned anchor geometry, ROIs, HSV/NCC thresholds (D-09)
└── dictionaries/
    └── bss_quests.toml                  # 8 v1 bears + aliases, 17 fields, mobs, tokens, colors, keywords (D-16)

crates/prism-vision/
├── Cargo.toml                           # Pure crate: prism-ports, image, imageproc, ocrs, rten, strsim, sha2, serde, toml, thiserror
└── src/
    ├── lib.rs                           # Public re-exports, expanded GameFacts, VisionError, VisionPipeline, StubVisionPipeline
    ├── profile.rs                       # VisionProfile TOML schema, embedded default, runtime override loader + bounds validation
    ├── viewport.rs                      # ViewportMapper, AnchorKind, NormalizedRoi, PixelRect, BGRA cropping helpers
    ├── color.rs                         # Fast BGRA->HSV/Luma conversion, horizontal scanlines, contrast/polarity preprocessing
    ├── detectors/
    │   ├── mod.rs                       # DefaultVisionPipeline orchestrating anchor pass + sub-5ms HUD detectors
    │   ├── anchors.rs                   # Topbar, pollen bar, quest panel anchor detection + chat/leaderboard hygiene flags
    │   ├── pollen.rs                    # Scanline HSV/contrast backpack fill percentage (day/night robust)
    │   ├── hive.rs                      # HivePromptKind (ClaimHive/MakeHoney/None) + HiveBalloon HSV/shape detector
    │   ├── haste.rs                     # Buff strip Haste icon & 1..=10 stack count detector
    │   ├── death.rs                     # Character death red-vignette + empty health bar detector
    │   └── disconnect.rs                # Fast dark-modal geometry detector + on-demand OCR DisconnectReason classifier
    ├── debounce.rs                      # DebouncedVisionPipeline decorator (configurable N-frame window + reset())
    ├── ocr/
    │   ├── mod.rs                       # TextRecognizer trait, RecognizedLine { text, rect, confidence }, StubTextRecognizer
    │   ├── model_loader.rs              # Resource path resolution, 32 MiB cap, SHA-256 check, OnceLock lazy rten::Model::load
    │   ├── ocrs_recognizer.rs           # OcrsRecognizer wrapping ocrs::OcrEngine + 2x-3x Lanczos/contrast preprocessing
    │   └── dictionary.rs                # QuestDictionary loader (bss_quests.toml), numeric sanitizer (0/O, 1/I/l, commas), strsim matching
    ├── quest_log.rs                     # Pure QuestLogStitcher (1D vertical NCC strip stitch, plateau check, visual completion cues, ParsedQuestLog)
    ├── perturb.rs                       # Deterministic ChaCha8Rng perturbation transforms (brightness/contrast/night-tint, jitter, occlusions)
    └── scrub.rs                         # PII username-zone masker (chat + leaderboard redaction) for contributor screenshots

crates/prism-core/src/
├── input.rs                             # Add move_mouse_normalized() and scroll_mouse() to SafeInputController
├── engine.rs                            # Update vision_error_detail() for any new VisionError variants; preserve select_gameplay_phase()
└── quest_scanner.rs                     # Thin QuestLogScanner driving SafeInputController + ScreenCapture -> QuestLogStitcher (D-13)

tests/fixtures/
├── README.md                            # Drop-in instructions for real contributor captures + PII scrubbing CLI usage
├── fonts/
│   └── Roboto-Bold.ttf                  # Apache-2.0 font for deterministic cross-OS synthetic fixture generation
├── hud/
│   ├── manifest.toml                    # Typed ground-truth manifest (source: synthetic|real, W, H, dpi_scale, lighting, expected GameFacts)
│   └── *.png                            # Compact multi-DPI/day/night/modal/occlusion BSS fixtures (D-04 matrix)
└── quest_logs/
    ├── manifest.toml                    # Multi-frame scrolled 8+ quest sequences + expected ParsedQuestLog ground truth
    └── scroll_8plus_quests/*.png        # Overlapping virtual-scroll Quest Panel frames (8+ active quests incl. KnownV1 & Other bears)
```

### Pattern 1: Backwards-Compatible `GameFacts` Expansion & Graceful Anchor Fallback (D-10, D-12)

**What:** Extend `prism_vision::GameFacts` in place without breaking any Phase 1 consumer (`prism-core::engine::select_gameplay_phase`, `prism-plugins-api::StubGatherStrategy`, `prism-sim-harness`).
**Existing in-repo baseline** [VERIFIED: `crates/prism-vision/src/lib.rs:5-14`]:
```rust
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GameFacts {
    pub bag_fill_pct: f32,
    pub is_converting: bool,
    pub hive_slot: Option<u8>,
    pub is_disconnected: bool,
    pub is_dead: bool,
    pub haste_stacks: u8,
    pub frame_timestamp_ms: u64,
}
```
**Phase 2 expansion (strictly additive — all Phase 1 fields preserved with identical names, types, and `Default` semantics):**
- `pub disconnect_reason: Option<DisconnectReason>` (`Error267`, `Error277`, `Error279`, `IdleKick`, `Unknown`) — `Some(_)` iff `is_disconnected == true`.
- `pub hive_prompt: HivePromptKind` (`None`, `ClaimHive`, `MakeHoney`) — default `HivePromptKind::None`.
- `pub hive_balloon_present: bool` — default `false`.
- `pub hud_anchors_detected: bool` — default `false` (D-12).
- `pub hud_anchors: HudAnchors` (`topbar: Option<PixelRect>`, `pollen_bar: Option<PixelRect>`, `quest_panel: Option<PixelRect>`).
- `pub chat_open: bool` & `pub leaderboard_open: bool` — HUD hygiene flags (D-10, D-12).
- `pub confidences: SignalConfidences` — per-signal `f32` clamped to `0.0..=1.0` (`hud_anchors`, `bag_fill`, `hive_prompt`, `hive_balloon`, `haste_stacks`, `is_dead`, `disconnect`).

**Graceful fallback rule (D-12):** Valid non-zero BGRA frames NEVER return `Err(VisionError::...)` due to missing/occluded HUD anchors. Only structurally malformed frames (`InvalidFrameDimensions`, `InvalidPixelBufferLen`, non-finite/non-positive `dpi_scale`? — clamp invalid `dpi_scale <= 0.0` or reject cleanly; note existing tests use `dpi_scale: 1.0` and `1.25` [VERIFIED: `crates/prism-vision/src/lib.rs:76-129`]) return `VisionError`. When anchor detection fails or `chat_open`/`leaderboard_open` occludes an anchor, `ViewportMapper` computes proportional DPI-scaled fallback ROIs from `VisionProfile`, sets `hud_anchors_detected = false`, and multiplies affected `SignalConfidences` by a configurable fallback penalty (e.g., `0.6`).

### Pattern 2: Client-Relative + DPI-Aware `ViewportMapper` (D-09, Pitfall #3)

**What:** Roblox mixes **fixed-DPI-scaled chrome** (topbar height scales with `dpi_scale`, e.g., ~36–58 logical px × `dpi_scale`) with **proportional client anchors** (pollen/honey bar centered at `TopCenter`, quest panel anchored `Left` below topbar, hotbar/buffs anchored `BottomCenter`/`BottomLeft`, disconnect modal centered at `Center`).
**How to design `NormalizedRoi` in `data/vision/default_profile.toml`:**
- Represent each ROI with an `anchor: AnchorKind` (`TopLeft`, `TopCenter`, `TopRight`, `LeftCenter`, `Center`, `BottomLeft`, `BottomCenter`), relative center/origin offset `(x_frac, y_frac)` or DPI-scaled logical pixel offset `(dx_logical, dy_logical)`, and `(w_frac, h_frac)` (or DPI-scaled min/max pixel bounds), clamped strictly to `0..frame.width` and `0..frame.height`.
- Every detector reads pixels ONLY through `ViewportMapper::resolve_roi(&frame, &anchors, roi_id) -> PixelRect`, guaranteeing zero hardcoded 1080p pixel offsets anywhere in Rust code.
- When `anchors.pollen_bar` or `anchors.topbar` is detected dynamically, dependent ROIs (like the pollen scanline and `[E]` prompt directly below the pollen bar) refine their coordinates relative to the detected anchor rect — absorbing both 2–4 px jitter (D-03) and minor Roblox topbar height shifts!

### Pattern 3: Sub-5 ms Non-OCR Hot-Path Detectors (D-07)

All per-tick detectors operate directly on BGRA slices inside tight cropped ROIs (never allocating full-frame copies):
1. **BGRA Byte Order Discipline:** `FrameBuffer.bgra_pixels` is **BGRA8** (`[b, g, r, a]` per pixel) [VERIFIED: `crates/prism-ports/src/lib.rs:20-27`]. Converting directly to `(h, s, v)` or luminance `Y = (299*R + 587*G + 114*B) / 1000` inside each ROI takes microseconds with zero intermediate `RgbaImage` clone!
2. **Backpack Pollen Fill (`bag_fill_pct`):**
   - Locate the anchored pollen bar interior (excluding outer border & center text band by sampling upper + lower horizontal bands inside the bar and taking column-wise max-saturation / median-hue).
   - Classify each column across `0..bar_width` as **filled** (warm amber/yellow/orange/red BSS pollen hue `H ∈ [0°, 62°] ∪ [340°, 360°]`, `S ≥ 0.35`, `V ≥ 0.28` — tolerant to both day and night lighting!) vs **unfilled** (dark low-saturation charcoal/brown track `V < 0.26` or `S < 0.22`).
   - Find the rightmost contiguous filled column (robust against white center numeric text overlay like `"125,000 / 250,000"` by bridging narrow white/low-saturation text gaps of width ≤ `max_text_gap_px` when warm filled columns appear on the right!). Compute `bag_fill_pct = (filled_cols / total_cols) * 100.0`.
3. **Hive Prompt (`ClaimHive` vs `MakeHoney` vs `None`):**
   - Inspect the `[E]` interaction banner ROI below the top-center pollen bar.
   - Stage A: Detect the `[E]` keycap badge + pill banner frame via luminance/edge contrast + small 1-channel template NCC (`imageproc::template_matching::match_template` with `MatchTemplateMethod::CrossCorrelationNormalized` on a tiny ~20×20 resized keycap ROI — < 0.3 ms).
   - Stage B: Differentiate `ClaimHive` vs `MakeHoney` using distinct BSS visual cues (e.g., green/teal-accented `Claim Hive` vs amber/gold-accented `Make Honey` banner + secondary structural profile width/color signature, configurable in `default_profile.toml`). Never runs `ocrs` on hot-path ticks!
4. **Hive Balloon (`hive_balloon_present`):**
   - Inspect the upper-hive ROI above center (`TopCenter` lower band / `Center` upper band).
   - Detect high-saturation balloon canopy clusters (red/pink/magenta/cyan/gold Buoyant Bee balloon hues with `S ≥ 0.45`, `V ≥ 0.30` and contiguous cluster area above profile threshold, immune to dark night sky luminance shifts).
5. **Haste Stacks (`haste_stacks: 0..=10`):**
   - Scan fixed-aspect icon slots in the buff strip ROI (`BottomLeft` / above hotbar) for the Haste yellow/white lightning icon signature (HSV yellow-bright ratio + tiny normalized cross-correlation against an embedded 16×16 canonical Haste glyph mask).
   - Read the stack count (`1..=10`) from the slot's bottom-right stack badge using fast 0–9/10 bitmap template correlation (10 tiny ~8×10 grayscale templates -> < 0.2 ms, zero `ocrs`).
6. **Character Death (`is_dead`):**
   - Combine two lighting-invariant signals: (a) red screen-edge vignette saturation/red-dominance ratio (`R - max(G, B)` across the four perimeter bands) AND/OR (b) empty/red top-right health bar cue. Stabilized over 2–3 frames by `DebouncedVisionPipeline` so single-frame damage flashes never false-trigger death.
7. **Roblox Disconnect Modal (`is_disconnected` + `disconnect_reason`):**
   - Hot-path (< 0.5 ms): Detect the centered charcoal-gray modal card (`#393B3D` / `#232527` low-saturation dark interior with uniform luminance variance) flanked by dimmed backdrop and a bright white/gray button bar at the bottom of the card.
   - **On-demand OCR trigger (D-07):** ONLY when the fast modal geometry detector fires (`modal_score >= threshold`), crop the modal text ROI, run game-UI preprocessing + `TextRecognizer::recognize_lines()`, and classify `Error267` (`"267"` / `"kicked"`), `Error277` (`"277"` / `"check your internet"`), `Error279` (`"279"` / `"failed to connect"`), `IdleKick` (`"278"` / `"idle"` / `"20 minutes"`), or `Unknown`.

### Pattern 4: Stateless `VisionPipeline` + Composable `DebouncedVisionPipeline` (D-11)

**What:** Wrap any `P: VisionPipeline` inside `DebouncedVisionPipeline<P>` with per-signal hysteresis counters (`bag_full_frames`, `death_frames`, `disconnect_frames`, `hive_prompt_frames`, default e.g. `2` or `3` frames):
- Continuous values (`bag_fill_pct`, `haste_stacks`, `hud_anchors`, `confidences`) pass through from the latest frame (or optionally require `N` consecutive frames at/above threshold before latching boolean triggers `is_dead`, `is_disconnected`, `is_converting`, and `bag_full` hysteresis).
- Wait: note how `prism-core::engine::select_gameplay_phase` checks `facts.bag_fill_pct >= BAG_FULL_THRESHOLD_PCT` (`95.0`) [VERIFIED: `crates/prism-core/src/engine.rs:21,165`]. So for `bag_fill_pct` stabilization, `DebouncedVisionPipeline` should retain the last non-full `bag_fill_pct` (capped `< threshold` or rolling median of the last `N` frames) until `N` consecutive frames report `>= threshold`! That way `select_gameplay_phase` gets true N-frame debouncing without changing its signature!
- Expose `pub fn reset(&mut self)` to clear all consecutive-frame counters cleanly on pause, resume, or focus loss (D-11).

### Pattern 5: Hybrid 1D Vertical NCC Scroll-Stitching + Lossless `ParsedQuestLog` (D-13..D-16)

**What:**
1. **`QuestLogScanner` in `prism-core` (`crates/prism-core/src/quest_scanner.rs`):**
   - Takes `&mut SafeInputController<I, C>`, `&S` (`ScreenCapture`), `WindowId`, `&RunSignal`, `&mut QuestLogStitcher<R>`, and `QuestScanConfig` (panel cursor point, scroll notches per step, settle wait ms, max scroll steps e.g. 24).
   - Moves mouse into the Quest Panel ROI via `SafeInputController::move_mouse_normalized`, scrolls cleanly to the top, captures frame 0, then loops: `mouse_scroll(-scroll_notches)` → interruptible settle wait (`SafeInputController::wait`) → capture next frame → ask `QuestLogStitcher::is_bottom_plateau(prev_crop, curr_crop)` (normalized mean absolute difference `< plateau_threshold` over `2` consecutive identical frames → stop early!). Aborts cleanly with zero stuck inputs if `RunSignal` interrupts!
2. **Pure `QuestLogStitcher` in `prism-vision` (`crates/prism-vision/src/quest_log.rs`):**
   - **Step 1 — Panel Crop & Row Signature:** Crop each captured frame to the detected/fallback `quest_panel` ROI (excluding scrollbar track on the far right edge so the moving scrollbar thumb does NOT corrupt overlap correlation!).
   - **Step 2 — 1D Vertical NCC Seam Alignment (D-14):** Compute per-row horizontal luminance/gradient profiles (or stride-2 grayscale strips) of the bottom overlap window of frame `k` against candidate vertical shifts `dy ∈ [min_shift..=max_shift]` of frame `k+1` using zero-mean Normalized Cross-Correlation (NCC). When peak NCC ≥ `seam_confidence_threshold` (e.g., `0.85`), append ONLY rows `overlap_height..frame_height` of frame `k+1` onto the continuous stitched RGB strip! (If a scroll jump exceeds overlap or NCC falls below threshold, start a new strip segment and let the text-level fuzzy deduplicator merge any repeated lines!)
   - **Step 3 — Game-UI Preprocessing & Single-Column `ocrs` (D-08):** Upscale each stitched strip 2× (or 3× for 720p/small text) via `image::imageops::FilterType::Lanczos3`, stretch contrast, normalize polarity (dark text on light background — `ocrs` models are trained primarily on dark-on-light document text, so inverting BSS's light-text-on-dark-brown/charcoal quest cards dramatically boosts accuracy!), and call `TextRecognizer::recognize_lines()` with `assume_single_column = true`.
   - **Step 4 — Visual Completion Cue Pairing (D-16):** For each recognized objective line with bounding rect `(y_top..y_bottom)` in the original (pre-upscale) stitched strip coordinates, sample the progress-bar band directly behind/beneath that line in the color stitched strip to measure:
     - `visual_progress_ratio: Option<f32>` (fraction of bright green `#4CAF50`-hue progress fill across the objective bar width)
     - `visually_complete: bool` (green fill `>= 0.98` OR `"Complete!"` marker detected)
     - Combine with numeric `current / target` so `49,999 / 50,000` is NEVER flagged complete (`is_complete` requires `current >= target && target > 0` OR explicit `Complete!` marker + high green bar ratio; if numeric says `current < target`, NEVER report ready for turn-in even if bar looks ~99% green!).
   - **Step 5 — Lossless Normalization & Fuzzy Deduplication (D-15, D-16):**
     - Sanitize OCR numeric confusions inside numeric tokens: `O`/`o` → `0`, `I`/`l`/`|` → `1`, `S` → `5` (only inside digit-heavy spans), strip `,` thousand separators (`"50,000"` → `50_000`), and parse `"current/target"` / `"current / target"` patterns.
     - Match bear headers via `strsim::normalized_damerau_levenshtein` against `data/dictionaries/bss_quests.toml`: classify into `QuestBearId::KnownV1(V1Bear)` (`BlackBear`, `MotherBear`, `BrownBear`, `PandaBear`, `ScienceBear`, `PolarBear`, `GiftedBuckoBee`, `GiftedRileyBee`) vs `QuestBearId::Other(String)` (e.g., `"Spirit Bear"`, `"Onett"`, `"Dapper Bear"`, unknown event NPCs).
     - Normalize objective descriptions against the canonical 17 fields, mobs, pollen colors, and token families; preserve `raw_ocr_text`, `normalized_description`, `current`, `target`, `visual_progress_ratio`, `visually_complete`, `confidence`, and `unrecognized: bool` on EVERY objective — never silently dropping unknown lines!
     - Run a text-level fuzzy deduplication pass across overlapping segments (matching same bear + normalized objective similarity ≥ `0.88`) so scroll jitter never duplicates an objective.

### Anti-Patterns to Avoid
- **Struct-literal `OcrEngineParams { ... }`:** `ocrs 0.14.0` marks `OcrEngineParams` `#[non_exhaustive]` [VERIFIED: `robertknight/ocrs/ocrs/src/lib.rs:92`]. Always use `OcrEngineParams::default().with_detection_model(...).with_recognition_model(...)`.
- **Running `ocrs` on default Cargo features for `.rten` files:** `ocrs 0.14.0` defaults to `["export-wasm", "onnx"]`, which fails at runtime when loading `.rten` files! Always set `default-features = false, features = ["rten"]` on `ocrs` and `features = ["rten_format"]` on `rten`.
- **Including the scrollbar column in 1D vertical NCC stitching:** Because the scrollbar thumb moves downward as the list scrolls upward, including the rightmost ~8% of the Quest Panel ROI degrades NCC peak accuracy and can cause false plateau detection. Always exclude the scrollbar margin before computing vertical NCC and frame-diff plateaus.
- **Using `include_bytes!` for `.rten` models:** Violates D-05, bloats every compiled Rust test/app binary by 12.2 MB, and slows incremental link times. Always load externally via `data/models/` (dev/CI) or Tauri `BaseDirectory::Resource` (bundled app).
- **Running `ocrs` on every `VisionPipeline::analyze()` tick:** Violates D-07 and burns CPU overnight. Guard disconnect OCR strictly behind the sub-1 ms modal geometry gate.
- **Failing valid occluded frames with `Err(VisionError)`:** Violates D-12. Only malformed `FrameBuffer` dimensions/lengths may return `VisionError`.

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| Neural text detection & line recognition | Custom glyph slicer or character classifier | `ocrs` (`0.14.0`) + `rten` (`0.28.0`) | Handles variable DPI sizes, anti-aliased BSS fonts, kerning, and arbitrary new BSS update text without per-font training. |
| Fuzzy BSS dictionary matching & line dedup | Custom recursive edit-distance loops | `strsim` (`0.11.1`) (`normalized_damerau_levenshtein`, `jaro_winkler`) | Correctly handles Unicode, transpositions (`"Beelte"` → `"Beetle"`), and runs in microseconds with zero bugs. |
| 2D template matching & image resizing | Hand-written nested-loop NCC / bicubic resampler | `image::imageops::resize(..., FilterType::Lanczos3)` + `imageproc::template_matching::match_template(..., MatchTemplateMethod::CrossCorrelationNormalized)` | SIMD/rayon-accelerated, well-tested edge clamping, and avoids off-by-one window bounds panics. |
| Cryptographic SHA-256 model integrity check | Custom hash or naive file-length check | `sha2::Sha256` (already in workspace `Cargo.toml`) | Prevents corrupted or tampered `.rten` weights from loading into `rten::Model::load`. |
| Deterministic perturbation RNG | Custom LCG or `SystemTime`-seeded `rand::rng()` | `rand_chacha::ChaCha8Rng::seed_from_u64` (already in workspace `Cargo.toml`) | Produces bit-exact reproducible perturbations across Windows & Linux CI runs. |

**Key insight:** Only the thin 1D vertical row-profile NCC stitcher for Quest Log scrolling should be custom-written (~60 lines of pure arithmetic over row luminance means/gradients), because Quest Log scrolling is strictly 1D vertical translation and 2D template matching across full 300×700 panel crops would be 100× slower for zero accuracy gain.

## Common Pitfalls

### Pitfall 1: `ocrs 0.14.0` Fails to Load `.rten` Models Under Default Features
**What goes wrong:** Adding `ocrs = "0.14.0"` and `rten = "0.28.0"` with default features compiles cleanly, then fails at runtime on `rten::Model::load` with `UnknownFileType` / unsupported format when loading `data/models/text-detection.rten`.
**Why it happens:** In `ocrs 0.13.1` / `0.14.0`, upstream changed `default = ["export-wasm", "onnx"]` (`rten/onnx_format`), making `rten` (`rten/rten_format`) an opt-in feature [VERIFIED: `robertknight/ocrs/ocrs/Cargo.toml:30-36`, `CHANGELOG.md`].
**How to avoid:** Declare `ocrs = { version = "0.14.0", default-features = false, features = ["rten"] }` and `rten = { version = "0.28.0", default-features = false, features = ["rten_format"] }` in workspace `Cargo.toml`, and add an integration test that loads the real `.rten` files from `data/models/`.
**Warning signs:** `rten::Model::load` returns an error mentioning `.rten` format or `UnknownFileType`.

### Pitfall 2: Debug-Mode `cargo test` OCR Timeout Without `[profile.dev.package.*]`
**What goes wrong:** Running `cargo test -p prism-vision` with real `ocrs` neural inference takes 20–60 seconds *per image* in unoptimized debug builds, making the multi-fixture + perturbation test suite unbearably slow in dev and CI.
**Why it happens:** `rten-gemm` matrix multiplications and `imageproc` convolution loops rely heavily on LLVM auto-vectorization and inlining, which are disabled at `opt-level = 0`.
**How to avoid:** Add `[profile.dev.package.rten] opt-level = 2` (and for `rten-gemm`, `rten-tensor`, `rten-imageproc`, `rten-vecmath`, `rten-simd`, `ocrs`, `image`, `imageproc`) in root `Cargo.toml`. First compile takes a few extra seconds (cached by `Swatinem/rust-cache@v2` in CI), and OCR inference drops from ~30s to ~150–400ms!
**Warning signs:** Any single OCR unit test taking > 2 seconds in `cargo test`.

### Pitfall 3: Feeding Light-on-Dark Game UI Directly into `ocrs`
**What goes wrong:** `ocrs` misses entire white/yellow quest lines on BSS's dark brown/charcoal semi-transparent quest panel or drops thin characters (`1`, `I`, `,`, `/`) at 1080p/720p.
**Why it happens:** `ocrs`'s CRNN & U-Net models were trained predominantly on dark ink on light paper at document DPI (~24–48 px character height). Small 11–14 px white game UI text on a dark background is out-of-distribution.
**How to avoid:** Always run the game-UI preprocessor (D-08) before `ImageSource::from_bytes`: (1) crop tight ROI, (2) convert to grayscale/luminance, (3) detect median background luminance — if dark (`median < 128`), invert to dark-text-on-light-background, (4) percentile contrast stretch (`p5..p98` → `0..255`), and (5) upscale 2×–3× (`Lanczos3`) so line height lands around ~32–48 px, plus add a small clean white padding border (12–16 px) around the crop so `ocrs`'s text detector never clips edge characters!
**Warning signs:** `engine.detect_words()` returns empty or misses the first/last line of the Quest Panel crop.

### Pitfall 4: Workspace MSRV (`rust-version = "1.88"` vs `rten 0.28.0`'s `1.94.0`) and `VisionError` Exhaustiveness
**What goes wrong:** Adding `rten 0.28.0` triggers MSRV mismatch warnings/errors against workspace `rust-version = "1.88"` [VERIFIED: `Cargo.toml:9`, `cargo info rten`], and adding any variant to `VisionError` breaks `prism-core/src/engine.rs::vision_error_detail` [VERIFIED: `crates/prism-core/src/engine.rs:88-97`].
**Why it happens:** `rten` bumped MSRV to `1.94.0` in v0.26+; `prism-core` exhaustively matches `VisionError` to produce sanitized `IpcError` envelopes without host path leakage.
**How to avoid:** Update root `Cargo.toml` `rust-version = "1.94"` (matches installed `rustc 1.101.0` and CI `stable`), and update `vision_error_detail()` in `crates/prism-core/src/engine.rs` whenever new `VisionError` variants (e.g., `ModelIntegrityMismatch`, `ModelLoadFailed`, `OcrFailed`, `InvalidProfile`) are introduced — keeping error details strictly sanitized (error kind/code only, NEVER raw filesystem paths!).

### Pitfall 5: `tauri::generate_context!()` Compile Failure When `bundle.resources` Precedes Model Commit
**What goes wrong:** Adding `"../data/models/text-detection.rten"` to `src-tauri/tauri.conf.json` before the `.rten` files exist on disk causes `cargo test --workspace` and `src-tauri/build.rs` to fail immediately during macro expansion.
**Why it happens:** `tauri-build` resolves and verifies declared `bundle.resources` paths at compile time even when `bundle.active` is `false`.
**How to avoid:** Commit `data/models/text-detection.rten` and `data/models/text-recognition.rten` (with verified SHA-256) in Wave 1 BEFORE editing `src-tauri/tauri.conf.json`.

### Pitfall 6: `safety_boundaries.rs` & `deny.toml` Cross-Layer Drift
**What goes wrong:** Adding `ocrs`/`rten` wrapper rules to `deny.toml` without updating `crates/prism-sim-harness/tests/safety_boundaries.rs` (or vice versa) breaks `workspace_guardrail_configs_align_with_layer_1` or lets `prism-core` accidentally import `ocrs`.
**Why it happens:** Layer 1 (`safety_boundaries.rs`) explicitly parses and cross-checks Layer 3 (`deny.toml`) [VERIFIED: `crates/prism-sim-harness/tests/safety_boundaries.rs:505-700`].
**How to avoid:** Add explicit `ocrs` (`wrappers = ["prism-vision"]`) and `rten` (`wrappers = ["prism-vision", "ocrs"]`) entries in `deny.toml` AND corresponding allowlist/isolation verification + negative tests in `safety_boundaries.rs`, preserving the existing repo-wide bans on `ort`, `opencv`, `candle-core`, `candle-nn`, and `tch`.

## Code Examples

### Verified In-Repo Contracts (Verbatim Baseline)

`FrameBuffer` and port methods [VERIFIED: `crates/prism-ports/src/lib.rs:20-27`, `crates/prism-ports/src/lib.rs:344-357`]:
```rust
/// Tightly packed BGRA8 frame captured from the game client viewport.
#[derive(Debug, Clone, PartialEq)]
pub struct FrameBuffer {
    pub width: u32,
    pub height: u32,
    pub dpi_scale: f32,
    pub captured_at_ms: u64,
    pub bgra_pixels: Vec<u8>,
}

pub trait ScreenCapture: Send + Sync {
    fn capture_client_frame(&self, window: WindowId) -> Result<FrameBuffer, CaptureError>;
}

pub trait InputDriver: Send {
    fn key_down(&mut self, key: LogicalKey) -> Result<(), InputError>;
    fn key_up(&mut self, key: LogicalKey) -> Result<(), InputError>;
    fn mouse_move_normalized(&mut self, x_norm: f32, y_norm: f32) -> Result<(), InputError>;
    fn mouse_move_relative(&mut self, dx: i32, dy: i32) -> Result<(), InputError>;
    fn mouse_down(&mut self, button: MouseButton) -> Result<(), InputError>;
    fn mouse_up(&mut self, button: MouseButton) -> Result<(), InputError>;
    fn mouse_scroll(&mut self, delta_notches: i32) -> Result<(), InputError>;
}
```

`select_gameplay_phase` consumer contract [VERIFIED: `crates/prism-core/src/engine.rs:155-169`]:
```rust
pub fn select_gameplay_phase(facts: &GameFacts, requires_hive_claim: bool) -> GameplayPhase {
    if facts.is_disconnected {
        GameplayPhase::Reconnecting
    } else if facts.is_dead {
        GameplayPhase::Recovering
    } else if requires_hive_claim && facts.hive_slot.is_none() {
        GameplayPhase::ClaimingHive
    } else if facts.is_converting {
        GameplayPhase::Converting
    } else if facts.bag_fill_pct >= BAG_FULL_THRESHOLD_PCT {
        GameplayPhase::ReturningToHive
    } else {
        GameplayPhase::Gathering
    }
}
```

### Lazy SHA-256-Verified `ocrs 0.14.0` + `rten 0.28.0` Model Loading (`TextRecognizer`)
```rust
// Verified against ocrs 0.14.0 (robertknight/ocrs/ocrs/src/lib.rs) and rten 0.28.0 (crates/rten/src/model.rs)
use std::fs;
use std::path::Path;
use std::sync::OnceLock;

use ocrs::{ImageSource, OcrEngine, OcrEngineParams, TextItem};
use rten::Model;
use sha2::{Digest, Sha256};

pub const DETECTION_MODEL_FILENAME: &str = "text-detection.rten";
pub const RECOGNITION_MODEL_FILENAME: &str = "text-recognition.rten";
pub const DETECTION_MODEL_SHA256: &str =
    "614aafabf27c94d386f7aa036c967c2e47e4b9938fa11531ca8f5698c1ca4c36";
pub const RECOGNITION_MODEL_SHA256: &str =
    "606d9a0414c6b73c99df75b707c11c70d1c8b12e1d4f900922e185fc37bfca65";
pub const MAX_MODEL_FILE_BYTES: u64 = 32 * 1024 * 1024; // 32 MiB DoS cap (ASVS V5)

fn load_verified_rten_model(path: &Path, expected_sha256: &str) -> Result<Model, VisionError> {
    let meta = fs::metadata(path).map_err(|_| VisionError::ModelLoadFailed("metadata"))?;
    if meta.len() == 0 || meta.len() > MAX_MODEL_FILE_BYTES {
        return Err(VisionError::ModelLoadFailed("file_size_out_of_bounds"));
    }
    let bytes = fs::read(path).map_err(|_| VisionError::ModelLoadFailed("read"))?;
    let digest = Sha256::digest(&bytes);
    let actual_hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    if actual_hex != expected_sha256 {
        return Err(VisionError::ModelIntegrityMismatch);
    }
    Model::load(bytes).map_err(|_| VisionError::ModelLoadFailed("rten_parse"))
}

fn build_ocrs_engine(model_dir: &Path) -> Result<OcrEngine, VisionError> {
    let det = load_verified_rten_model(
        &model_dir.join(DETECTION_MODEL_FILENAME),
        DETECTION_MODEL_SHA256,
    )?;
    let rec = load_verified_rten_model(
        &model_dir.join(RECOGNITION_MODEL_FILENAME),
        RECOGNITION_MODEL_SHA256,
    )?;
    let params = OcrEngineParams::default()
        .with_detection_model(Some(det))
        .with_recognition_model(Some(rec))
        .with_assume_single_column(true);
    OcrEngine::new(params).map_err(|_| VisionError::OcrFailed("engine_init"))
}

// Per-line recognition returning text + bounding rect for visual progress-bar correlation:
fn run_ocrs_lines(engine: &OcrEngine, rgb: &image::RgbImage) -> Result<Vec<(String, [i32; 4])>, VisionError> {
    let src = ImageSource::from_bytes(rgb.as_raw(), rgb.dimensions())
        .map_err(|_| VisionError::OcrFailed("image_source"))?;
    let input = engine.prepare_input(src).map_err(|_| VisionError::OcrFailed("prepare"))?;
    let words = engine.detect_words(&input).map_err(|_| VisionError::OcrFailed("detect"))?;
    let line_rects = engine.find_text_lines(&input, &words);
    let lines = engine.recognize_text(&input, &line_rects).map_err(|_| VisionError::OcrFailed("recognize"))?;
    let mut out = Vec::new();
    for line in lines.into_iter().flatten() {
        let text = line.to_string();
        if text.trim().is_empty() {
            continue;
        }
        let r = line.bounding_rect();
        out.push((text, [r.left(), r.top(), r.right(), r.bottom()]));
    }
    Ok(out)
}
```

### Tauri v2 External Resource Bundling (`src-tauri/tauri.conf.json`)
```json
// Source: https://v2.tauri.app/develop/resources/ (object-map syntax avoids `_up_` path mangling)
{
  "bundle": {
    "active": false,
    "resources": {
      "../data/models/text-detection.rten": "models/text-detection.rten",
      "../data/models/text-recognition.rten": "models/text-recognition.rten",
      "../data/vision/default_profile.toml": "vision/default_profile.toml",
      "../data/dictionaries/bss_quests.toml": "dictionaries/bss_quests.toml"
    },
    "icon": [
      "icons/32x32.png",
      "icons/128x128.png",
      "icons/icon.ico"
    ]
  }
}
```
And runtime resolution inside `src-tauri` (falling back to workspace `data/models/` in dev):
```rust
let bundled_dir = app.path().resolve("models", tauri::path::BaseDirectory::Resource).ok();
```

### `SafeInputController` Mouse Move & Scroll Extension (`crates/prism-core/src/input.rs`)
```rust
// Extends existing SafeInputController [VERIFIED: crates/prism-core/src/input.rs:25-30]
pub fn move_mouse_normalized(
    &mut self,
    x_norm: f32,
    y_norm: f32,
    signal: &RunSignal,
) -> Result<StepOutcome, InputError> {
    if let Some(state) = signal.interrupted_state() {
        self.release_all_held();
        return Ok(StepOutcome::Interrupted(state));
    }
    if !x_norm.is_finite() || !y_norm.is_finite() || !(0.0..=1.0).contains(&x_norm) || !(0.0..=1.0).contains(&y_norm) {
        return Err(InputError::InvalidCoordinate(format!(
            "normalized coordinate out of 0.0..=1.0: ({x_norm}, {y_norm})"
        )));
    }
    self.driver.mouse_move_normalized(x_norm, y_norm)?;
    Ok(StepOutcome::Completed)
}

pub fn scroll_mouse(
    &mut self,
    delta_notches: i32,
    signal: &RunSignal,
) -> Result<StepOutcome, InputError> {
    if let Some(state) = signal.interrupted_state() {
        self.release_all_held();
        return Ok(StepOutcome::Interrupted(state));
    }
    self.driver.mouse_scroll(delta_notches)?;
    Ok(StepOutcome::Completed)
}
```

## State of the Art

| Old Approach | Current Approach | When Changed | Impact |
|--------------|------------------|--------------|--------|
| `ocrs` `.rten` format enabled by default (`0.10`–`0.12`) | `ocrs 0.13.1` / `0.14.0` defaults to `onnx` (`rten/onnx_format`); `.rten` requires explicit `features = ["rten"]` + `rten/rten_format` | Sep–Nov 2026 (`ocrs 0.13.1` / `0.14.0`) | Must explicitly enable `features = ["rten"]` to honor D-05's `.rten` files; `.onnx` migration remains a drop-in post-v1 swap behind `TextRecognizer` if `rten` drops `.rten` in a future major release. |
| `ocrs` returning `anyhow::Error` & struct-literal `OcrEngineParams` | `ocrs 0.14.0` returns typed `OcrError` and uses `#[non_exhaustive]` builder methods (`with_detection_model`, `with_assume_single_column`) | Nov 2026 (`ocrs 0.14.0`) | Cleaner `thiserror` error mapping and single-column Quest Panel layout accuracy (`with_assume_single_column(true)`). |
| Tauri v1 / array-only `bundle.resources` (`../` -> `_up_`) | Tauri v2 object-map `bundle.resources` (`"../data/models/a.rten": "models/a.rten"`) | Tauri v2 stable (`2.x`) | Clean `$RESOURCE/models/` runtime paths across Windows NSIS bundles and dev runs. |

**Deprecated/outdated:**
- `ocrs-models.s3-accelerate.amazonaws.com/*.rten`: Upstream `download-models.sh` moved to `.onnx` and added a notice advising downstream apps to bundle/host their own copy of models [VERIFIED: `robertknight/ocrs/ocrs/examples/download-models.sh`]. Official `.rten` files are hosted on Hugging Face (`https://huggingface.co/robertknight/ocrs/resolve/main/text-detection-ssfbcj81.rten` and `text-rec-checkpoint-s52qdbqt.rten`) and committed directly to `data/models/` per D-05.

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | Synthetic BSS HUD fixtures rendered with `Roboto-Bold.ttf` (Apache-2.0) and BSS-calibrated HSV palettes accurately model live Roblox BSS visual proportions and font contrast sufficiently to validate pipeline logic before Milestone Checkpoint 1 real captures drop in. | Architecture Patterns / Fixture Corpus | Medium — HSV hue windows or anchor offsets may need minor TOML tuning in `data/vision/default_profile.toml` when real Roblox screenshots are added at Milestone Checkpoint 1 (mitigated by D-01 drop-in manifest harness & D-09 declarative TOML profile). |
| A2 | Per-tick non-OCR HUD pipeline executes in `< 5 ms` on 1080p–4K frames when compiled with `[profile.dev.package.*] opt-level = 2` (and `< 1–2 ms` in `--release`) because detectors only read cropped ROIs without cloning the full BGRA buffer. | Summary / Architecture Patterns | Low — easily benchmarked with an automated timing budget assertion in `cargo test` (`--release` / `opt-level = 2`). |
| A3 | `ocrs 0.14.0` achieves high accuracy (`>= 95%` character / `100%` post-dictionary-normalized quest accuracy) on 2×–3× upscaled, polarity-inverted BSS Quest Log strips rendered with sans-serif game fonts. | Pattern 5 / Pitfall 3 | Medium — verified empirically in Phase 2 integration tests against real `ocrs` + `.rten` models; if thin punctuation (`/` or `,`) drops on specific sizes, `OcrEngineParams::with_decode_method(DecodeMethod::BeamSearch { width: 100 })` or 3× upscaling can be enabled inside `OcrsRecognizer`. |
| A4 | All 17 BSS fields (`Sunflower`, `Dandelion`, `Mushroom`, `Blue Flower`, `Clover`, `Spider`, `Strawberry`, `Bamboo`, `Pineapple`, `Stump`, `Cactus`, `Pumpkin`, `Pine Tree`, `Rose`, `Mountain Top`, `Coconut`, `Pepper`) and 8 v1 bears match current live BSS quest log naming verbatim. | Pattern 5 / `bss_quests.toml` | Low — declarative TOML dictionary at `data/dictionaries/bss_quests.toml` supports multiple aliases per bear/field/mob and can be patched without code changes. |

## Open Questions

None — all architectural, packaging, fixture matrix, schema, and boundary decisions for Phase 2 are explicitly locked in `02-CONTEXT.md` (D-01 through D-16), and empirical calibration against live Roblox screenshots is staged via the D-01 drop-in manifest harness for Milestone Checkpoint 1 (Phase 5).

## Environment Availability

| Dependency | Required By | Available | Version | Fallback |
|------------|------------|-----------|---------|----------|
| `rustc` / `cargo` | Building & testing workspace crates (`rten 0.28.0` requires `>= 1.94.0`) | ✓ | `1.101.0` | — |
| `node` / `pnpm` | Existing workspace CI/UI checks | ✓ | `v26.15.0` / `10.26.1` | — |
| `cargo-deny` CLI | Local Layer 3 license/ban verification | ✗ | — | CI enforces `EmbarkStudios/cargo-deny-action@v2` in `linux-pure-and-ui`; install locally via `cargo install cargo-deny` if desired, and Layer 1 `safety_boundaries.rs` checks `deny.toml` structure locally. |
| HTTPS access to `huggingface.co` | One-time download of `text-detection.rten` & `text-recognition.rten` into `data/models/` | ✓ | Verified via API query | Commit files once in Wave 1; all subsequent dev & CI builds are 100% offline (D-05). |

**Missing dependencies with no fallback:** None.
**Missing dependencies with fallback:** `cargo-deny` local CLI (enforced automatically by GitHub Actions `EmbarkStudios/cargo-deny-action@v2` and locally mirrored by `safety_boundaries.rs`).

## Validation Architecture

### Test Framework
| Property | Value |
|----------|-------|
| Framework | Rust built-in `cargo test` (`rustc 1.101.0`) + `insta 1.49.0` (JSON snapshots) |
| Config file | Workspace `Cargo.toml` + `.cargo/config.toml` + `clippy.toml` + `deny.toml` |
| Quick run command | `cargo test -p prism-vision` |
| Full suite command | `cargo test -p prism-protocol -p prism-ports -p prism-plugins-api -p prism-vision -p prism-core -p prism-sim-harness` (and `cargo test --workspace` on Windows) |

### Phase Requirements → Test Map
| Req ID | Behavior | Test Type | Automated Command | File Exists? |
|--------|----------|-----------|-------------------|-------------|
| FOUND-03 | Versioned multi-DPI (`1080p@100%`, `1080p@125%`, `1440p@125%`, `1440p@150%`, `4K@150%`, `1280x720`/`1366x768`) and day/night fixture matrix loads from `tests/fixtures/` manifests and passes all detector/OCR assertions | integration | `cargo test -p prism-vision --test hud_fixtures` | ❌ Wave 0 |
| FOUND-03 | Seeded deterministic perturbation suite (brightness/contrast/night-tint, 2–4 px jitter, chat/leaderboard/banner occlusions) passes without regressions + PII username scrubber redacts chat/leaderboard zones cleanly | integration / unit | `cargo test -p prism-vision --test perturbations` | ❌ Wave 0 |
| VISN-02 | `ViewportMapper` & declarative `data/vision/default_profile.toml` accurately classify HUD anchors, backpack `bag_fill_pct`, `HivePromptKind`, `hive_balloon_present`, `haste_stacks`, `is_dead`, `DisconnectReason`, HUD hygiene flags (`chat_open`, `leaderboard_open`), graceful anchor-loss fallback, and `DebouncedVisionPipeline` hysteresis/reset | unit / integration | `cargo test -p prism-vision` | ✅ (`crates/prism-vision/src/lib.rs` stub — expand in Phase 2) |
| VISN-03 | Bundled `data/models/*.rten` passes pinned SHA-256 verification, lazy-loads once behind `TextRecognizer`, preprocesses game UI, and `QuestLogStitcher` + `data/dictionaries/bss_quests.toml` stitches & normalizes 8+ active quests (including `KnownV1`, `Other`, partial `49,999/50,000` vs complete, and `unrecognized` lines) via real `ocrs` | integration | `cargo test -p prism-vision --test quest_ocr_fixtures` | ❌ Wave 0 |
| VISN-03 | Hexagonal `QuestLogScanner` in `prism-core` drives scrolling through `SafeInputController` + `ScreenCapture` against a virtual-scroll 8+ quest fixture in `prism-sim-harness` with zero stuck keys on completion or mid-scroll Stop/Pause/FocusLost | integration | `cargo test -p prism-sim-harness --test quest_log_scan` | ❌ Wave 0 |
| FOUND-01 / D-08 | Layer 1 `safety_boundaries.rs` + Layer 2 `clippy` + Layer 3 `deny.toml` allowlist `ocrs`+`rten` strictly inside `prism-vision` while keeping `ort`/`opencv`/`candle-core`/`tch` banned | security / boundary | `cargo test -p prism-sim-harness --test safety_boundaries` | ✅ (extend for `ocrs`/`rten` wrappers) |

### Sampling Rate
- **Per task commit:** `cargo test -p prism-vision` (plus `-p prism-core` / `-p prism-sim-harness` when touching those crates)
- **Per wave merge:** `cargo test --workspace` + `cargo clippy --workspace --all-targets -- -D warnings` + `cargo fmt --all -- --check`
- **Phase gate:** Full suite green (all multi-DPI fixtures, perturbation suite, real `ocrs` 8+ quest log stitcher, virtual-scroll scanner, `safety_boundaries`, and `src-tauri` resource compilation) before `/gsd-verify-work`

### Wave 0 Gaps
- [ ] `data/models/text-detection.rten` & `data/models/text-recognition.rten` — verified official weights committed with pinned SHA-256s
- [ ] `data/vision/default_profile.toml` & `data/dictionaries/bss_quests.toml` — declarative schemas & canonical BSS vocabulary
- [ ] `tests/fixtures/hud/manifest.toml` + baseline multi-DPI/day-night/modal PNG fixtures
- [ ] `tests/fixtures/quest_logs/manifest.toml` + multi-frame 8+ quest virtual-scroll PNG fixtures
- [ ] `crates/prism-vision/tests/hud_fixtures.rs` — covers `FOUND-03`, `VISN-02`
- [ ] `crates/prism-vision/tests/perturbations.rs` — covers `FOUND-03`, `VISN-02`
- [ ] `crates/prism-vision/tests/quest_ocr_fixtures.rs` — covers `FOUND-03`, `VISN-03`
- [ ] `crates/prism-sim-harness/tests/quest_log_scan.rs` — covers `VISN-03` (hexagonal scroll coordinator + zero-stuck-key interruption)

## Security Domain

> Security enforcement is enabled (`ASVS Level 2`, `block_on: medium`). Phase 2 processes untrusted/external files (`.rten` model weights, runtime TOML profile/dictionary overrides, contributor PNG screenshots) and enforces supply-chain/external-safety boundaries.

### Applicable ASVS Categories

| ASVS Category | Applies | Standard Control |
|---------------|---------|-----------------|
| V2 Authentication | no | Offline local desktop vision/OCR crate; no auth surface. |
| V3 Session Management | no | No network sessions or cookies. |
| V4 Access Control | yes (filesystem boundary) | Reject path traversal (`..` / symlink escapes) when resolving runtime profile overrides, model paths, or PII scrubber CLI inputs; confine `ocrs`/`rten` to `prism-vision` via `deny.toml` wrappers. |
| V5 Input Validation | **yes** | Validate `FrameBuffer` dimensions (`checked_mul` overflow guard + exact `4*W*H` byte length), reject malformed/oversized TOML profiles/dictionaries (e.g., `<= 256 KiB` cap) and oversized model files (`<= 32 MiB` cap), bound scroll iterations (`max_scroll_steps`) and stitched strip height (`max_stitched_height_px`) to prevent OOM DoS, and sanitize OCR strings / numeric parsing without catastrophic regex backtracking. |
| V6 Cryptography | **yes** | Verify `text-detection.rten` and `text-recognition.rten` with `sha2::Sha256` against pinned compile-time hex digests *on the exact `Vec<u8>` buffer passed to `rten::Model::load`* (zero TOCTOU, never hand-rolled hash). |

### Known Threat Patterns for Rust Vision / Offline ML / Fixture Corpus

| Pattern | STRIDE | Standard Mitigation |
|---------|--------|---------------------|
| Tampered or corrupted `.rten` model file loaded from disk / `$RESOURCE` | Tampering | Read file once into memory (`<= 32 MiB`), verify pinned `sha2::Sha256` before `rten::Model::load(bytes)`; return sanitized `VisionError::ModelIntegrityMismatch` without leaking host paths. |
| Malformed/oversized PNG fixture, huge `FrameBuffer`, or infinite scroll-stitch OOM | Denial of Service | Enforce strict dimension/pixel-length `checked_mul`, `MAX_MODEL_FILE_BYTES`, `MAX_VISION_TOML_BYTES`, `MAX_SCROLL_STEPS`, and `MAX_STITCHED_STRIP_HEIGHT` before allocation. |
| Unsanitized filesystem paths leaked in `VisionError` → `IpcError` | Information Disclosure | Keep `VisionError` variants free of raw `PathBuf`/`io::Error` path strings when mapped in `prism-core/src/engine.rs::vision_error_detail()`. |
| Accidental PII (Roblox usernames in chat / leaderboard) committed in real contributor fixtures | Information Disclosure (Privacy) | Ship a deterministic PII-scrubbing CLI/helper (`prism-vision` / `prism-sim` subcommand) that opaque-masks chat and leaderboard regions and records `pii_scrubbed = true` in fixture manifests (D-03). |
| Supply-chain drift / banned ML or Win32 crates leaking into `prism-vision` | Tampering / Elevation | Enforce `deny.toml` (`wrappers = ["prism-vision"]` on `ocrs`, `["prism-vision", "ocrs"]` on `rten`; keep `ort`, `opencv`, `candle-core`, `tch`, `rdev`, `enigo`, `windows` banned) + Layer 1 `safety_boundaries.rs` tests. |

## Sources

### Primary (HIGH confidence)
- `cargo search` & `cargo info` (crates.io live index, 2026-12-31) — Verified exact versions, features, licenses, and MSRV for `image 0.25.10`, `imageproc 0.27.0`, `ocrs 0.14.0`, `rten 0.28.0`, `strsim 0.11.1`, `ab_glyph 0.2.33`, `png 0.18.1`, `flatbuffers 26.12.11`, `rten-model-file 0.28.0`, `rten-imageproc 0.28.0`, `rten-tensor 0.28.0`, `owned_ttf_parser 0.25.3`, `rayon 1.12.0`.
- `gsd-tools.cjs query package-legitimacy check --ecosystem crates` (2026-12-31) — Confirmed `OK` verdicts, ages, weekly downloads, and source repos for all 6 new crates.
- `https://github.com/robertknight/ocrs` (`ocrs/Cargo.toml`, `ocrs/src/lib.rs`, `ocrs/src/text_items.rs`, `ocrs/examples/hello_ocr.rs`, `ocrs/examples/download-models.sh`, `CHANGELOG.md`) — Verified `default = ["export-wasm", "onnx"]`, `rten = ["rten/rten_format"]`, `#[non_exhaustive] OcrEngineParams` builder methods (`with_assume_single_column`), `TextLine`/`TextItem::bounding_rect`, and `OcrError`.
- `https://github.com/robertknight/rten` (`crates/rten/Cargo.toml`, `crates/rten/src/model.rs`) — Verified `Model::load(Vec<u8>)`, `rten_format = ["dep:flatbuffers", "dep:rten-model-file"]`, and MSRV bump.
- `https://huggingface.co/api/models/robertknight/ocrs/tree/main` — Verified exact official `.rten` filenames, byte sizes (`2,523,564` and `9,716,444`), and SHA-256 checksums (`614aafabf27c94d386f7aa036c967c2e47e4b9938fa11531ca8f5698c1ca4c36`, `606d9a0414c6b73c99df75b707c11c70d1c8b12e1d4f900922e185fc37bfca65`).
- `https://github.com/image-rs/imageproc` (`src/template_matching.rs`) — Verified `MatchTemplateMethod::{SumOfSquaredErrors, SumOfSquaredErrorsNormalized, CrossCorrelation, CrossCorrelationNormalized}` and `match_template` / `find_extremes`.
- In-repo files read verbatim: `Cargo.toml`, `deny.toml`, `clippy.toml`, `.cargo/config.toml`, `.github/workflows/ci.yml`, `src-tauri/tauri.conf.json`, `src-tauri/src/lib.rs`, `src-tauri/src/supervisor.rs`, `crates/prism-vision/src/lib.rs`, `crates/prism-ports/src/lib.rs`, `crates/prism-core/src/input.rs`, `crates/prism-core/src/engine.rs`, `crates/prism-plugins-api/src/lib.rs`, `crates/prism-protocol/src/lib.rs`, `crates/prism-sim-harness/src/lib.rs`, `crates/prism-sim-harness/tests/safety_boundaries.rs`.

### Secondary (MEDIUM confidence)
- `https://v2.tauri.app/develop/resources/` (via WebSearch) — Verified Tauri v2 `bundle.resources` object-map syntax and `BaseDirectory::Resource` resolution via `app.path().resolve(...)`.

### Tertiary (LOW confidence)
- None (all critical claims verified directly against crate source, Hugging Face API, crates.io registry, and in-repo files).

## Metadata

**Confidence breakdown:**
- Standard stack: HIGH — All 6 crate versions, feature flags, licenses, MSRV, and legitimacy verdicts verified directly from crates.io and upstream source.
- Architecture: HIGH — Clean hexagonal alignment with existing `prism-ports`, `prism-vision`, `prism-core`, `prism-sim-harness`, and `src-tauri` contracts verified verbatim from in-repo files.
- Pitfalls: HIGH — Caught three non-obvious real-world blockers (`ocrs 0.14.0` default feature drops `.rten`, `OcrEngineParams` is `#[non_exhaustive]`, `rten 0.28.0` bumps MSRV to `1.94.0`).

**Research date:** 2026-12-31
**Valid until:** 2027-01-30 (30 days; crates and model files pinned)
