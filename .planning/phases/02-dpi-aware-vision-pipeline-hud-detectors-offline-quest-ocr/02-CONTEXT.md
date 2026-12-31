# Phase 2: DPI-Aware Vision Pipeline, HUD Detectors & Offline Quest OCR - Context

**Gathered:** 2026-12-31
**Status:** Ready for planning

<domain>
## Phase Boundary

Extract reliable structured gameplay state (`GameFacts`) and complete 8+ active-quest logs (`ParsedQuestLog`) from *Bee Swarm Simulator* `FrameBuffer` inputs across resolutions, Windows DPI scales, and day/night lighting using pure-Rust vision (`prism-vision`), a thin scroll coordinator in `prism-core`, declarative data profiles/dictionaries in `data/`, bundled offline `ocrs` neural models, and a versioned multi-DPI/day-night screenshot fixture suite in `tests/fixtures/` (`FOUND-03`, `VISN-02`, `VISN-03`).

Out of scope for Phase 2 (owned by later phases): live Win32 DXGI/WGC/`BitBlt` screen capture (`VISN-01`, Phase 5), hive claiming/17-field navigation/movespeed execution (`CORE-01..03`, Phase 3), gathering patterns and hive conversion loops (`CORE-04..06`, Phase 4), 8-bear quest execution/synergy planning/NPC dialogs (`QUST-01..05`, Phase 6), Calibration UI and Diagnostics export (`UIUX-01..04`, Phase 7), and NSIS installer/updater bundling (`DIST-01..02`, Phase 8).

</domain>

<decisions>
## Implementation Decisions

### Screenshot Fixture Corpus & Sourcing (`FOUND-03`)
- **D-01:** Seed Phase 2 with deterministic, BSS-accurate synthetic PNG fixtures covering all required resolutions, DPI scales, lighting modes, modals, and 8+ quest scrolled logs so offline CI runs green immediately, paired with a uniform drop-in manifest harness so real Roblox screenshots slot directly into the same verification suite later (or at Milestone Checkpoint 1) without rewriting tests.
- **D-02:** Store the versioned screenshot fixture corpus directly in Git under `tests/fixtures/` as compact PNGs alongside typed ground-truth manifests (no Git LFS), tagging each fixture's `source` (`synthetic` vs `real`), resolution, `dpi_scale`, lighting condition, and expected `GameFacts` / parsed quests. — **Reversibility:** costly — Changing the fixture manifest schema or moving fixtures to Git LFS later requires migrating existing fixtures, CI checkout config, and vision integration tests.
- **D-03:** Run an automated deterministic perturbation suite inside `cargo test` against every vision fixture — exercising seeded brightness/contrast/night-tint shifts, 2–4 px positional jitter, and HUD occlusions (chat/leaderboard/banners) — and include a small CLI/helper that scrubs/masks Roblox username zones (chat and leaderboard) so future real contributor captures stay PII-free in a public repo.
- **D-04:** Lock the Phase 2 baseline fixture matrix to cover `1080p@100%`, `1080p@125%`, `1440p@125%`, `1440p@150%`, `4K@150%`, and non-16:9 windowed layouts (e.g., `1280x720` / `1366x768`), exercising day lighting, night lighting, hive balloons, open chat/leaderboard overlays, character death, Roblox disconnect modals (`Error 267`, `Error 277`, `Error 279`, idle kick), and a multi-frame scrolled 8+ active-quest Quest Log.

### OCR Model Packaging & Text Recognition Strategy (`VISN-03`)
- **D-05:** Commit the bundled `ocrs` neural model weights (`text-detection.rten` and `text-recognition.rten`, ~12.2 MB total) under `data/models/` with pinned SHA-256 verification and wire them as external Tauri bundle resources (`bundle.resources`) rather than `include_bytes!`, ensuring 100% offline execution across dev, dual-OS CI, and Phase 8 NSIS installs while keeping compiled Rust binaries lean. — **Reversibility:** costly — Switching between committed repo assets, on-demand downloads, or embedded binaries affects `src-tauri/tauri.conf.json`, CI caching, and runtime resource resolution across Phases 2–8.
- **D-06:** Lazy-load the `ocrs` / `rten` models once on the first OCR invocation behind an internal `TextRecognizer` trait in `prism-vision`, so hot-path farming ticks incur zero OCR startup time or memory overhead until a Quest Log scan or Disconnect modal check runs, while fast unit tests can substitute stub recognizers alongside real `ocrs` fixture tests.
- **D-07:** Keep per-tick HUD detection (`bag_fill_pct`, hive claim/conversion prompts, hive balloons, Haste stacks, character death, HUD anchors, overlay hygiene flags) strictly on sub-5 ms non-OCR pixel/HSV/template/scanline detectors; reserve `ocrs` strictly for on-demand Quest Log scans and Disconnect modal error-code confirmation so overnight CPU stays low on modest laptops.
- **D-08:** Apply a dedicated game-UI preprocessing stage (2×–3× integer/Lanczos upscaling, contrast stretching, and light/dark polarity normalization) plus domain-aware post-processing (canonical BSS dictionary fuzzy matching and numeric sanitization for `0`/`O`, `1`/`I`/`l`, and comma-grouped counts like `50,000`), and explicitly allowlist pure-Rust `ocrs` + `rten` in `safety_boundaries.rs` and `deny.toml` while preserving the strict v1 ban on `ort`, `opencv`, `candle-core`, and `tch`.

### HUD Detection Contract, Anchors & Noise Resilience (`VISN-02`)
- **D-09:** Define Roblox topbar / BSS HUD anchor geometry, normalized client-relative ROIs, HSV/luminance thresholds, and template metadata in versioned declarative TOML profiles under `data/vision/` (with embedded defaults compiled in and optional runtime override), so Roblox UI updates require a clean data patch and Phase 7's Calibration UI can inspect and override them. — **Reversibility:** costly — Changing the vision profile TOML schema later requires migrating `data/vision/` assets and Phase 7 calibration bindings.
- **D-10:** Expand `prism-vision::GameFacts` (preserving all Phase 1 fields for backwards compatibility with `prism-core::engine::select_gameplay_phase`) to expose per-signal confidence scores (`0.0..=1.0`), typed `DisconnectReason` (`Error267`, `Error277`, `Error279`, `IdleKick`, `Unknown`), typed `HivePromptKind` (`ClaimHive`, `MakeHoney`, `None`), `hive_balloon_present`, detected `HudAnchors` bounding boxes (topbar, pollen bar, quest panel), and HUD hygiene flags (`chat_open`, `leaderboard_open`). — **Reversibility:** costly — `GameFacts` is the shared perception contract consumed by `prism-core` across Phases 3–6 and `prism-plugins-api`.
- **D-11:** Keep the core `VisionPipeline` implementation stateless per-frame so single-frame fixture tests remain pure and deterministic, and provide a composable `DebouncedVisionPipeline` decorator that applies configurable consecutive-frame stabilization (e.g., 2–3 frames for bag-full, death, and disconnect) with explicit `reset()` support on pause, resume, or focus loss.
- **D-12:** Handle missing or occluded primary HUD anchors gracefully — never fail valid frames with `VisionError`; instead fall back to DPI-scaled proportional ROIs from the active profile, lower affected signal confidences, and emit `hud_anchors_detected = false` plus `chat_open` / `leaderboard_open` flags so Phase 3 HUD hygiene and Phase 5 reconnect loading-screen detection can react cleanly.

### Quest Log Scroll-Stitching & Normalization (`VISN-03`)
- **D-13:** Partition Quest Log scanning across the Hexagonal boundary: keep `QuestLogStitcher` in `prism-vision` 100% pure and input-free (stitching overlapping Quest Panel frames, detecting scroll-bottom frame-diff plateaus, invoking `TextRecognizer`, and normalizing results), and build a thin `QuestLogScanner` coordinator in `prism-core` that drives scrolling through `SafeInputController` + `ScreenCapture` and is verified end-to-end against a scrollable 8+ quest virtual-scroll fixture in `prism-sim-harness`. — **Reversibility:** costly — Preserves Phase 1's single-writer `SafeInputController` invariant and pure-crate boundary enforced by `safety_boundaries.rs`.
- **D-14:** Implement hybrid vertical stitching in `QuestLogStitcher`: align consecutive overlapping scroll frames via 1D vertical Normalized Cross-Correlation (NCC) to build a seam-aligned continuous panel strip *before* running `ocrs` (preventing clipped mid-line text at scroll edges), backed by a text-level fuzzy bear/objective deduplication safety net when scroll jitter prevents an exact pixel seam.
- **D-15:** Preserve the full Quest Log losslessly in `ParsedQuestLog`: classify bear headers as `QuestBearId::KnownV1(V1Bear)` (the 8 v1 bears) vs `QuestBearId::Other(String)` (Spirit Bear, Onett, Dapper Bear, event NPCs), and record every objective with normalized description, parsed `current`/`target` progress counts, raw OCR text, confidence score, and an explicit `unrecognized` flag — never silently dropping unknown lines so Phase 6's 3-tier safety quarantine (`QUST-05`) never false-completes a quest on new BSS update tasks. — **Reversibility:** costly — `ParsedQuestLog` is the direct input contract to Phase 6's 8-bear quest engine and Phase 7's quest progress cards.
- **D-16:** Store canonical BSS quest vocabulary (all 8 v1 bear aliases, 17 field names, mob names, token families, pollen colors, and treat/goo keywords) in a declarative TOML dictionary at `data/dictionaries/bss_quests.toml` shared between Phase 2 normalization and Phase 6 quest planning, and capture both OCR `current`/`target` progress and visual completion cues (green progress bar fill / `Complete!` marker) on every parsed objective so partial counts like `49,999 / 50,000` are never misclassified as ready for turn-in.

### the agent's Discretion
- Exact `image`, `imageproc`, `ocrs`, `rten`, and fuzzy-matching crate dependency versions (aligned with `.planning/research/STACK.md` and `deny.toml` license allowlist), `[profile.dev.package.*]` `opt-level = 2` tuning for `rten`/`ocrs` so debug tests stay fast, internal module layout inside `crates/prism-vision/src/`, exact synthetic PNG renderer implementation details, and specific HSV/NCC numerical thresholds calibrated against the fixture corpus.

</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### Project & Phase Scope
- `.planning/PROJECT.md` — Prism Macro identity, 100% external safety constraint, lightweight v1 mode requirement, and offline-first verification strategy
- `.planning/REQUIREMENTS.md` — Formal v1 requirements (`FOUND-03`, `VISN-02`, `VISN-03` owned by Phase 2; `VISN-01` deferred to Phase 5; `QUST-05` downstream quarantine contract)
- `.planning/ROADMAP.md` — Phase 2 goal, success criteria, and downstream milestone checkpoint strategy
- `.planning/phases/01-workspace-foundation-external-safety-boundary-offline-test-h/01-CONTEXT.md` — Locked Phase 1 decisions (`prism-*` crate naming, 3-layer safety guardrails, `data/` and `tests/fixtures/` layout, dual-OS CI)

### Architecture, Stack & Domain Pitfalls
- `.planning/research/STACK.md` — Verified `image` (`0.25.10`), `imageproc` (`0.27.0`), `ocrs` (`0.14.0`), `rten` (`0.28`), and `opt-level = 2` debug-profile guidance for OCR tests
- `.planning/research/ARCHITECTURE.md` — Hexagonal `ScreenCapture` / `FrameBuffer` contract, DPI-normalized `ViewportMapper`, and Tier 2 BSS screenshot fixture testing pyramid
- `.planning/research/PITFALLS.md` — Pitfalls #3, #5, #7, and #10 (multi-DPI client anchoring, night/balloon/HUD occlusions, scrolled multi-quest clipping & completion verification, synthetic perturbation testing)

### Existing Workspace Contracts
- `crates/prism-vision/src/lib.rs` — Existing `GameFacts`, `VisionError`, `VisionPipeline`, and `StubVisionPipeline` baseline
- `crates/prism-ports/src/lib.rs` — `FrameBuffer` (`width`, `height`, `dpi_scale`, `captured_at_ms`, `bgra_pixels`) and `ScreenCapture` / `InputDriver` port traits
- `crates/prism-core/src/engine.rs` — Current consumer of `GameFacts` and `VisionPipeline` (`select_gameplay_phase` and `EngineRunner::tick`)
- `crates/prism-sim-harness/tests/safety_boundaries.rs` — Layer 1 workspace dependency/token boundary checks (pure-crate isolation and v1 banned ML/CV crates)
- `deny.toml` — Layer 3 `cargo-deny` crate bans and SPDX license allowlist

</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets
- `crates/prism-vision/src/lib.rs` — Defines `GameFacts`, `VisionError`, `VisionPipeline` trait, and BGRA buffer validation (`StubVisionPipeline`) ready to be extended with real `ViewportMapper`, HUD detectors, `DebouncedVisionPipeline`, and `QuestLogStitcher`.
- `crates/prism-ports/src/lib.rs` — Provides `FrameBuffer` with `dpi_scale` and `captured_at_ms`, plus `InputDriver::mouse_scroll` for `QuestLogScanner`.
- `crates/prism-core/src/input.rs` & `crates/prism-core/src/engine.rs` — Existing `SafeInputController` (LIFO held-key ledger) and `EngineRunner` wiring that `QuestLogScanner` and enriched `GameFacts` integrate into cleanly.
- `crates/prism-sim-harness/src/lib.rs` — Virtual clock, recording input driver, and headless test harness ready to host virtual-scroll 8+ quest scanner integration tests.
- `data/.gitkeep` & `tests/fixtures/.gitkeep` — Pre-created repository roots reserved in Phase 1 (D-02) for `data/vision/`, `data/dictionaries/`, `data/models/`, and `tests/fixtures/`.

### Established Patterns
- Strict compile-time OS isolation: `prism-vision` and `prism-core` are in `PURE_CRATES` (`safety_boundaries.rs`) and run on `ubuntu-latest` CI with zero Win32 or Tauri dependencies.
- Workspace Clippy lints enforce `unwrap_used = "deny"` and disallow `std::thread::sleep` across all production code (`Cargo.toml`, `clippy.toml`).
- Structured `thiserror` domain errors (`VisionError`) mapped to sanitized `IpcError` envelopes in `prism-core/src/engine.rs`.
- `cargo-deny` (`deny.toml`) enforces strict SPDX license allowlists and bans `ort`, `opencv`, `candle-core`, and `tch` in v1 default builds.

### Integration Points
- `crates/prism-vision` exposes `ViewportMapper`, HUD detectors, `DebouncedVisionPipeline`, `TextRecognizer` / `OcrsRecognizer`, and `QuestLogStitcher` + `ParsedQuestLog`.
- `crates/prism-core` consumes enriched `GameFacts` in `EngineRunner` and adds the thin `QuestLogScanner` driving `SafeInputController` + `ScreenCapture` into `QuestLogStitcher`.
- `src-tauri/tauri.conf.json` bundles `data/models/*.rten` as Tauri resources (resolved cleanly at runtime without `include_bytes!`).
- `crates/prism-sim-harness/tests/safety_boundaries.rs` and `deny.toml` must continue passing cleanly on both `ubuntu-latest` and `windows-latest` CI after adding `image`, `imageproc`, `ocrs`, and `rten`.

</code_context>

<specifics>
## Specific Ideas

- Keep hot-path per-tick vision strictly under ~5 ms using fast HSV/luminance/template/scanline analysis; never run neural OCR on every gameplay tick.
- Preserve non-v1 bears (`OtherBear`) and unrecognized quest lines losslessly so Phase 6's 3-tier safety quarantine can surface `Needs Player Action` badges without ever silently dropping unknown BSS update text.
- Include a lightweight PII-scrub/masking helper for real contributor screenshots (covering Roblox chat and leaderboard username regions) so community bug-report screenshots can safely become permanent regression fixtures.

</specifics>

<deferred>
## Deferred Ideas

None — discussion stayed within Phase 2 scope.

</deferred>

---

*Phase: 02-dpi-aware-vision-pipeline-hud-detectors-offline-quest-ocr*
*Context gathered: 2026-12-31*
