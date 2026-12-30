# Project Research Summary

**Project:** BSS Macro (Working Title)
**Domain:** Standalone External Windows Desktop Automation Macro for Roblox *Bee Swarm Simulator*
**Researched:** 2026-12-30
**Confidence:** HIGH

## Executive Summary

*Bee Swarm Simulator* (BSS) macros sit in a demanding desktop automation niche: non-technical Windows gamers expect zero-setup installation, clean modern controls, and 12–24 hour unattended overnight reliability across wildly varying display scalings, game lighting, and fluctuating walkspeeds—all while remaining 100% external to Roblox to avoid Hyperion (Byfron) anti-cheat bans. Existing leaders each leave clear openings: Natro Macro (AutoHotkey) is the overnight honey standard but suffers from a cramped legacy UI, strict 100% Windows DPI scaling, and omission of 5 of the 8 core progression bears; Revolution Macro and Fuzzy Macro (Python) modernize the UX and add heavy AI gathering, but incur bulky installers, higher RAM footprints, Windows Defender false positives (PyInstaller), or paywalled tiers.

The recommended approach is a **Tauri v2 (`2.13.1`) + Rust (`1.101.0`, Edition 2024) + React (`19.3.1`) / TypeScript (`7.1.2`) / Tailwind CSS v4 (`4.3.5`) / shadcn/ui** desktop application structured as a **Hexagonal (Ports-and-Adapters) Cargo workspace**. This delivers a ~18–22 MB NSIS `.exe` installer, ~30–60 MB idle RAM overnight, native zero-GC movement timing via Microsoft's `windows` crate (`0.101.0`) + `spin_sleep`, and first-class offline automated verification (`cargo test` + screenshot fixtures + virtual-clock dry-run simulator + Vitest `mockIPC`) so live Roblox testing stays batched to milestone checkpoints. Core automation is kept strictly OS-free behind six narrow port traits (`ScreenCapture`, `InputDriver`, `WindowManager`, `Clock`, `HotkeyProvider`, `GameLauncher`), with an opt-in `GatherStrategy` seam reserving local ONNX/DirectML AI gathering for v2+ at zero v1 bloat.

The primary risks are (1) Windows automation fragility—Roblox ignoring virtual-key inputs without hardware scan codes, stuck keys on pause/focus-loss, 125%/150% DPI breakage, and dual-GPU/Direct3D capture failures; (2) overnight gameplay drift—Haste/Bear Morph movespeed spikes, non-Saturator field drift, Buoyant Bee balloons occluding hive pads, and Roblox disconnect/Wednesday-updater loops; and (3) 8-bear quest deadlocks or destructive inventory mistakes (e.g., overwriting Gifted/Mythic bees with Royal Jelly). All three are mitigable by architecture: a trait-backed `ScreenCapture` chain (`xcap` DXGI Desktop Duplication primary + WGC and `BitBlt` fallbacks), an RAII `SafeInputController` with a held-key ledger and `RegisterHotKey` emergency stop, client-anchored Per-Monitor DPI v2 vision with pure-Rust `ocrs`, tiered Saturator + wall/corner drift compensation, and a data-driven Quest Engine enforcing a strict 3-tier objective safety taxonomy (`AUTOMATABLE_SAFE`, `AUTOMATABLE_GATED_OPT_IN`, `MANUAL_REQUIRED` quarantine).

## Key Findings

### Recommended Stack

The stack optimizes simultaneously for tiny low-AV-friction Windows distribution, deterministic sub-millisecond timing, modern UI velocity, and offline CI testability without Roblox running (see [STACK.md](STACK.md)).

**Core technologies:**
- **Rust `1.101.0` (Edition 2024) + Tauri v2 `2.13.1`:** Native MSVC backend + WebView2 desktop shell producing a ~18–22 MB NSIS installer and ~30–60 MB idle RAM, with official plugins for `RegisterHotKey` global hotkeys (`tauri-plugin-global-shortcut` `2.4.1`), single-instance lock (`2.5.5`), structured log bridging (`2.10.2`), and signed GitHub Releases auto-updates (`tauri-plugin-updater` `2.14.1` + `tauri-action@v1`).
- **React `19.3.1` + TypeScript `7.1.2` + Vite `8.4.6` + Tailwind CSS v4 `4.3.5` + shadcn/ui + Zustand `5.1.1`:** Fast iteration on modern dark-mode dashboards, quest cards, preflight checklists, and capped live log viewers, kept type-safe against Rust DTOs via `ts-rs` (`12.0.1`).
- **Microsoft `windows` crate `0.101.0` + `spin_sleep` `1.3.3`:** Direct, zero-abstraction Win32 `SendInput` with explicit hardware scan codes (`KEYEVENTF_SCANCODE` / `KEYEVENTF_EXTENDEDKEY`), `DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2`, `GetClientRect`/`ClientToScreen`, `MOUSEEVENTF_VIRTUALDESK`, `timeBeginPeriod(1)` RAII timing, and `roblox://` launching.
- **Trait-backed `ScreenCapture` (`xcap` `0.11.0` primary + WGC/`BitBlt` fallback):** Reconciles DXGI vs. WGC trade-offs cleanly—`xcap` DXGI Desktop Duplication captures GPU-speed borderless frames without triggering Windows Graphics Capture's unremovable yellow border on unpackaged Win32/NSIS apps, while automatic/selectable WGC (`windows-capture` `2.0.1`) and GDI `BitBlt` fallbacks handle Optimus dual-GPU laptops, Direct3D quirks, and RDP/VM environments.
- **Pure-Rust Vision & OCR (`image` `0.25.10` + `imageproc` `0.27.0` + `ocrs` `0.14.0` / `rten` `0.28`):** Zero OpenCV C++ DLL bloat and zero OS OCR language-pack fragility (~12.2 MB bundled `.rten` models); runs deterministically on any Windows locale and headless Linux CI. Behind an `OcrEngine` trait so `Windows.Media.Ocr` or ONNX OCR can be plugged in if empirical BSS font testing demands it.
- **Offline Testing & v2 AI Seam:** `cargo test` + `insta` (`1.49.0`) snapshots for core/vision/dry-run timelines, Vitest (`5.1.2`) + `@tauri-apps/api/mocks` (`mockIPC`) for frontend views, `tauri-driver` + WebdriverIO for milestone E2E smoke tests, and optional v2-only `ort` (`2.0.0-rc.15`, `load-dynamic` + DirectML) behind a `GatherStrategy` / `VisionDetector` trait adding 0 MB to v1.

**Explicitly avoided:** AutoHotkey, PyInstaller `--onefile`/UPX (Defender false positives), Electron (200–400 MB idle RAM), `enigo` (drops scan-code control), OpenCV in v1, `SetWindowsHookEx`/`WH_KEYBOARD_LL` (keylogger heuristics), `interception.sys`, memory reading, and default admin elevation (UIPI mismatch).

### Expected Features

v1 targets the exact gap between Natro's reliability and modern usability/quest breadth while ruthlessly deferring endgame bloat to v2+ (see [FEATURES.md](FEATURES.md)).

**Must have (table stakes):**
- Zero-setup standalone Windows `.exe`/installer with modern sidebar UI, live status/logs, and instant global hotkeys (`F1`/`F2`/`F3`, rebindable).
- Hive detection & auto-claiming (slots 1–6), character reset & Classic camera normalization, base walkspeed + live Haste stack compensation.
- All 17 field paths across all 6 bee gates (both Cannon+Glider and early-game ground-walk fallbacks), sprinkler placement (Basic through Supreme Saturator), and 4–5 proven geometric gathering patterns (`Squares`, `Snake`, `CornerXSnake`, `Stationary`, `e_lol`-style).
- Bag-full detection, `Walk`/`Reset`/`Whirligig` hive return, honey + hive balloon conversion, stuck/death recovery, and disconnect detection with Private Server / public auto-reconnect.
- Repeatable quest baseline (Polar Bear, Gifted Bucko Bee, Gifted Riley Bee).

**Should have (competitive differentiators):**
- **Full 8-Bear Modular Quest Engine in v1:** Adds Black Bear (75-quest Mythic Egg storyline + repeatables), Mother Bear, Brown Bear (with 1-hour cooldown persistence), Panda Bear (mob patrols + opt-in Ant Challenge), and Science Bear (31 quests + Translator tracking) alongside Polar, Bucko, and Riley.
- **Multi-Quest Shared-Field & Mob Batching Scheduler:** Scores candidate fields/mob routes across all enabled bears so one gather or patrol advances overlapping quests simultaneously.
- **Native 100%/125%/150% DPI & Multi-Resolution Support + Guided Preflight Wizard:** Eliminates Natro's #1 complaint ("strict 100% DPI" and cryptic GUI offset crashes).
- **Non-Saturator Drift Compensation:** Wall/corner-bump realignment so early/mid-game players (the primary 8-bear audience) don't drift out of fields.
- **Strict Safety Guardrails on Destructive/Manual Quests:** Completes all automatable sub-tasks, then cleanly quarantines manual/account-mutating objectives (Royal Jelly, Star Treats, Gifted Bees, Discover Bee Types, Badges, Blender, locked bee gates) with clear UI badges instead of deadlocking or damaging player hives.
- **Clean `GatherStrategy` Plugin Seam + Offline Fixture/Dry-Run Harness:** Ready for v2 opt-in AI/CV and fast regression-free updates.

**Defer (v2+):**
- Opt-in local AI/CV token chasing (`ort` DirectML), Planters & Nectar management, endgame bosses & server hopping (Vicious/Mondo/Coconut Crab/Stump Snail/Tunnel Bear/Stick Bug), Puffshrooms, Sticker Seeker, Spirit/Onett/Dapper/Robo/Gummy/Beesmas bears, Discord webhooks/remote bot, Natro config importer / Bloom Shaker routing (v1.x polish), and macOS/Linux support.

### Architecture Approach

A strict **Hexagonal (Ports-and-Adapters) Event-Driven Desktop Architecture** enforces compile-time isolation across a Cargo workspace so `bss-core` and `bss-vision` contain zero Win32 or UI imports (see [ARCHITECTURE.md](ARCHITECTURE.md)). Data assets (`data/bears/*.toml`, `fields/`, `paths/`, `patterns/`, `templates/`, `dictionaries/`) are cleanly separated from execution code and schema-validated in tests.

**Major components:**
1. **Desktop UI (`src/`) & App Host (`src-tauri/`):** Reactive React/TS views communicating over typed IPC (`invoke` commands + throttled ≤10 Hz `EngineSnapshot`/log streams); `MacroSupervisor` owns lifecycle (`Idle/Running/Paused/Stopping`), cancellation tokens, TOML profile persistence, and global hotkey routing on an unblocked control path.
2. **Hexagonal Ports (`bss-ports`) & Shared DTOs (`bss-protocol`):** Narrow mockable traits (`ScreenCapture`, `InputDriver`, `WindowManager`, `Clock`, `HotkeyProvider`, `GameLauncher`) separating domain logic from OS adapters.
3. **Core Automation Engine (`bss-core`):** Hierarchical Priority FSM (`Reconnect > Recover > ClaimHive > Convert > TurnIn > ScanQuests > QuestGoal > DefaultGather`), `SafeInputController` (held-key ledger + interruptible waits + RAII `Drop` release), declarative Navigation/Pattern Engine, Recovery/Reconnect Controller, and Data-Driven 8-Bear Quest Engine (Objective AST, reusable executors, Synergy Planner, and 3-tier safety policy).
4. **Vision & OCR Pipeline (`bss-vision`):** Pure-Rust `ViewportMapper` (anchor-relative client coordinates across resolutions/DPI), HSV/NCC detectors (`BagFull`, `HiveSlot`, `Converting`, `Haste`, `Death`, `Disconnect`), and scrolling Quest Log OCR stitcher + canonical fuzzy dictionary normalizer.
5. **Plugin Boundary (`bss-plugins-api`):** Versioned `GatherStrategy` and `VisionExtension` traits returning movement intents only (never owning `InputDriver` directly), with zero ML allocations in v1 lightweight mode.
6. **Platform & Test Adapters (`bss-platform-win32` vs. `bss-sim-harness`):** Thin (<1,000 LOC) Windows-only adapter swapped at the composition root against an offline simulator (`VirtualClock`, `RecordingInputDriver`, `FixtureFrameProvider`, `ScriptedWorldSim`) powering a 4-tier automated offline verification pyramid plus batched Milestone live-Roblox checkpoints.

### Critical Pitfalls

Across Natro, Revolution, Fuzzy, and Win32 automation ecosystems, five failure modes dominate overnight crashes and user drop-off (see [PITFALLS.md](PITFALLS.md)):

1. **Roblox Input Rejection, Stuck Keys & Focus Leakage (Pitfalls #1 & #2):** Roblox 3D ignores virtual-key-only `SendInput` and warps mouse drags under Windows pointer acceleration; crashes or toast popups mid-hold leave `WASD`/`Shift` stuck down or spray keys into other apps. *Prevention:* Hardware scan codes (`KEYEVENTF_SCANCODE`/`EXTENDEDKEY`), `,`/`.` camera snaps over mouse drags, `SafeInputController` RAII held-key ledger releasing all keys in <10 ms on Pause/Stop/focus-loss/panic, and `GetForegroundWindow() == robloxHwnd` verification before every input batch.
2. **DPI Virtualization, Multi-Monitor Math & Direct3D Capture Failures (Pitfall #3):** Hardcoded 1080p@100% offsets break on most Windows laptops (125%/150% DPI), negative-X secondary monitors break naive mouse clicks, and single-backend capture hits black frames or yellow WGC borders. *Prevention:* `DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2`, client-area anchoring (`GetClientRect` + `ClientToScreen`), `MOUSEEVENTF_VIRTUALDESK` normalization, and trait-backed `xcap` DXGI primary + WGC/`BitBlt` fallback.
3. **Movespeed Variance, Non-Saturator Drift & Night/Balloon Vision Fragility (Pitfalls #4 & #5):** Haste (1×–10×) and Bear Morph break open-loop paths; early/mid-game players lack Supreme Saturator; Buoyant Bee balloons, night lighting, open chat/leaderboard, and missing OS OCR packs trigger infinite reset loops. *Prevention:* Dynamic movespeed/Haste scaling, dual-tier drift comp (Saturator + wall/corner bump), HUD hygiene normalization on start/reconnect, HSV/NCC multi-signal detectors (never exact RGB), and bundled pure-Rust `ocrs`.
4. **8-Bear Quest Deadlocks, Scrolled-Log Clipping & Destructive Resource Traps (Pitfalls #6 & #7):** Unreachable bee gates, missing Bucko/Riley Translators, Brown Bear's 1h cooldown, clipped 8-quest logs, 10-page storyline dialogs, or auto-spending Royal Jelly/Star Treats cause infinite loops or account damage. *Prevention:* Scroll-and-stitch quest scanner, closed-loop dialog advancement until frame closes (bounded), explicit 3-tier objective classification (`AUTOMATABLE_SAFE`, `AUTOMATABLE_GATED_OPT_IN`, `MANUAL_REQUIRED` quarantine), and Brown Bear cooldown / Translator-missing detection.
5. **Auto-Reconnect Loops, Defender False Positives & Testing Blind Spots (Pitfalls #8, #9 & #10):** Error 277/279/267 modals keep `RobloxPlayerBeta.exe` alive, UWP Roblox hijacks `roblox://`, Wednesday updates get killed mid-patch, and PyInstaller/`SetWindowsHookEx` trigger `Wacatac` AV flags. *Prevention:* Explicit reconnect FSM with UWP detection, private-server URL sanitizer, 120s updater tolerance, exponential backoff, native Tauri NSIS packaging + `RegisterHotKey` (zero hooks/memory/driver imports), and a combined testing pyramid (perturbed multi-DPI fixtures + Haste-jitter physics simulator + mock-HWND Win32 smoke tests + batched live checkpoints).

## Implications for Roadmap

Based on the workspace dependency DAG, feature prerequisites, and pitfall-prevention gates, a **6-phase roadmap** builds bottom-up so every phase delivers automated offline verification before touching live Roblox (limiting manual Roblox sessions to two structured Milestone Checkpoints):

### Phase 1: Workspace Foundation, Hexagonal Ports, Safe Input & Offline Test Harness
**Rationale:** Establishing compile-time crate boundaries (`bss-core` / `bss-vision` free of Win32), the `SafeInputController` RAII contract, `VirtualClock`, and `bss-sim-harness` first guarantees every subsequent phase gets millisecond offline testing and zero stuck-key regressions from day one.
**Delivers:** Cargo workspace (`bss-protocol`, `bss-ports`, `bss-plugins-api`, `bss-sim-harness`, `src-tauri`), `ts-rs` DTO codegen, `SafeInputController` + `RunSignal` interruption harness, starter Tauri v2 + React 19/Tailwind v4/shadcn/ui shell with Vitest `mockIPC`, and CI guardrails (`#![deny(clippy::unwrap_used)]`, forbidden Win32 hook/memory/driver import audit).
**Addresses:** Offline fixture/dry-run testability, clean `GatherStrategy` plugin seam, standalone app skeleton.
**Avoids:** Pitfall #2 (stuck-key architecture), Pitfall #9 (banned hook/memory libraries), Pitfall #10 (testing blind spots), Anti-Pattern #1 (direct OS sleeps in domain logic).

### Phase 2: DPI-Aware Vision, Anchored HUD Detectors, OCR Pipeline & Fixture Corpus
**Rationale:** Every gameplay and quest decision depends on typed `GameFacts`. Building anchor-relative multi-DPI ROI mapping and pure-Rust `imageproc`/`ocrs` detectors against a real BSS screenshot corpus before the Core FSM prevents hardcoded 1080p assumptions from spreading.
**Delivers:** `bss-vision` crate (`ViewportMapper` for 100%/125%/150% DPI & multi-res, HSV/NCC detectors for Bag%, Hive Claim/Slot/Convert, Balloon/HUD state, Haste buff stacks, Death, Disconnect Error 277/279/267 modals, and scrolling Quest Log OCR stitcher + canonical BSS fuzzy dictionary) plus versioned `tests/fixtures/` suite with synthetic ±20% brightness/jitter perturbation tests.
**Uses:** `image`, `imageproc`, `ocrs` + `rten` (with `opt-level = 2` in dev profile for fast tests), `insta`.
**Implements:** Vision & OCR Pipeline, `OcrEngine` trait seam.
**Avoids:** Pitfall #3 (hardcoded 1080p/100% DPI), Pitfall #5 (night lighting, balloons, HUD overlaps, OS OCR pack gaps), Pitfall #7 (quest log scroll clipping).

### Phase 3: Core Gameplay Loop — State Machine, Navigation, Movespeed/Haste & Gathering
**Rationale:** All 8 bears delegate field travel, gathering, and honey conversion to the core loop. Stabilizing deterministic navigation, walkspeed/Haste compensation, non-Saturator drift correction, and the Priority FSM in the offline physics simulator ensures quests build on a rock-solid foundation.
**Delivers:** `bss-core` Priority FSM & Scheduler, declarative `data/` definitions (17 fields across 6 bee gates, cannon+glider AND early-game ground-walk paths, sprinkler placement, 5 geometric gathering patterns implementing `PatternGatherStrategy`), dynamic walkspeed/Haste hold scaling, dual-tier drift compensation (Supreme Saturator + wall/corner bump), hive claiming/reset/camera-normalization/return (`Walk`/`Reset`/`Whirligig`)/balloon conversion, verified via 12-hour virtual-clock dry-run soak tests in `bss-sim-harness` with randomized Haste 1×–10× and 0 stuck keys.
**Addresses:** Entire table-stakes core farming loop + non-Saturator drift differentiator.
**Avoids:** Pitfall #4 (movespeed variance & early-game drift), Anti-Pattern #2 & #5.

### Phase 4: Win32 Platform Adapter, Global Hotkeys & Overnight Reliability
**Rationale:** Isolates all real Windows OS integration into a thin (<1,000 LOC) `bss-platform-win32` crate paired with `bss-core/recovery`, unlocking the first batched **Live Roblox Milestone Checkpoint** to prove real-world capture, scan codes, hotkeys, and overnight recovery before investing in 8-bear quest complexity.
**Delivers:** `bss-platform-win32` (Per-Monitor DPI v2, trait-backed `ScreenCapture` with `xcap` DXGI primary + WGC/`BitBlt` fallback, raw `SendInput` with `KEYEVENTF_SCANCODE`/`EXTENDEDKEY` + `MOUSEEVENTF_VIRTUALDESK` + `,`/`.` camera snaps, `spin_sleep` + `timeBeginPeriod(1)`, `RegisterHotKey` Start/Pause/Stop with conflict handling, foreground focus guard, safe private-server URL parser + `roblox://` launcher with UWP detection & 120s updater tolerance), `bss-core/recovery` (stuck/death watchdogs + exponential-backoff reconnect FSM), mock-HWND Win32 integration & 10,000-capture handle-leak soak tests.
**Addresses:** Global hotkeys, stuck/death recovery, disconnect detection & Private Server auto-reconnect.
**Avoids:** Pitfall #1 (scan codes & mouse accel), Pitfall #2 (focus leakage), Pitfall #3 (multi-monitor/Direct3D black frames), Pitfall #8 (reconnect loops & Wednesday updates), handle/GDI memory leaks.
**★ Milestone Checkpoint 1 (Live Roblox):** Verify scan-code WASD & `,`/`.` camera snaps, borderless capture at 100% & 125% DPI, <50ms zero-stuck-key `F3` stop, 15-min Haste gather/drift (with & without Saturator), balloon hive conversion, and Error 277 reconnect.

### Phase 5: Data-Driven 8-Bear Modular Quest Engine
**Rationale:** With core navigation, vision, and live Win32 primitives proven, layering the 8 v1 bears onto a unified declarative engine avoids per-bear spaghetti while rolling out cleanly in complexity tiers (Tier 1: Black/Brown pollen → Tier 2: Polar + respawn-aware mob patrols → Tier 3: Bucko/Riley/Panda/Mother/Science primitives & safety gates).
**Delivers:** `bss-core/quests` + `data/bears/*.toml` for all 8 v1 bears, Objective AST, 3-tier safety taxonomy (`AUTOMATABLE_SAFE`, `AUTOMATABLE_GATED_OPT_IN`, `MANUAL_REQUIRED` quarantine), Multi-Quest Shared-Field & Mob Synergy Planner, closed-loop NPC Dialog Driver (loops until dialog frame closes), respawn-timer-aware Mob-Run executor, Goo (capped Gumdrops), Ability Token, and Field Booster executors, opt-in guarded Hive Treat-Feeding (never Star Treats/Royal Jelly) & Ant Challenge primitives, Brown Bear 1h cooldown persistence, and Bucko/Riley Translator-missing detection — verified via offline multi-bear simulator & 8-bear scrolled OCR fixture tests.
**Addresses:** Full 8-bear v1 differentiator, multi-quest synergy batching, safe guardrails for destructive/manual objectives.
**Avoids:** Pitfall #6 (quest deadlocks & destructive resource traps), Pitfall #7 (multi-page dialogs & multi-objective clipping), Anti-Pattern #3 (per-bear script duplication).

### Phase 6: Modern Desktop UI, Guided Onboarding, Diagnostics & Standalone Packaging
**Rationale:** Building the full production UI once `EngineSnapshot`, `QuestSnapshot`, and bear status schemas stabilize avoids rework; bundling installer packaging, auto-updater, and clean-VM verification here delivers a public-ready v1 release.
**Delivers:** Full React 19 + Tailwind v4 + shadcn/ui application (Sidebar: Dashboard, Gather, Quests, Recovery/Safety, Calibration, Logs/Diagnostics, Settings; Guided First-Run Wizard & 1-click live Preflight Check; compact Mini-Mode overlay; TOML profile save/load with atomic writes; capped UI log ring buffer + rotating daily disk logs + diagnostic snapshot exporter), headless Vitest UI contract suite, `tauri-driver` + WebdriverIO `--dry-run` E2E tests, and GitHub Actions NSIS release workflow (`tauri-action@v1` + `tauri-plugin-updater` + SHA-256 checksums + WDSI/Defender verification).
**Addresses:** Modern zero-clutter UI, standalone zero-setup `.exe` installer, guided movespeed/preflight onboarding, public GitHub release readiness.
**Avoids:** Pitfall #9 (Defender/SmartScreen friction), UX pitfalls (cryptic errors, 80-knob clutter), UI-thread freezes.
**★ Milestone Checkpoint 2 (Live Roblox):** End-to-end overnight soak test, multi-bear live turn-in spot-check, and fresh Windows VM install test under Windows Defender + non-English Windows locale.

### Phase Ordering Rationale

- **Bottom-up along the Hexagonal DAG:** `bss-ports` & `bss-sim-harness` (Phase 1) → `bss-vision` (Phase 2) → `bss-core` loop (Phase 3) → `bss-platform-win32` & recovery (Phase 4) → `bss-core/quests` (Phase 5) → `src/` UI & NSIS release (Phase 6). No phase ever needs to retro-fit mocks onto Win32-coupled code.
- **De-risks live Roblox physics before 8-bear scope:** Placing Milestone Checkpoint 1 at the end of Phase 4 proves real Roblox input, DPI capture, Haste scaling, and reconnect *before* encoding 8 bears' NPC routes and quest routines.
- **Schema stability before UI polish:** Finalizing `QuestSnapshot`, bear quarantine badges, and recovery states in Phases 4–5 allows Phase 6 to wire the full modern UI cleanly with zero IPC churn.

### Research Flags

Phases likely needing deeper research/validation during planning:
- **Phase 2 (Vision & OCR Pipeline):** Empirical accuracy of pure-Rust `ocrs` (`0.14.0`) on stylized BSS quest/HUD fonts (and optimal grayscale/threshold/2x–3x upscale preprocessing), plus exact Roblox Topbar / BSS HUD anchor proportions across 720p/1080p/1440p/4K and 100%/125%/150% DPI. Requires collecting real baseline BSS screenshots early.
- **Phase 3 (Core Navigation & Gathering):** Exact BSS 17-field cannon trajectories, early-game ground-walk routes, and wall/corner drift-alignment geometry per field (cross-reference Natro's public `Paths-Patterns` mechanics without copying AHK code).
- **Phase 4 (Win32 Adapter & Reconnect):** Optimus dual-GPU `xcap` DXGI → WGC fallback detection (`DXGI_ERROR_UNSUPPORTED`), Roblox `roblox://` UWP-vs-Win32 registry/protocol checks, and current Roblox share-link (`/share?code=`) resolution behavior.
- **Phase 5 (8-Bear Quest Engine):** Current BSS Winter **Bloom/Petal** repeatable quest text variations (Polar/Bucko/Riley), exact NPC dialog box visual markers across all 8 bears, and Mother Bear Hive-UI slot coordinates for guarded opt-in treat feeding.

Phases with standard patterns (skip deep research-phase):
- **Phase 1 (Workspace, Ports, SafeInputController & Test Harness):** Well-established Rust Cargo workspace, Hexagonal architecture, `ts-rs`, and Tauri v2 + Vitest patterns.
- **Phase 6 (Modern UI & NSIS Release Pipeline):** Standard React 19 + Tailwind v4 + shadcn/ui + Zustand + `tauri-plugin-updater` + `tauri-apps/tauri-action@v1` workflows.

## Confidence Assessment

| Area | Confidence | Notes |
|------|------------|-------|
| Stack | **HIGH** | All crate/npm versions (`tauri 2.13.1`, `rust 1.101.0`, `windows 0.101.0`, `xcap 0.11.0`, `ocrs 0.14.0`, `react 19.3.1`, `tailwindcss 4.3.5`, etc.) and packaging footprints verified directly against live registries and official docs; minor empirical validation needed on `ocrs` accuracy for BSS fonts and Optimus DXGI fallback. |
| Features | **HIGH** | Core BSS mechanics, 17 fields/6 bee gates, 8-bear progression & cooldown rules, and Natro/Revolution/Fuzzy feature gaps cross-verified across BSS Wiki and competitor docs/issues. |
| Architecture | **HIGH** | Hexagonal ports-and-adapters DAG, RAII `SafeInputController`, data-driven quest synergy planner, and 4-tier offline testing pyramid are proven, well-understood patterns tailored cleanly to external desktop automation. |
| Pitfalls | **HIGH** | All 10 critical pitfalls are directly corroborated by Natro/Revolution/Fuzzy GitHub issues, Microsoft Win32/WGC/DPI docs, and Windows Defender/Hyperion safety constraints. |

**Overall confidence:** **HIGH**

### Gaps to Address

- **Real BSS Screenshot Fixture Corpus:** Offline vision/OCR development in Phase 2 depends on capturing an initial curated set of real BSS screenshots (1080p/1440p, 100%/125%/150% DPI, day/night, balloon-at-hive, disconnect modal, and scrolled 8-bear quest logs). Plan a quick capture checklist at the start of Phase 2.
- **`ocrs` Accuracy on Stylized BSS Fonts:** Pure-Rust `ocrs` (`0.14.0`) has not yet been benchmarked on BSS's outlined Comic/Highway-style quest font. Validate in Phase 2 on real fixtures; if accuracy falls short even after 2x–3x upscaling + contrast thresholding + fuzzy dictionary matching, swap or augment behind the `OcrEngine` trait (e.g., `Windows.Media.Ocr` fallback or quantized ONNX OCR).
- **Optimus Dual-GPU Laptop Capture Edge Cases:** Verify DXGI `xcap` → WGC automatic fallback behavior when Windows assigns the macro to iGPU and Roblox to dGPU during Phase 4 planning/testing.
- **Roblox Private Server `/share?code=` Links & Bare `F1`–`F3` Fullscreen Hotkeys:** Confirm exact URL normalization rules for modern Roblox share links during Phase 4, and document/test borderless-windowed vs exclusive-fullscreen behavior for bare `F1`–`F3` `RegisterHotKey` bindings.
- **Public Release Code Signing:** Unpackaged/unsigned NSIS installers can initially trigger Windows SmartScreen warnings until reputation builds; plan Microsoft WDSI submission and free open-source signing (e.g., SignPath.io) prior to public v1 announcement in Phase 6.

## Sources

### Primary (HIGH confidence)
- **Live Registries & Official Docs (`crates.io`, `npmjs.com`, `github.com/tauri-apps/tauri`, `github.com/microsoft/windows-rs`, `tauri.app`, `releases.rs`):** Verified all recommended versions, Tauri v2 plugin APIs (`global-shortcut`, `updater`, `single-instance`, `log`), `@tauri-apps/api/mocks`, `tauri-driver`, `windows` `0.101.0`, `xcap` `0.11.0`, `ocrs` `0.14.0` + `rten` `0.28` model sizes (~12.2 MB).
- **Microsoft Learn Win32 & Graphics Docs:** Verified `SendInput` (`KEYEVENTF_SCANCODE`, `KEYEVENTF_EXTENDEDKEY`, `MOUSEEVENTF_VIRTUALDESK`), `DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2`, `RegisterHotKey` vs `WH_KEYBOARD_LL`, UIPI integrity levels, WGC `IsBorderRequired` packaged-app restriction vs borderless DXGI Desktop Duplication, and WDSI False Positive Submission.
- **Bee Swarm Simulator Wiki (`bee-swarm-simulator.fandom.com`):** Verified 17 fields, 6 bee gates, and mechanics/cooldowns/quest chains for all 8 v1 bears (Black, Mother, Brown, Panda, Science, Polar, Bucko, Riley).
- **Natro Macro Open-Source Repo & Issue Corpus (`github.com/NatroTeam/NatroMacro`, `Paths-Patterns`):** Verified architectural split, Supreme Saturator drift limitation, 100% DPI/GUI offset complaints, balloon hive-detection failures, and Error 267/277/279 reconnect pitfalls.

### Secondary (MEDIUM confidence)
- **Revolution Macro & Fuzzy Macro Repos/Docs/Community Feedback (`github.com/nosyliam/revolution-macro`, `github.com/Fuzzy-Team/Fuzzy-Macro`):** Verified Python stacks, Quest V2 shared-field optimization, AI gather RAM trade-offs, Natro config import adoption, and common community troubleshooting reports.
- **Windows Defender & Roblox Hyperion Community Reports:** Cross-verified PyInstaller `--onefile` `_MEI*` heuristics, `SetWindowsHookEx` AV scoring, SignPath.io OSS signing, and Interception/memory-read anti-cheat boundaries.

### Tertiary (LOW confidence)
- None — all key stack, feature, architecture, and pitfall claims were cross-verified across primary or multiple corroborating sources; empirical gaps (`ocrs` BSS font accuracy, Optimus DXGI fallback) are explicitly flagged above for Phase-level validation.

---
*Research completed: 2026-12-30*
*Ready for roadmap: yes*
