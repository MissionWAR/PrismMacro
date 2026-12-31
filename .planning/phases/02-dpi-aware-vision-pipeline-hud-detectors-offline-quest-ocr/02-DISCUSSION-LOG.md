# Phase 2: DPI-Aware Vision Pipeline, HUD Detectors & Offline Quest OCR - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md — this log preserves the alternatives considered.

**Date:** 2026-12-31
**Phase:** 2-DPI-Aware Vision Pipeline, HUD Detectors & Offline Quest OCR
**Areas discussed:** Screenshot Fixture Corpus & Sourcing, OCR Model Packaging & Text Recognition Strategy, HUD Detection Contract, Anchors & Noise Resilience, Quest Log Scroll-Stitching & Normalization

---

## Screenshot Fixture Corpus & Sourcing

### Q1: How should Phase 2 source its multi-DPI and day/night BSS screenshot fixtures (`tests/fixtures/`)?

| Option | Description | Selected |
|--------|-------------|----------|
| Synthetic BSS-accurate fixtures now + real-screenshot drop-in harness | Phase 2 builds deterministic synthetic PNGs covering 100%/125%/150% DPI, day/night, balloons, disconnect modals, and 8+ scrolled quests so CI stays 100% green offline; real Roblox PNGs slot straight into the same manifest schema later (or at Milestone Checkpoint 1) | ✓ |
| Supply real BSS screenshots during Phase 2 | Pause/collect a real multi-DPI, day/night, and 8-bear quest log PNG pack from live Roblox before locking detector thresholds | |
| Hybrid (synthetic HUD/modal fixtures now + real quest-log screenshots supplied for OCR benchmarking) | Validates `ocrs` on actual BSS quest fonts early while keeping other scenarios synthetic until Phase 5 | |

**User's choice:** Synthetic BSS-accurate fixtures now + real-screenshot drop-in harness
**Notes:** Aligns with offline-first milestone verification; real captures slot directly into the same manifest schema later.

### Q2: How should versioned screenshot fixtures and their ground-truth metadata be stored in `tests/fixtures/`?

| Option | Description | Selected |
|--------|-------------|----------|
| Committed compact PNGs + typed manifest in `tests/fixtures/` | Versioned in Git (no Git LFS), with a uniform schema tagging source (synthetic vs real), resolution, DPI scale, lighting, and expected `GameFacts`/quests so future real captures drop right in | ✓ |
| Runtime-generated synthetic frames + separate real-captures directory | Keeps Git binary-free for synthetic cases and runs real PNG fixtures only when present in `tests/fixtures/real/` | |
| Git LFS for all fixture PNGs | Keeps main Git history lean if committing hundreds of high-res 1440p/4K real Roblox captures later | |
| You decide | Pick whichever fits dual-OS CI and `FOUND-03` cleanly | |

**User's choice:** Committed compact PNGs + typed manifest in `tests/fixtures/`
**Notes:** Avoids Git LFS CI sync issues while keeping the corpus versioned and PR-inspectable.

### Q3: What perturbation testing and contributor screenshot-hygiene guardrails should Phase 2 include for `tests/fixtures/`?

| Option | Description | Selected |
|--------|-------------|----------|
| Deterministic perturbation suite + PII scrub/check tool | Run seeded brightness/contrast/night-tint, pixel-jitter, and occlusion perturbations in `cargo test` on every fixture, plus a small CLI/helper that crops/masks chat and leaderboard username zones before committing real captures | ✓ |
| Perturbation suite only (no PII helper yet) | Test brightness/jitter/occlusion perturbations in `cargo test`; handle real screenshot anonymization manually in Phase 5/7 | |
| Minimal perturbation set (brightness + 2px jitter only) | Keep vision CI tests ultra-fast and add occlusion/PII tooling later | |
| You decide | Keep fixture CI fast and safe for a public OSS repo | |

**User's choice:** Deterministic perturbation suite + PII scrub/check tool
**Notes:** Protects player privacy when adding real Roblox screenshots to the public OSS repo.

### Q4: Which resolution, DPI, and scenario combinations should be locked in the Phase 2 fixture corpus?

| Option | Description | Selected |
|--------|-------------|----------|
| Full matrix | 1080p@100%/125%, 1440p@125%/150%, 4K@150%, and non-16:9 windowed (e.g. 1280×720 / 1366×768), covering day, night, balloon-at-hive, open chat/leaderboard, death, Error 267/277/279 + idle kick modals, and an 8+ quest scrolled log | ✓ |
| Focused core matrix | 1080p@100%/125% and 1440p@150% (day/night + all detector states & 8+ quest scroll), leaving 4K and odd windowed sizes to unit math tests on `ViewportMapper` | |
| You decide | Balance full coverage with fast `cargo test` runtime and compact fixture repo size | |

**User's choice:** Full matrix
**Notes:** Covers all target resolutions, DPI scales, lighting modes, overlays, disconnect modals, and scrolled quest logs from Phase 2 onward.

---

## OCR Model Packaging & Text Recognition Strategy

### Q1: How should the bundled `ocrs` neural model files (`text-detection.rten` + `text-recognition.rten`, ~12.2 MB) be stored and resolved across dev, CI, and release builds?

| Option | Description | Selected |
|--------|-------------|----------|
| Commit `.rten` models in `data/models/` with SHA-256 verification + Tauri resource bundling | Zero network dependency in dev, CI, or installer builds (totally offline), adding ~12.2 MB once to the repo while keeping the Rust binary lean | ✓ |
| Download-and-cache `.rten` models on demand in dev/CI (verified by pinned SHA-256) + bundle into Tauri installer at build time | Keeps Git history free of 12 MB binary weights, at the cost of a cache step in CI/local setup | |
| Embed via `include_bytes!` directly in `prism-vision` | Simplest runtime path resolution everywhere, at the cost of +12.2 MB in every compiled binary and slower link times | |
| You decide | Pick the cleanest balance for offline CI and Phase 8 NSIS bundling | |

**User's choice:** Commit `.rten` models in `data/models/` with SHA-256 verification + Tauri resource bundling
**Notes:** Guarantees 100% offline deterministic builds across dev, CI, and NSIS packaging.

### Q2: When should the bundled `ocrs` models be loaded into memory during a macro session?

| Option | Description | Selected |
|--------|-------------|----------|
| Lazy-load once on first OCR call behind an internal `TextRecognizer` trait | Pure farming ticks pay 0 MB / 0 ms OCR overhead until a quest scan or modal check runs, then models stay warm in memory; trait seam also enables fast unit tests alongside real `ocrs` fixture tests | ✓ |
| Eager-load at startup | Slightly slower app launch and permanent ~25–40 MB RAM footprint, but zero first-scan latency when opening the quest log | |
| Load-per-scan and unload after idle | Minimizes overnight RAM footprint at the cost of reloading ~12.2 MB models on every quest-log check | |
| You decide | Optimize for lightweight v1 overnight runs and clean testability | |

**User's choice:** Lazy-load once on first OCR call behind an internal `TextRecognizer` trait
**Notes:** Preserves lightweight v1 performance while keeping `ocrs` warm once used.

### Q3: Which detections should invoke bundled `ocrs` versus staying pure sub-millisecond pixel/template analysis?

| Option | Description | Selected |
|--------|-------------|----------|
| Fast non-OCR detectors on every tick + targeted OCR only on Quest Log scans and Disconnect modal confirmation | Keeps hot-path frame analysis under ~5 ms with zero per-tick OCR CPU spikes, using template/color/scanline matching for bag %, hive prompts, balloons, Haste stacks, and death | ✓ |
| Fast detectors on hot path + optional OCR cross-check for numeric HUD counters | Adds a bit more CPU on state transitions in exchange for reading exact numbers alongside bar fill ratios | |
| Run OCR broadly across HUD prompts (`[E] Make Honey`, Haste, disconnect, quests) | Maximizes text-based resilience to UI skin tweaks at the cost of higher CPU and lower frame rate | |
| You decide | Keep overnight CPU under 3% on modest laptops while maintaining high accuracy | |

**User's choice:** Fast non-OCR detectors on every tick + targeted OCR only on Quest Log scans and Disconnect modal confirmation
**Notes:** Avoids unthrottled OCR CPU spikes during overnight farming.

### Q4: How should the OCR pipeline guard against stylized BSS font misreads (e.g., `0`/`O`, `1`/`I`/`l`, comma-grouped numbers, outlined text)?

| Option | Description | Selected |
|--------|-------------|----------|
| Multi-stage preprocessing + domain-aware post-processing | 2×–3× upscale, contrast stretch, polarity normalize + canonical BSS dictionary fuzzy matcher & numeric sanitizer for `0`/`O`, `1`/`I`/`l`, comma-grouped counts, with pure-Rust `ocrs`/`rten` explicitly allowlisted in `safety_boundaries`/`deny.toml` | ✓ |
| Preprocessing + strict regex parsing only (no fuzzy dictionary) | Fails closed whenever `ocrs` drops or swaps a character, avoiding false matches at the cost of more re-scans | |
| Preprocessing + fallback lightweight digit template matcher for `X/Y` progress counts | Extra complexity, guards against stylized outline digits in real captures | |
| You decide | Maximize quest parsing accuracy without over-engineering before real-capture tuning | |

**User's choice:** Multi-stage preprocessing + domain-aware post-processing
**Notes:** Cleanly combines preprocessing with canonical BSS dictionary normalization while keeping `ort`/`opencv`/`candle-core`/`tch` banned.

---

## HUD Detection Contract, Anchors & Noise Resilience

### Q1: Where should HUD anchor layouts, ROI definitions, and HSV/template detector thresholds live?

| Option | Description | Selected |
|--------|-------------|----------|
| Versioned declarative TOML profiles in `data/vision/` (embedded defaults + optional override) | Centralizes Roblox topbar/BSS HUD anchors, HSV ranges, and thresholds so Roblox UI updates are tiny data patches and Phase 7 Calibration can inspect/tune them | ✓ |
| Pure Rust constants in `prism-vision` | Fastest zero-parsing startup and compile-time checked, at the cost of requiring a Rust rebuild whenever Roblox shifts its topbar layout | |
| You decide | Keep Phase 2 simple while staying aligned with `ARCHITECTURE.md`'s `data/` convention | |

**User's choice:** Versioned declarative TOML profiles in `data/vision/` (embedded defaults + optional override)
**Notes:** Directly supports data-driven maintenance and Phase 7 Calibration UI.

### Q2: How should `GameFacts` evolve in Phase 2 to expose `VISN-02` signals (HUD anchors, hive prompts/balloons, disconnect codes, and confidence)?

| Option | Description | Selected |
|--------|-------------|----------|
| Rich structured `GameFacts` with per-signal confidence (`0.0..=1.0`) | Keep existing Phase 1 fields plus typed `DisconnectReason` (`Error267`/`277`/`279`/`IdleKick`/`Unknown`), `HivePromptKind` (`ClaimHive`/`MakeHoney`/`None`), `hive_balloon_present`, `hud_anchors` (pollen bar, quest panel, topbar), and `hud_hygiene` flags (`chat_open`, `leaderboard_open`) | ✓ |
| Minimal flat booleans/numbers only | Add flat fields (`has_hive_balloon`, `hive_claim_prompt`, `disconnect_code`) without per-detector confidence scores or anchor bounding boxes | |
| Split `GameFacts` (lightweight hot-path) vs `HudDiagnostics` | Keeps `GameFacts` tiny while exposing detailed telemetry through a second method | |
| You decide | Pick the cleanest ergonomic shape for `prism-core` (Phases 3–6) and Phase 7 Calibration UI | |

**User's choice:** Rich structured `GameFacts` with per-signal confidence (`0.0..=1.0`)
**Notes:** Backwards-compatible with Phase 1 `prism-core` while giving Phases 3–7 rich structured signals.

### Q3: Where should multi-frame temporal debouncing (preventing particle flashes or transient occlusions from triggering false resets) live?

| Option | Description | Selected |
|--------|-------------|----------|
| Stateless single-frame analyzer + composable `DebouncedVisionPipeline` decorator | Keeps single-frame fixture tests 100% pure and deterministic while giving live/sim sessions configurable N-frame stability (e.g. 2–3 frames for bag-full, death, disconnect) and clean reset on focus loss or resume | ✓ |
| Stateful debouncing baked directly inside every detector | Simpler single type to wire, but forces single-frame fixture tests to feed duplicate frames or disable debouncing via flags | |
| No debouncing in `prism-vision` (leave all temporal smoothing to `prism-core` FSM) | Keeps vision purely single-frame, duplicating debounce logic across core states later | |
| You decide | Pick the cleanest design for both single-frame fixture tests and overnight reliability | |

**User's choice:** Stateless single-frame analyzer + composable `DebouncedVisionPipeline` decorator
**Notes:** Best separation between deterministic single-frame testing and noise-resilient runtime operation.

### Q4: How should `ViewportMapper` and HUD detectors behave when primary HUD anchors are temporarily missing or occluded (loading screens, announcements, chat/leaderboard)?

| Option | Description | Selected |
|--------|-------------|----------|
| Graceful proportional fallback with explicit `anchor_confidence` + occlusion flags | Never return `VisionError` for valid frames; fall back to DPI-scaled proportional ROIs, lower affected signal confidences, and report `hud_anchors_detected=false` plus `chat_open`/`leaderboard_open` so Phases 3/5 can distinguish loading screens or close overlays cleanly | ✓ |
| Fail-closed with `VisionError::HudAnchorNotFound` | Forces `prism-core` to treat missing anchors as a frame error and retry or pause until anchors reappear | |
| Cache last-known anchor rect indefinitely until resolution changes | Avoids fallback jitter during brief occlusions, at the risk of stale offsets if Roblox changes layout mid-session | |
| You decide | Align with Phase 3 HUD hygiene and Phase 5 reconnect loading-screen detection | |

**User's choice:** Graceful proportional fallback with explicit `anchor_confidence` + occlusion flags
**Notes:** Lets Phase 3 close open overlays and Phase 5 distinguish Roblox loading screens cleanly.

---

## Quest Log Scroll-Stitching & Normalization

### Q1: How should Quest Log scrolling and multi-frame stitching be split between `prism-vision` and `prism-core`?

| Option | Description | Selected |
|--------|-------------|----------|
| Pure `QuestLogStitcher` in `prism-vision` + thin `QuestLogScanner` coordinator in `prism-core` | `prism-vision` stays 100% input-free (stitches frames, detects scroll-bottom plateau, runs `ocrs` + normalizer), while `prism-core` drives `SafeInputController` mouse scrolling and is verified end-to-end against an 8+ quest virtual-scroll fixture in `prism-sim-harness` | ✓ |
| Pure `QuestLogStitcher` in `prism-vision` only | Phase 2 tests stitching on pre-captured frame sequences and defers the interactive mouse-scroll loop to Phase 6 | |
| You decide | Satisfy `VISN-03` cleanly while preserving Phase 1's strict single-writer `SafeInputController` boundary | |

**User's choice:** Pure `QuestLogStitcher` in `prism-vision` + thin `QuestLogScanner` coordinator in `prism-core`
**Notes:** Delivers full `VISN-03` scroll+stitch verification offline while respecting Hexagonal boundaries.

### Q2: Which stitching strategy should `QuestLogStitcher` use across overlapping scroll frames?

| Option | Description | Selected |
|--------|-------------|----------|
| Hybrid: 1D vertical NCC image stitching before OCR + fuzzy text-level deduplication safety net | Reconstructs clipped lines cleanly into one continuous quest-panel strip before running `ocrs`, with fuzzy bear/objective deduplication if scroll-step jitter prevents an exact pixel seam | ✓ |
| Image-level 1D vertical NCC stitching only | Simpler single pass into `ocrs`, failing the scan and retrying if a pixel seam cannot be found | |
| Per-frame OCR + post-OCR fuzzy line deduplication | Avoids image stitching math altogether, at the cost of running `ocrs` multiple times and risking dropped lines clipped at frame edges | |
| You decide | Pick the most resilient approach for 8+ quest multi-page BSS logs | |

**User's choice:** Hybrid: 1D vertical NCC image stitching before OCR + fuzzy text-level deduplication safety net
**Notes:** Reconstructs clipped lines before OCR while remaining resilient to scroll jitter.

### Q3: How should the structured Quest Log output handle non-v1 bears (Spirit, Onett, Dapper, event quests) and unrecognized objective lines?

| Option | Description | Selected |
|--------|-------------|----------|
| Preserve everything losslessly | Classify bears as `KnownV1Bear` (8 v1 bears) vs `OtherBear(raw_name)`, and classify objectives with normalized description + current/target counts + raw OCR text + confidence + unrecognized flag (never silently dropping lines so Phase 6 can quarantine unknown tasks safely and never false-complete a quest) | ✓ |
| Filter to the 8 v1 bears only and preserve unrecognized objectives inside them | Ignores Spirit/Onett/Dapper/event quests during parsing, reducing noise while still protecting the 8 v1 bears against unknown lines | |
| Strict known-vocabulary parsing only | Drop lines that do not match the canonical BSS quest dictionary and flag the quest scan as low-confidence for retry | |
| You decide | Align directly with Phase 6's `QUST-05` 3-tier safety quarantine | |

**User's choice:** Preserve everything losslessly
**Notes:** Feeds directly into Phase 6's 3-tier safety policy and future v2 bear expansion.

### Q4: How should canonical BSS quest vocabulary and objective completion signals be structured?

| Option | Description | Selected |
|--------|-------------|----------|
| Declarative `data/dictionaries/bss_quests.toml` + dual text/visual completion check | Centralizes all 8 v1 bear aliases, 17 field names, mobs, tokens, and colors in TOML (shared with Phase 6), and requires both OCR progress (`current`/`target`) and visual progress-bar/`Complete!` state to be exposed on each objective so turn-ins never trigger on partial counts | ✓ |
| Declarative `data/dictionaries/bss_quests.toml` + OCR count-only completion | Skips visual progress-bar sampling on quest cards and derives completion strictly from OCR'd `current >= target` counts | |
| Hardcoded Rust vocabulary tables + dual text/visual completion check | Avoids TOML loading in `prism-vision` at the cost of rebuilding for new BSS quest phrases | |
| You decide | Keep Phase 2 clean and ready for Phase 6's declarative 8-bear quest engine | |

**User's choice:** Declarative `data/dictionaries/bss_quests.toml` + dual text/visual completion check
**Notes:** Prevents false turn-ins on OCR count misreads and shares one canonical dictionary with Phase 6.

---

## the agent's Discretion

- Crate version alignment for `image`, `imageproc`, `ocrs`, `rten`, and fuzzy matching (respecting `deny.toml` licenses and `STACK.md`)
- `[profile.dev.package.*]` optimization level for `rten`/`ocrs` to keep debug tests fast
- Internal module layout inside `crates/prism-vision/src/`
- Synthetic fixture renderer implementation and calibrated HSV/NCC numerical thresholds

## Deferred Ideas

None — discussion stayed within Phase 2 scope.
