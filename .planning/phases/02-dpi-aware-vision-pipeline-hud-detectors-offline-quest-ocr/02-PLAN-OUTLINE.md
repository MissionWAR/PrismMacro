# Phase 02 Plan Outline: DPI-Aware Vision Pipeline, HUD Detectors & Offline Quest OCR

**Phase:** `02-dpi-aware-vision-pipeline-hud-detectors-offline-quest-ocr`
**Goal:** Extract reliable structured gameplay state (`GameFacts`) and complete 8+ active-quest logs (`ParsedQuestLog`) from BSS frames across resolutions, Windows DPI scales, and day/night lighting using pure-Rust vision (`prism-vision`), a thin scroll coordinator (`prism-core`), bundled offline `ocrs` models, and versioned multi-DPI/day-night screenshot fixtures (`FOUND-03`, `VISN-02`, `VISN-03`).
**Mode:** `mvp` (Tracer-First vertical slices, `granularity: fine`, `tdd_mode: true`, `security_asvs_level: 2`, `block_on: medium`)
**Plans:** 11 plans across 7 waves (2–3 tasks per plan, strictly disjoint `files_modified` within every wave)

## Plan Matrix

| Plan ID | Objective | Wave | Depends On | Requirements |
|---------|-----------|------|-----------|-------------|
| 02-01 | Tracer slice: wire workspace vision/OCR crates, MSRV `1.94`, `opt-level = 2`, expanded `GameFacts`/`VisionError`, `VisionProfile`/`ViewportMapper`/`color` spine, `engine.rs` error sanitization & Layer 1/3 `ocrs`/`rten` safety guardrails | 1 | none | VISN-02 |
| 02-02 | Commit verified `.rten` neural OCR models (pinned SHA-256), declarative canonical BSS quest dictionary (`bss_quests.toml`), and cross-OS Apache-2.0 fixture font & corpus README | 1 | none | FOUND-03, VISN-03 |
| 02-03 | Implement lazy `OcrsRecognizer` (`TextRecognizer` trait), zero-TOCTOU SHA-256 model loader, game-UI preprocessing & `QuestDictionary` fuzzy/numeric normalizer | 2 | 02-01, 02-02 | VISN-03 |
| 02-04 | Wire Tauri v2 external `bundle.resources` + runtime asset resolver (`src-tauri`) and extend `SafeInputController` with signal-checked mouse move & scroll (`prism-core`) | 2 | 02-01, 02-02 | VISN-03 |
| 02-05 | Implement sub-5 ms HUD anchor & hygiene detectors (`chat_open`/`leaderboard_open`), day/night pollen fill scanline, hive prompt/balloon detectors & core `DefaultVisionPipeline` | 3 | 02-03 | VISN-02 |
| 02-06 | Implement Haste buff stack detector, character death detector, disconnect modal geometry gate + on-demand OCR classifier & composable `DebouncedVisionPipeline` with `reset()` | 4 | 02-05 | VISN-02 |
| 02-07 | Implement pure hybrid 1D vertical NCC `QuestLogStitcher`, bottom-plateau detector, visual green-bar/completion cue pairing & lossless `ParsedQuestLog` | 5 | 02-03, 02-06 | VISN-03 |
| 02-08 | Implement hexagonal `QuestLogScanner` (`prism-core`) and virtual-scroll 8+ quest simulator + mid-scroll interruption zero-stuck-key integration tests (`prism-sim-harness`) | 6 | 02-04, 02-07 | VISN-03 |
| 02-09 | Implement deterministic `ChaCha8Rng` perturbation transforms (`perturb.rs`) and atomic, traversal-safe PII username-zone scrubber (`scrub.rs`) | 6 | 02-06, 02-07 | FOUND-03, VISN-02 |
| 02-10 | Commit versioned multi-DPI/day-night HUD fixture corpus (`tests/fixtures/hud/`), run HUD + perturbation regression suites (`hud_fixtures.rs`, `perturbations.rs`) & wire `prism-sim scrub-fixture` CLI | 7 | 02-08, 02-09 | FOUND-03, VISN-02 |
| 02-11 | Commit versioned scrolled 8+ quest fixture corpus (`tests/fixtures/quest_logs/`) and verify end-to-end real-`ocrs` Quest OCR regression suite (`quest_ocr_fixtures.rs`) + full workspace gate | 7 | 02-08, 02-09 | FOUND-03, VISN-03 |

---

## Per-Plan Allocation

### Plan `02-01` (Wave 1) — Vision Spine Tracer, Workspace Wiring & Safety Guardrails
- **Type & Tracer:** `type: execute` — **Leading `tracer` slice** (Task 1 is `type="tracer"` wiring `FrameBuffer -> GameFacts -> prism-core::engine::select_gameplay_phase` end-to-end; Tasks 2–3 use `tdd="true"`).
- **Tasks:** 3 (Task 1: workspace `Cargo.toml`/`Cargo.lock`/MSRV `1.94`/`opt-level = 2` + `prism-vision/Cargo.toml` + backwards-compatible `GameFacts`/`VisionError` + `prism-core/src/engine.rs::vision_error_detail`; Task 2: `data/vision/default_profile.toml` + `profile.rs` + `viewport.rs` + `color.rs`; Task 3: `deny.toml` + `safety_boundaries.rs` `ocrs`/`rten` isolation & negative tests).
- **`files_modified`:**
  - `Cargo.toml`
  - `Cargo.lock`
  - `deny.toml`
  - `crates/prism-vision/Cargo.toml`
  - `data/vision/default_profile.toml`
  - `crates/prism-vision/src/lib.rs`
  - `crates/prism-vision/src/profile.rs`
  - `crates/prism-vision/src/viewport.rs`
  - `crates/prism-vision/src/color.rs`
  - `crates/prism-core/src/engine.rs`
  - `crates/prism-sim-harness/tests/safety_boundaries.rs`
- **Locked Decisions:** `D-07`, `D-08`, `D-09` *(reversibility: costly, human-settled)*, `D-10` *(reversibility: costly, human-settled)*, `D-12`.
- **Threat IDs:** `T-02-01` (BGRA overflow/DoS), `T-02-02` (oversized/symlinked TOML profile override `<= 256 KiB`), `T-02-03` (`VisionError -> IpcError` path-leak prevention), `T-02-04` (Layer 1/3 `ocrs`/`rten` wrapper isolation & v1 ML/Win32 crate bans), `T-02-SC`.
- **Edge-Probe & Prohibition Ownership:**
  - Edge `FOUND-03` (`unclassified`): non-finite/non-positive `dpi_scale` handling and checked frame validation.
  - Edge `VISN-02` (`empty`): `0x0` / empty BGRA rejection (`VisionError`) and tiny 1×1 frame ROI clamping without panics.
  - Edge `VISN-02` (`encoding`): UTF-8 TOML profile parsing and exact `4 * W * H` BGRA byte-length equality.
  - Prohibition `PROHIB-04`: `prism-vision` stays strictly pure/input-free in `safety_boundaries.rs` + `deny.toml`.
- **Key Verification Commands:**
  - `cargo test -p prism-vision -p prism-core`
  - `cargo test -p prism-sim-harness --test safety_boundaries`
  - `cargo clippy -p prism-vision -p prism-core -p prism-sim-harness --all-targets -- -D warnings`

### Plan `02-02` (Wave 1) — Bundled `.rten` Models, Canonical BSS Dictionary & Fixture Font Assets
- **Type & Tracer:** `type: execute` (data/asset provisioning & cryptographic provenance verification; zero overlap with `02-01`).
- **Tasks:** 3 (Task 1: fetch & verify `data/models/text-detection.rten` + `text-recognition.rten` against pinned Hugging Face SHA-256 digests + write `data/models/README.md`; Task 2: author `data/dictionaries/bss_quests.toml` covering all 8 v1 bears + aliases, all 17 fields, mobs, token families, pollen colors, treat/goo keywords; Task 3: commit Apache-2.0 `tests/fixtures/fonts/Roboto-Bold.ttf` + `LICENSE.txt` and `tests/fixtures/README.md` drop-in guide).
- **`files_modified`:**
  - `data/models/text-detection.rten`
  - `data/models/text-recognition.rten`
  - `data/models/README.md`
  - `data/dictionaries/bss_quests.toml`
  - `tests/fixtures/fonts/Roboto-Bold.ttf`
  - `tests/fixtures/fonts/LICENSE.txt`
  - `tests/fixtures/README.md`
- **Locked Decisions:** `D-01`, `D-02` *(reversibility: costly, human-settled)*, `D-05` *(reversibility: costly, human-settled)*, `D-16`.
- **Threat IDs:** `T-02-05` (tampered/corrupted `.rten` model weights verified by pinned SHA-256), `T-02-06` (unlicensed font or malformed dictionary TOML), `T-02-SC`.
- **Edge-Probe & Prohibition Ownership:**
  - Closes Wave 0 asset prerequisites (`data/models/*.rten`, `data/dictionaries/bss_quests.toml`, cross-OS fixture font) before `src-tauri/tauri.conf.json` references them.
- **Key Verification Commands:**
  - SHA-256 digest & byte-length verification script on `data/models/text-detection.rten` (`2,523,564` bytes, `614aafab...`) and `data/models/text-recognition.rten` (`9,716,444` bytes, `606d9a04...`).
  - TOML parse & completeness check on `data/dictionaries/bss_quests.toml` (8 v1 bears, 17 fields).

### Plan `02-03` (Wave 2) — Lazy Offline `ocrs` Engine, SHA-256 Loader & BSS Quest Dictionary Normalizer
- **Type & Tracer:** `type: tdd` (RED → GREEN → REFACTOR for model integrity verification, OCR preprocessing/inference, and fuzzy/numeric dictionary normalization).
- **Tasks:** 3 (Task 1: `ocr/mod.rs` `TextRecognizer`/`StubTextRecognizer` + `ocr/model_loader.rs` symlink-safe `<= 32 MiB` zero-TOCTOU SHA-256 + `OnceLock` lazy loader; Task 2: `ocr/ocrs_recognizer.rs` wrapping `ocrs 0.14.0` `OcrEngineParams` builder + 2×–3× Lanczos/polarity/contrast preprocessing; Task 3: `ocr/dictionary.rs` `QuestDictionary` + `strsim` fuzzy bear/field/mob matching + `0`/`O`, `1`/`I`/`l`, comma numeric sanitization + `lib.rs` exports + `tests/ocr_engine.rs`).
- **`files_modified`:**
  - `crates/prism-vision/src/ocr/mod.rs`
  - `crates/prism-vision/src/ocr/model_loader.rs`
  - `crates/prism-vision/src/ocr/ocrs_recognizer.rs`
  - `crates/prism-vision/src/ocr/dictionary.rs`
  - `crates/prism-vision/src/lib.rs`
  - `crates/prism-vision/tests/ocr_engine.rs`
- **Locked Decisions:** `D-05`, `D-06`, `D-08`, `D-16`.
- **Threat IDs:** `T-02-07` (zero-TOCTOU SHA-256 & 32 MiB cap prior to `rten::Model::load`), `T-02-08` (symlink rejection on runtime model/dictionary paths), `T-02-09` (ReDoS/UTF-8 panic/integer overflow prevention in OCR numeric sanitization), `T-02-SC`.
- **Edge-Probe & Prohibition Ownership:**
  - Edge `VISN-03` (`empty`): empty/blank ROI returns empty `Vec<RecognizedLine>` cleanly; empty/missing numeric spans return `None`.
  - Edge `VISN-03` (`encoding`): UTF-8 scalar-safe normalization (trim, whitespace collapse, case-folding, multi-byte punctuation safety) for `strsim` matching and `0`/`O`/`1`/`I`/`l`/comma sanitization.
- **Key Verification Commands:**
  - `cargo test -p prism-vision --test ocr_engine`
  - `cargo clippy -p prism-vision --all-targets -- -D warnings`

### Plan `02-04` (Wave 2) — Tauri External Resource Bundling & `SafeInputController` Mouse/Scroll Extensions
- **Type & Tracer:** `type: execute` (config/host wiring + `tdd="true"` for `SafeInputController` input wrappers; strictly disjoint from `02-03`).
- **Tasks:** 2 (Task 1: wire Tauri v2 object-map `bundle.resources` in `src-tauri/tauri.conf.json` for `models/*.rten`, `vision/default_profile.toml`, `dictionaries/bss_quests.toml` + pure unit-testable `resolve_data_asset_dir` in `src-tauri/src/lib.rs`; Task 2 `tdd="true"`: add signal-checked `move_mouse_normalized` + `scroll_mouse` to `crates/prism-core/src/input.rs` + tests in `crates/prism-core/tests/safe_input.rs`).
- **`files_modified`:**
  - `src-tauri/tauri.conf.json`
  - `src-tauri/src/lib.rs`
  - `crates/prism-core/src/input.rs`
  - `crates/prism-core/tests/safe_input.rs`
- **Locked Decisions:** `D-05` *(reversibility: costly, human-settled)*, `D-13` *(reversibility: costly, human-settled)*.
- **Threat IDs:** `T-02-10` (safe Tauri `bundle.resources` object-map + validated resource directory resolution without `include_bytes!`), `T-02-11` (non-finite / out-of-range coordinate rejection & pre-action `RunSignal` interruption guard on mouse move/scroll), `T-02-SC`.
- **Edge-Probe & Prohibition Ownership:**
  - Prohibition `PROHIB-04`: guarantees single-writer `SafeInputController` handles all Quest Log cursor/scroll actions and halts cleanly on Stop/Pause/FocusLost.
- **Key Verification Commands:**
  - `cargo test -p prism-core --test safe_input`
  - `cargo test -p prism-app` *(verifies `tauri::generate_context!()` resolves all 4 bundled resources)*
  - `cargo clippy -p prism-core -p prism-app --all-targets -- -D warnings`

### Plan `02-05` (Wave 3) — Sub-5 ms HUD Anchor, Hygiene, Pollen Fill & Hive Prompt/Balloon Detectors
- **Type & Tracer:** `type: tdd` (RED → GREEN → REFACTOR for core non-OCR pixel/HSV/scanline/NCC detectors).
- **Tasks:** 3 (Task 1: `detectors/anchors.rs` topbar/pollen/quest panel bounds + `chat_open`/`leaderboard_open` hygiene flags + graceful anchor-loss fallback; Task 2: `detectors/pollen.rs` day/night HSV scanline `bag_fill_pct` with center-text gap bridging + `detectors/hive.rs` `HivePromptKind` keycap NCC/color + `hive_balloon_present` HSV cluster; Task 3: `detectors/mod.rs` stateless `DefaultVisionPipeline<R>` wiring + `lib.rs` exports + `tests/hud_core_detectors.rs`).
- **`files_modified`:**
  - `crates/prism-vision/src/detectors/mod.rs`
  - `crates/prism-vision/src/detectors/anchors.rs`
  - `crates/prism-vision/src/detectors/pollen.rs`
  - `crates/prism-vision/src/detectors/hive.rs`
  - `crates/prism-vision/src/lib.rs`
  - `crates/prism-vision/tests/hud_core_detectors.rs`
- **Locked Decisions:** `D-07`, `D-09`, `D-10`, `D-11`, `D-12`.
- **Threat IDs:** `T-02-12` (clamped ROI bounds preventing panics on tiny/extreme-DPI frames), `T-02-13` (graceful missing/occluded anchor fallback without `VisionError` crash or false hive prompts), `T-02-SC`.
- **Edge-Probe & Prohibition Ownership:**
  - Edge `VISN-02` (`empty`): blank/loading-screen frame with zero HUD elements returns `Ok(GameFacts)` with `hud_anchors_detected = false`, `bag_fill_pct = 0.0`, `hive_prompt = None`, and reduced confidences.
  - Prohibition `PROHIB-02`: proves zero OCR invocations on core HUD ticks and zero `VisionError` on valid occluded frames.
- **Key Verification Commands:**
  - `cargo test -p prism-vision --test hud_core_detectors`
  - `cargo clippy -p prism-vision --all-targets -- -D warnings`

### Plan `02-06` (Wave 4) — Haste Stacks, Death, Disconnect Modal (On-Demand OCR) & `DebouncedVisionPipeline`
- **Type & Tracer:** `type: tdd` (RED → GREEN → REFACTOR for remaining HUD state detectors, on-demand disconnect OCR gate, and composable N-frame debouncer).
- **Tasks:** 3 (Task 1: `detectors/haste.rs` buff-strip lightning icon + 1..=10 stack bitmap NCC with zero OCR + `detectors/death.rs` red vignette & empty health bar; Task 2: `detectors/disconnect.rs` sub-1 ms charcoal modal geometry gate + on-demand `TextRecognizer` `DisconnectReason` classifier for 267/277/279/IdleKick/Unknown; Task 3: complete `DefaultVisionPipeline<R>` wiring in `detectors/mod.rs` + `debounce.rs` `DebouncedVisionPipeline<P>` with N-frame hysteresis & `reset()` + `lib.rs` exports + `tests/hud_state_and_debounce.rs`).
- **`files_modified`:**
  - `crates/prism-vision/src/detectors/haste.rs`
  - `crates/prism-vision/src/detectors/death.rs`
  - `crates/prism-vision/src/detectors/disconnect.rs`
  - `crates/prism-vision/src/detectors/mod.rs`
  - `crates/prism-vision/src/debounce.rs`
  - `crates/prism-vision/src/lib.rs`
  - `crates/prism-vision/tests/hud_state_and_debounce.rs`
- **Locked Decisions:** `D-06`, `D-07`, `D-10`, `D-11`, `D-12`.
- **Threat IDs:** `T-02-14` (disconnect OCR strictly gated behind sub-1 ms modal detector to prevent hot-path CPU starvation), `T-02-15` (multi-frame debounce hysteresis + `reset()` on pause/resume/focus-loss), `T-02-SC`.
- **Edge-Probe & Prohibition Ownership:**
  - Edge `VISN-02` (`empty`): single-frame input into `DebouncedVisionPipeline` (`N > 1`) does not prematurely latch `is_dead`/`is_disconnected`/`bag_full`.
  - Edge `VISN-02` (`encoding`): case-insensitive, whitespace-normalized UTF-8 disconnect text classification (`267`, `277`, `279`, `278`/`idle`/`20 minutes`, fallback `Unknown`).
  - Prohibition `PROHIB-02`: asserts `StubTextRecognizer` call count is `0` on non-modal frames and `1` only when disconnect modal geometry fires.
- **Key Verification Commands:**
  - `cargo test -p prism-vision --test hud_state_and_debounce`
  - `cargo clippy -p prism-vision --all-targets -- -D warnings`

### Plan `02-07` (Wave 5) — Pure Hybrid 1D Vertical NCC `QuestLogStitcher` & Lossless `ParsedQuestLog`
- **Type & Tracer:** `type: tdd` (RED → GREEN → REFACTOR for 1D vertical NCC seam stitching, bottom plateau detection, visual completion cue pairing, and lossless quest parsing).
- **Tasks:** 2 (Task 1: scrollbar-excluded panel crop, frame-diff bottom plateau detector, 1D vertical NCC continuous strip stitching & `MAX_STITCHED_STRIP_HEIGHT` OOM guard in `quest_log.rs`; Task 2: `TextRecognizer` line parsing, Y-band visual green-bar / `Complete!` cue correlation, partial `49,999 / 50,000` guard, `QuestBearId::KnownV1(V1Bear)` vs `Other(String)`, `unrecognized` flag, fuzzy dedup fallback, `lib.rs` exports & `tests/quest_stitcher.rs`).
- **`files_modified`:**
  - `crates/prism-vision/src/quest_log.rs`
  - `crates/prism-vision/src/lib.rs`
  - `crates/prism-vision/tests/quest_stitcher.rs`
- **Locked Decisions:** `D-13`, `D-14`, `D-15` *(reversibility: costly, human-settled)*, `D-16`.
- **Threat IDs:** `T-02-16` (bounded frame count & `MAX_STITCHED_STRIP_HEIGHT` preventing OOM DoS), `T-02-17` (lossless unknown-line retention & partial `49,999 / 50,000` non-completion guard protecting Phase 6 quarantine), `T-02-SC`.
- **Edge-Probe & Prohibition Ownership:**
  - Edge `VISN-03` (`empty`): 0-frame, 1-frame, blank-panel, and missing-numeric-count inputs return well-formed lossless `ParsedQuestLog` without panicking.
  - Edge `VISN-03` (`encoding`): UTF-8-safe line parsing, fuzzy dedup, and lossless trimmed `QuestBearId::Other(String)` display preservation.
  - Prohibition `PROHIB-03`: proves non-v1 bears (`Other`), unrecognized update lines (`unrecognized = true`), and `49,999 / 50,000` objectives are never silently dropped or falsely marked complete.
  - Prohibition `PROHIB-04`: `QuestLogStitcher` remains 100% pure/input-free inside `prism-vision`.
- **Key Verification Commands:**
  - `cargo test -p prism-vision --test quest_stitcher`
  - `cargo clippy -p prism-vision --all-targets -- -D warnings`

### Plan `02-08` (Wave 6) — Hexagonal `QuestLogScanner` (`prism-core`) & Virtual-Scroll 8+ Quest Simulator
- **Type & Tracer:** `type: tdd` (RED → GREEN → REFACTOR for scroll coordination, plateau early exit, bounded iterations, and mid-scroll interruption safety; strictly disjoint from `02-09`).
- **Tasks:** 2 (Task 1: `crates/prism-core/src/quest_scanner.rs` + `crates/prism-core/src/lib.rs` implementing `QuestLogScanner`, `QuestScanConfig`, `QuestScanOutcome`, `QuestScanError` driving `SafeInputController` + `ScreenCapture` into `QuestLogStitcher`; Task 2: `VirtualScrollCapture` in `crates/prism-sim-harness/src/lib.rs` + `crates/prism-sim-harness/tests/quest_log_scan.rs` testing 8+ quest scroll-and-stitch, bottom plateau, `max_scroll_steps` cap, and mid-scroll Stop/Pause/FocusLost zero-stuck-key exit).
- **`files_modified`:**
  - `crates/prism-core/src/quest_scanner.rs`
  - `crates/prism-core/src/lib.rs`
  - `crates/prism-sim-harness/src/lib.rs`
  - `crates/prism-sim-harness/tests/quest_log_scan.rs`
- **Locked Decisions:** `D-13` *(reversibility: costly, human-settled)*.
- **Threat IDs:** `T-02-18` (strict `max_scroll_steps` ceiling preventing infinite scroll loops), `T-02-19` (zero stuck keys & zero stray scrolls on mid-scroll Stop/Pause/FocusLost), `T-02-SC`.
- **Edge-Probe & Prohibition Ownership:**
  - Edge `VISN-03` (`empty`): single-frame already-at-bottom Quest Panel exits cleanly on plateau without runaway scrolling.
  - Prohibition `PROHIB-04`: proves hexagonal scroll isolation and zero-held-input invariant across every interruption fault.
  - Closes Wave 0 gap: `crates/prism-sim-harness/tests/quest_log_scan.rs`.
- **Key Verification Commands:**
  - `cargo test -p prism-sim-harness --test quest_log_scan`
  - `cargo test -p prism-core -p prism-sim-harness`
  - `cargo clippy -p prism-core -p prism-sim-harness --all-targets -- -D warnings`

### Plan `02-09` (Wave 6) — Deterministic Perturbation Engine & PII Username-Zone Scrubber
- **Type & Tracer:** `type: tdd` (RED → GREEN → REFACTOR for seeded image perturbations and traversal-safe atomic PII redaction; strictly disjoint from `02-08`).
- **Tasks:** 2 (Task 1: `crates/prism-vision/src/perturb.rs` implementing `ChaCha8Rng`-seeded brightness/contrast/night-tint shifts, 2–4 px positional jitter, and chat/leaderboard/banner occlusions; Task 2: `crates/prism-vision/src/scrub.rs` implementing opaque chat & leaderboard PII username-zone redaction with `Component::ParentDir`/symlink validation and atomic `NamedTempFile` persistence + `lib.rs` exports + `tests/perturb_and_scrub_unit.rs`).
- **`files_modified`:**
  - `crates/prism-vision/src/perturb.rs`
  - `crates/prism-vision/src/scrub.rs`
  - `crates/prism-vision/src/lib.rs`
  - `crates/prism-vision/tests/perturb_and_scrub_unit.rs`
- **Locked Decisions:** `D-03`.
- **Threat IDs:** `T-02-20` (incomplete PII redaction leaking Roblox usernames in chat/leaderboard zones), `T-02-21` (path traversal `..`, symlink overwrite, or non-atomic PNG write in scrubber), `T-02-SC`.
- **Edge-Probe & Prohibition Ownership:**
  - Prohibition `PROHIB-01`: proves chat & leaderboard username zones are 100% opaque-masked across DPI scales and resolutions.
- **Key Verification Commands:**
  - `cargo test -p prism-vision --test perturb_and_scrub_unit`
  - `cargo clippy -p prism-vision --all-targets -- -D warnings`

### Plan `02-10` (Wave 7) — Versioned Multi-DPI/Day-Night HUD Fixture Corpus, Perturbation Suite & `prism-sim` Scrubber CLI
- **Type & Tracer:** `type: execute` (commits deterministic HUD PNG corpus + manifest, runs HUD/perturbation suites, wires `prism-sim scrub-fixture` CLI; strictly disjoint from `02-11`).
- **Tasks:** 3 (Task 1: generate & commit compact multi-DPI/day-night/balloon/overlay/death/disconnect PNG fixtures under `tests/fixtures/hud/` + typed `tests/fixtures/hud/manifest.toml` covering `1080p@100%`, `1080p@125%`, `1440p@125%`, `1440p@150%`, `4K@150%`, `1280x720`, `1366x768`, Error 267/277/279/idle kick, `source = "synthetic" | "real"`, `pii_scrubbed`; Task 2: implement `crates/prism-vision/tests/hud_fixtures.rs` verifying every fixture + sub-5 ms non-OCR timing budget + `crates/prism-vision/tests/perturbations.rs` verifying seeded perturbations & PII redaction across the entire HUD corpus; Task 3: add `scrub-fixture` CLI mode/subcommand in `crates/prism-sim-harness/src/bin/prism_sim.rs` with path/symlink guards and unit tests).
- **`files_modified`:**
  - `tests/fixtures/hud/manifest.toml`
  - `tests/fixtures/hud/*.png` *(exact committed fixture set specified in `02-10-PLAN.md`)*
  - `crates/prism-vision/tests/hud_fixtures.rs`
  - `crates/prism-vision/tests/perturbations.rs`
  - `crates/prism-sim-harness/src/bin/prism_sim.rs`
- **Locked Decisions:** `D-01`, `D-02`, `D-03`, `D-04`, `D-07`, `D-12`.
- **Threat IDs:** `T-02-22` (unsafe CLI `--input`/`--output` traversal or symlink overwrite in `prism-sim scrub-fixture`), `T-02-23` (manifest path escape or oversized PNG DoS in fixture loader), `T-02-SC`.
- **Edge-Probe & Prohibition Ownership:**
  - Edge `FOUND-03` (`unclassified`): validates manifest loader rejects empty/malformed manifests and accepts drop-in `source = "real"` entries with `pii_scrubbed = true`.
  - Prohibitions `PROHIB-01` & `PROHIB-02`: asserts `pii_scrubbed` policy on real fixtures and sub-5 ms zero-OCR hot-path on non-modal HUD fixtures.
  - Closes Wave 0 gaps: `tests/fixtures/hud/manifest.toml`, HUD PNG corpus, `hud_fixtures.rs`, `perturbations.rs`.
- **Key Verification Commands:**
  - `cargo test -p prism-vision --test hud_fixtures`
  - `cargo test -p prism-vision --test perturbations`
  - `cargo test -p prism-sim-harness --bin prism-sim`

### Plan `02-11` (Wave 7) — Versioned Scrolled 8+ Quest Fixture Corpus & End-to-End Offline `ocrs` Regression Suite
- **Type & Tracer:** `type: execute` (commits deterministic multi-frame scrolled 8+ quest PNG corpus + manifest, runs real bundled `.rten` `ocrs` integration tests + full Phase 2 workspace verification gate; strictly disjoint from `02-10`).
- **Tasks:** 2 (Task 1: generate & commit compact multi-frame overlapping scrolled 8+ quest PNGs under `tests/fixtures/quest_logs/scroll_8plus_quests/` + `tests/fixtures/quest_logs/manifest.toml` covering all 8 v1 bears + `Other` bears [Spirit Bear, Onett], partial `49,999 / 50,000`, `Complete!` + green progress bar, and an unrecognized future update line; Task 2: implement `crates/prism-vision/tests/quest_ocr_fixtures.rs` verifying real SHA-256-checked `data/models/*.rten` + `OcrsRecognizer` + `QuestLogStitcher` + `QuestDictionary` end-to-end across the corpus, plus run full workspace offline verification gate).
- **`files_modified`:**
  - `tests/fixtures/quest_logs/manifest.toml`
  - `tests/fixtures/quest_logs/scroll_8plus_quests/*.png` *(exact committed frame set specified in `02-11-PLAN.md`)*
  - `crates/prism-vision/tests/quest_ocr_fixtures.rs`
- **Locked Decisions:** `D-01`, `D-02`, `D-04`, `D-05`, `D-06`, `D-08`, `D-14`, `D-15`, `D-16`.
- **Threat IDs:** `T-02-24` (manifest path escape or corrupted quest PNG crashing offline OCR regression suite), `T-02-25` (ensuring real SHA-256-verified `.rten` models are exercised end-to-end rather than silently stubbed), `T-02-SC`.
- **Edge-Probe & Prohibition Ownership:**
  - Edge `FOUND-03` (`unclassified`): validates quest log manifest rejects empty/invalid entries and supports uniform drop-in real captures.
  - Prohibition `PROHIB-03`: verifies real `ocrs` output retains `Other` bears, preserves unrecognized update objectives with `unrecognized = true`, and never marks `49,999 / 50,000` complete.
  - Closes Wave 0 gaps: `tests/fixtures/quest_logs/manifest.toml`, quest log PNG corpus, `quest_ocr_fixtures.rs`.
- **Key Verification Commands:**
  - `cargo test -p prism-vision --test quest_ocr_fixtures`
  - `cargo test -p prism-protocol -p prism-ports -p prism-plugins-api -p prism-vision -p prism-core -p prism-sim-harness`
  - `cargo test --workspace && cargo clippy --workspace --all-targets -- -D warnings && cargo fmt --all -- --check`

---

## Multi-Source Coverage Audit

| Source | ID | Feature / Requirement / Constraint | Plans | Status |
|--------|----|------------------------------------|-------|--------|
| GOAL | — | Reliable `GameFacts` & 8+ active-quest `ParsedQuestLog` across resolutions, DPI scales, day/night via pure-Rust vision, bundled offline `ocrs`, and versioned fixtures | `02-01`..`02-11` | COVERED |
| REQ | `FOUND-03` | Versioned multi-DPI & day/night BSS screenshot fixtures + perturbations verified via `cargo test` | `02-02`, `02-09`, `02-10`, `02-11` | COVERED |
| REQ | `VISN-02` | HUD anchors, backpack fill %, hive prompts/balloons, Haste stacks, death, disconnect modals (day & night) | `02-01`, `02-05`, `02-06`, `02-09`, `02-10` | COVERED |
| REQ | `VISN-03` | Bundled offline OCR scrolling & stitching 8+ quest log into structured bears, objectives & progress counts | `02-02`, `02-03`, `02-04`, `02-07`, `02-08`, `02-11` | COVERED |
| CONTEXT | `D-01`..`D-04` | Synthetic + uniform drop-in Git fixture corpus, D-04 resolution/DPI/lighting/modal/quest matrix, perturbation suite & PII scrubber | `02-02`, `02-09`, `02-10`, `02-11` | COVERED |
| CONTEXT | `D-05`..`D-08` | Bundled SHA-256 `.rten` models as Tauri resources, lazy `TextRecognizer`, sub-5 ms non-OCR HUD, game-UI preprocessing + dictionary + `ocrs`/`rten` allowlist | `02-01`, `02-02`, `02-03`, `02-04`, `02-05`, `02-06`, `02-10`, `02-11` | COVERED |
| CONTEXT | `D-09`..`D-12` | Declarative `data/vision/` TOML profile, expanded backwards-compatible `GameFacts`, stateless pipeline + `DebouncedVisionPipeline`, graceful anchor-loss fallback | `02-01`, `02-05`, `02-06`, `02-10` | COVERED |
| CONTEXT | `D-13`..`D-16` | Hexagonal `QuestLogStitcher` + `QuestLogScanner`, hybrid 1D vertical NCC + fuzzy dedup, lossless `ParsedQuestLog`, `data/dictionaries/bss_quests.toml` + visual completion cues | `02-02`, `02-03`, `02-04`, `02-07`, `02-08`, `02-11` | COVERED |
| RESEARCH | Pitfalls 1–6 | `ocrs` `features = ["rten"]`, `rten/rten_format`, `OcrEngineParams` builder, MSRV `1.94`, `[profile.dev.package.*] opt-level = 2`, `.rten` before `tauri.conf.json`, `safety_boundaries.rs`/`deny.toml` parity | `02-01`, `02-02`, `02-03`, `02-04` | COVERED |
| VALIDATION | Wave 0 | All 9 Wave 0 assets & integration test files (`hud_fixtures.rs`, `perturbations.rs`, `quest_ocr_fixtures.rs`, `quest_log_scan.rs`, `data/*`, `tests/fixtures/*`) | `02-01`, `02-02`, `02-08`, `02-10`, `02-11` | COVERED |
| PROBES | 5 Edge + 4 Prohib | All 5 spec-less edge-probe items + 4 bespoke prohibitions (`PROHIB-01`..`PROHIB-04`) | `02-01`, `02-03`..`02-11` | COVERED |
| SECURITY | `T-02-01`..`T-02-25` | Strictly unique phase Threat IDs + `T-02-SC`, ASVS L2 (`block_on: medium`) | `02-01`..`02-11` | COVERED |

## OUTLINE COMPLETE
