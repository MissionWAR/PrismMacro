# Roadmap: Prism Macro

## Overview

Prism Macro delivers an open-source, 100% external Windows desktop automation app for Roblox *Bee Swarm Simulator* built on a Hexagonal Rust + Tauri v2 + React/TypeScript architecture. Following a bottom-up vertical-slice DAG, Phases 1–4 prove safety boundaries, multi-DPI/day-night vision and bundled offline OCR, 17-field navigation, and the full 12-hour gather-convert loop entirely offline before Phase 5 wires the thin Win32 adapter and runs **Live Roblox Milestone Checkpoint 1**. Phases 6–8 then layer the data-driven 8-bear quest synergy engine, the modern dark-mode desktop UI and onboarding wizard, and the standalone NSIS installer with signed GitHub Releases auto-updates, culminating in **Live Roblox & Clean VM Milestone Checkpoint 2**.

## Phases

**Phase Numbering:**
- Integer phases (1, 2, 3): Planned milestone work
- Decimal phases (2.1, 2.2): Urgent insertions (marked with INSERTED)

Decimal phases appear between their surrounding integers in numeric order.

- [x] **Phase 1: Workspace Foundation, External Safety Boundary & Offline Test Harness** - Hexagonal Cargo workspace, 100% external safety CI checks, `SafeInputController` + 12-hour virtual-clock dry-run harness, and headless UI `mockIPC` shell (completed 2026-12-31)
- [ ] **Phase 2: DPI-Aware Vision Pipeline, HUD Detectors & Offline Quest OCR** - Pure-Rust `ViewportMapper`, day/night HUD & disconnect detectors, bundled `ocrs` scrolling Quest Log stitcher, and versioned multi-DPI fixture suite
- [ ] **Phase 3: Hive Claiming, 17-Field Navigation & Movespeed/Haste Engine** - Hive slots 1–6 claim/normalization, Cannon+Glider & ground-walk routes to all 17 fields across 6 bee gates, and dynamic movespeed/Haste scaling
- [ ] **Phase 4: Gathering Patterns, Drift Compensation & Hive Conversion Loop** - Sprinkler placement, 5 geometric patterns via `GatherStrategy` seam, Saturator + wall/corner drift compensation, hive return, and balloon conversion loop
- [ ] **Phase 5: Win32 Platform Adapter, Global Hotkeys & Overnight Recovery** - Per-Monitor DPI v2 client capture, hardware scan-code input & focus guard, `<50ms` global hotkeys, stuck/death recovery, auto-reconnect, and **Milestone Checkpoint 1 (Live Roblox)**
- [ ] **Phase 6: 8-Bear Modular Quest Engine & Synergy Scheduler** - Data-driven 8-bear quest automation, NPC routing & closed-loop dialogs, multi-quest synergy planner, mob/goo/booster executors, and 3-tier destructive-item quarantine
- [ ] **Phase 7: Modern Desktop UI, Guided Onboarding & Diagnostics** - Dark-mode sidebar dashboard, Guided Setup Wizard + 1-click Live Preflight Check, always-on-top Mini-Mode overlay, profiles, Natro config importer, and anonymized diagnostic export
- [ ] **Phase 8: Standalone Windows Installer, Signed Auto-Updater & Release Verification** - Zero-setup NSIS `.exe` installer, signed GitHub Releases in-app updater, and **Milestone Checkpoint 2 (Live Roblox & Clean VM)**

## Phase Details

### Phase 1: Workspace Foundation, External Safety Boundary & Offline Test Harness
**Goal**: Establish a strictly isolated Hexagonal Cargo workspace and Tauri v2 desktop shell where external-only safety boundaries, zero-stuck-key input control, 12-hour virtual-clock dry-runs, and headless UI/IPC contracts verify completely offline without launching Roblox.
**Mode:** mvp
**Depends on**: Nothing (first phase)
**Requirements**: FOUND-01, FOUND-02, FOUND-04
**Success Criteria** (what must be TRUE):
  1. Automated workspace boundary checks verify `bss-core` and `bss-vision` compile with zero Win32 or UI imports and block any memory-reading, DLL-injection, global-hook, or kernel-driver crates/APIs across the repository
  2. Running `cargo test` executes offline unit tests, state-machine transitions, and a 12-hour `VirtualClock` dry-run soak test through `SafeInputController` with zero stuck keys across normal stops, pauses, and simulated panics
  3. Running the frontend test suite renders desktop shell views and verifies typed IPC commands and event streams headlessly via `mockIPC` without launching the native backend or Roblox
  4. The `GatherStrategy` plugin trait boundary compiles cleanly with zero ML/AI runtime allocations or binaries in v1 lightweight mode
**Plans:** 10/10 plans complete

Plans:
**Wave 1**
- [x] 01-01-PLAN.md — Establish Hexagonal Cargo workspace spine, safety guardrail configs (`clippy.toml`, `deny.toml`), pure port/vision/plugin/Win32-stub crates & Walking Skeleton contract (`01-SKELETON.md`)
- [x] 01-02-PLAN.md — Initialize `pnpm`, Vite 8, React 19, Tailwind v4 dark OKLCH theme, `shadcn/ui` Base UI primitives & Vitest `jsdom`/`mockIPC` harness

**Wave 2** *(blocked on Wave 1 completion)*
- [x] 01-03-PLAN.md — Implement `prism-protocol` shared IPC DTOs, `ts-rs` TypeScript export (`src/types/generated/`) & CRLF-normalized drift guard

**Wave 3** *(blocked on Wave 2 completion)*
- [x] 01-04-PLAN.md — Implement `prism-core` RAII `SafeInputController` (LIFO held-key ledger + `Drop` cleanup) & Lifecycle/Gameplay `EngineRunner` wired to `StubGatherStrategy`
- [x] 01-05-PLAN.md — Implement typed frontend IPC wrapper (`src/lib/ipc.ts`), Zustand snapshot & 500-entry FIFO log ring-buffer store (`macroStore.ts`) & `mockIPC` contract tests

**Wave 4** *(blocked on Wave 3 completion)*
- [x] 01-06-PLAN.md — Implement `prism-core` atomic TOML `ConfigStore` with `%APPDATA%/PrismMacro/profiles/`, `portable.flag` override & path-traversal profile-name guard
- [x] 01-07-PLAN.md — Build dark-mode 7-section desktop shell (`App.tsx`, sidebar, transport controls, live snapshot, capped log stream, error/deferred states) & headless Vitest UI suite

**Wave 5** *(blocked on Wave 4 completion)*
- [x] 01-08-PLAN.md — Build `prism-sim-harness` fault-injecting `VirtualClock`, `RecordingInputDriver`, `prism-sim` CLI, `insta` golden trace snapshots & seeded 12-hour chaos soak test

**Wave 6** *(blocked on Wave 5 completion)*
- [x] 01-09-PLAN.md — Wire Tauri v2 desktop composition root (`src-tauri/`, `com.prismmacro.app`, `--dry-run`, `<= 10 Hz` `prism://snapshot` & `prism://log`, `Result<T, IpcError>` commands)

**Wave 7** *(blocked on Wave 6 completion)*
- [x] 01-10-PLAN.md — Implement Layer 1 `cargo_metadata`/source safety boundary suite (`safety_boundaries.rs`) & dual-OS GitHub Actions CI (`.github/workflows/ci.yml`) with full-workspace verification

### Phase 2: DPI-Aware Vision Pipeline, HUD Detectors & Offline Quest OCR
**Goal**: Extract reliable structured gameplay state and complete 8+ quest logs from BSS frames across resolutions, Windows DPI scales, and day/night lighting using pure-Rust vision and bundled offline OCR verified against versioned screenshot fixtures.
**Mode:** mvp
**Depends on**: Phase 1
**Requirements**: FOUND-03, VISN-02, VISN-03
**Success Criteria** (what must be TRUE):
  1. Running `cargo test` verifies all vision and OCR detectors automatically against versioned multi-DPI (100%/125%/150%) and day/night BSS screenshot fixtures, including synthetic brightness and jitter perturbations
  2. Vision detectors accurately classify HUD anchor bounds, backpack pollen fill percentage, hive claim/conversion prompts, active hive balloons, Haste stacks, character death, and Roblox disconnect modals under both day and night lighting
  3. Bundled pure-Rust offline OCR scrolls, stitches, and normalizes an 8+ active-quest BSS Quest Log into structured bear names, objective descriptions, and current/target progress counts with zero Windows OS language-pack dependencies
**Plans**: 9/11 plans executed
- [x] 02-01-PLAN.md
- [x] 02-02-PLAN.md
- [x] 02-03-PLAN.md
- [x] 02-04-PLAN.md
- [x] 02-05-PLAN.md
- [x] 02-06-PLAN.md
- [x] 02-07-PLAN.md
- [x] 02-08-PLAN.md
- [x] 02-09-PLAN.md
- [ ] 02-10-PLAN.md
- [ ] 02-11-PLAN.md

### Phase 3: Hive Claiming, 17-Field Navigation & Movespeed/Haste Engine
**Goal**: Claim or detect any hive slot, normalize spawn/camera/HUD state, and reliably route from any hive slot (1–6) to all 17 BSS fields across all 6 bee gates while dynamically compensating for configured base movespeed and live Haste buff stacks.
**Mode:** mvp
**Depends on**: Phase 2
**Requirements**: CORE-01, CORE-02, CORE-03
**Success Criteria** (what must be TRUE):
  1. Starting from an unclaimed or already-claimed hive, the macro detects or claims hive slots 1–6, normalizes character spawn and Classic camera zoom/angle, and closes interfering chat or leaderboard HUD overlays
  2. Declarative navigation routes travel from any hive slot (1–6) to all 17 BSS fields across all 6 bee gates, automatically selecting Cannon+Glider trajectories or early-game ground-walk fallbacks based on user settings
  3. Movement key-hold durations dynamically rescale using configured base movespeed and live detected Haste buff stacks (1×–10×), keeping offline simulated arrivals inside target field bounds under randomized Haste spikes
**Plans**: TBD

### Phase 4: Gathering Patterns, Drift Compensation & Hive Conversion Loop
**Goal**: Run a complete, unattended pollen-gathering and honey-conversion cycle with sprinkler placement, selectable patterns, dual-tier drift compensation, and configurable hive return verified over a 12-hour offline virtual-clock soak.
**Mode:** mvp
**Depends on**: Phase 3
**Requirements**: CORE-04, CORE-05, CORE-06
**Success Criteria** (what must be TRUE):
  1. Upon field arrival, the macro places the configured sprinkler (Basic through Supreme Saturator) and gathers pollen with continuous tool swing using any of the 5 selectable geometric patterns (`Squares`, `Snake`, `CornerXSnake`, `Stationary`, `e_lol`-style) behind the `GatherStrategy` seam
  2. Endgame setups using Supreme Saturator re-centering and early/mid-game setups without Saturator using periodic wall/corner alignment both stay within field bounds across extended simulated gathering with Haste variance
  3. Reaching the configured bag-full threshold or max gather timer stops gathering, returns to the hive via `Walk`, `Whirligig`, or `Reset`, converts backpack pollen plus active hive balloons, and cleanly resumes gathering
  4. A 12-hour virtual-clock dry-run soak test completes continuous gather-return-convert cycles in `bss-sim-harness` with zero stuck keys and bounded deterministic state transitions
**Plans**: TBD

### Phase 5: Win32 Platform Adapter, Global Hotkeys & Overnight Recovery
**Goal**: Execute the core farming loop safely against live Windows Roblox across DPI scales and resolutions with hardware scan-code input, focus protection, `<50ms` global hotkeys, bounded stuck/death recovery, and unattended disconnect auto-reconnect.
**Mode:** mvp
**Depends on**: Phase 4
**Requirements**: VISN-01, RELY-01, RELY-02, RELY-03, RELY-04
**Success Criteria** (what must be TRUE):
  1. The macro captures the Roblox client area reliably across 100%, 125%, and 150% Windows DPI scaling and 1080p/1440p/4K/windowed layouts (DXGI primary with WGC/`BitBlt` fallback) without forcing 100% OS display scaling
  2. Global Windows hotkeys (default `F1` Start / `F2` Pause-Resume / `F3` Stop, rebindable) respond immediately from inside Roblox and release every held key within 50 ms
  3. Input delivery uses hardware scan codes and `,`/`.` camera snaps, halting immediately whenever Roblox loses foreground focus so inputs never leak into other desktop windows
  4. Stuck navigation, missed landmarks, and unexpected character deaths escalate cleanly through bounded unstuck and character-reset recovery without infinite loops
  5. Roblox disconnects (Error 267/277/279, idle kick, crash, or updater restart) trigger automatic relaunch via Private Server link or public game URI, hive re-claim, and automation resumption — validated in **Milestone Checkpoint 1 (Live Roblox)**
**Plans**: TBD

### Phase 6: 8-Bear Modular Quest Engine & Synergy Scheduler
**Goal**: Automate quest progression across all 8 core v1 bears through a declarative synergy engine that shares fields and mob patrols while strictly enforcing a 3-tier safety policy that protects scarce items and quarantines manual tasks without stalling other bears.
**Mode:** mvp
**Depends on**: Phase 5
**Requirements**: QUST-01, QUST-02, QUST-03, QUST-04, QUST-05
**Success Criteria** (what must be TRUE):
  1. Users can independently enable or disable automation for all 8 v1 bears (Black Bear, Mother Bear, Brown Bear, Panda Bear, Science Bear, Polar Bear, Gifted Bucko Bee, Gifted Riley Bee) while respecting unlocked bee-gate and Translator settings
  2. The macro navigates to each enabled bear's NPC location, advances multi-page quest dialogs closed-loop until acceptance or turn-in completes, and persists Brown Bear's 1-hour cooldown across restarts
  3. The multi-quest synergy scheduler prioritizes fields and mob patrols that advance multiple active bear quests simultaneously in offline multi-bear simulations
  4. Quest executors automate field/color/general pollen, respawn-timer-aware mob patrols (Ladybugs, Rhino Beetles, Spiders, Mantis, Scorpions, Werewolf), ability token sweeps, capped hotbar Gumdrops for Goo, and Blue/Red/Mountain Top Field Boosters
  5. The 3-tier safety policy completes all automatable sub-tasks first, never spends scarce/destructive items (Royal Jelly, Star Treats), and quarantines manual or unsupported tasks (Discover Bee Types, Badges, Blender, Bee Feeding, Ant Challenge, unrecognized Bloom tasks) with a `Needs Player Action` badge while continuing other enabled bears
**Plans**: TBD

### Phase 7: Modern Desktop UI, Guided Onboarding & Diagnostics
**Goal**: Give non-technical BSS players a clean, modern dark-mode desktop interface with guided onboarding, live preflight validation, a compact always-on-top overlay, profile and Natro config management, and 1-click diagnostic export.
**Mode:** mvp
**Depends on**: Phase 6
**Requirements**: UIUX-01, UIUX-02, UIUX-03, UIUX-04
**Success Criteria** (what must be TRUE):
  1. Users navigate a modern dark-mode sidebar UI (Dashboard, Gather, Quests, Recovery/Safety, Calibration, Logs, Settings) displaying live macro state, active quest progress cards with `Needs Player Action` badges, session stats, and filterable live logs
  2. First-time users complete a Guided Setup Wizard (hive slot, movespeed, sprinkler, unlocked bee gates, Translators, private server URL) and run a 1-click Live Preflight Check with plain-English fix guidance before starting
  3. Users can toggle a compact, always-on-top Mini-Mode status overlay showing live state and Start/Pause/Stop controls without obscuring Roblox
  4. Users can save and switch configuration profiles, import core settings from an existing Natro Macro config, and export a 1-click anonymized Diagnostic Snapshot (logs + UI capture) for GitHub bug reports
**Plans**: TBD
**UI hint**: yes

### Phase 8: Standalone Windows Installer, Signed Auto-Updater & Release Verification
**Goal**: Ship a zero-setup Windows 10/11 NSIS installer with signed GitHub Releases in-app updates, validated end-to-end on live Roblox and a clean Windows environment.
**Mode:** mvp
**Depends on**: Phase 7
**Requirements**: DIST-01, DIST-02
**Success Criteria** (what must be TRUE):
  1. End users can install and launch the macro on a clean Windows 10/11 system from a standalone NSIS `.exe` installer with zero external runtime setup (no Python, AutoHotkey, or OS OCR language packs required)
  2. The application checks GitHub Releases for signed updates and lets users download and apply updates cleanly in-app via the built-in updater
  3. **Milestone Checkpoint 2 (Live Roblox & Clean VM)** validates an unattended overnight soak, multi-bear live quest turn-in spot-checks, and clean-VM install/launch under Windows Defender and a non-English Windows locale
**Plans**: TBD

## Live Roblox Verification Strategy

To avoid manual Roblox testing after every phase, automated offline suites (`cargo test`, multi-DPI/day-night fixture corpora, 12-hour `VirtualClock` dry-runs, multi-bear quest simulations, and Vitest `mockIPC` / `--dry-run` E2E tests) verify Phases 1–4 and 6–7 completely offline. Live Roblox checks are batched into two structured Milestone Checkpoints:
- **Milestone Checkpoint 1 (End of Phase 5):** Real Win32 capture at 100%/125%/150% DPI, scan-code movement & `,`/`.` camera snaps, `<50ms` `F3` stop, 15-min Haste gather/drift (with & without Saturator), balloon conversion, and Error 277 reconnect.
- **Milestone Checkpoint 2 (End of Phase 8):** Standalone NSIS `.exe` clean-VM install & signed updater check, multi-bear live quest turn-in spot-checks, and unattended overnight soak test.

## Progress

**Execution Order:**
Phases execute in numeric order: 1 → 2 → 3 → 4 → 5 → 6 → 7 → 8

| Phase | Plans Complete | Status | Completed |
|-------|----------------|--------|-----------|
| 1. Workspace Foundation, External Safety Boundary & Offline Test Harness | 10/10 | Complete    | 2026-12-31 |
| 2. DPI-Aware Vision Pipeline, HUD Detectors & Offline Quest OCR | 9/11 | In Progress | - |
| 3. Hive Claiming, 17-Field Navigation & Movespeed/Haste Engine | 0/TBD | Not started | - |
| 4. Gathering Patterns, Drift Compensation & Hive Conversion Loop | 0/TBD | Not started | - |
| 5. Win32 Platform Adapter, Global Hotkeys & Overnight Recovery | 0/TBD | Not started | - |
| 6. 8-Bear Modular Quest Engine & Synergy Scheduler | 0/TBD | Not started | - |
| 7. Modern Desktop UI, Guided Onboarding & Diagnostics | 0/TBD | Not started | - |
| 8. Standalone Windows Installer, Signed Auto-Updater & Release Verification | 0/TBD | Not started | - |
