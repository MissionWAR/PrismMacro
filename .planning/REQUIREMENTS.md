# Requirements: Prism Macro

**Defined:** 2026-12-30
**Core Value:** Reliable, zero-setup Windows automation for *Bee Swarm Simulator* — combining a rock-solid core farming/recovery loop and full core bear quest automation inside a modern UI that players can leave running unattended without constant babysitting.

## v1 Requirements

Requirements for initial release. Each maps to roadmap phases.

### Foundation, Safety & Offline Testability

- [x] **FOUND-01**: Application runs 100% externally using Windows screen capture and standard OS input without reading Roblox memory, injecting DLLs, or installing kernel drivers
- [x] **FOUND-02**: Developer and CI can run automated offline unit, state-machine, and 12-hour virtual-clock dry-run tests with zero stuck keys without launching Roblox
- [ ] **FOUND-03**: Developer and CI can verify vision and OCR detectors automatically against versioned multi-DPI and day/night BSS screenshot fixtures
- [x] **FOUND-04**: Developer and CI can verify desktop UI views and IPC commands headlessly using mocked backend state

### DPI-Aware Vision & OCR

- [ ] **VISN-01**: Application captures the Roblox client area reliably across 100%, 125%, and 150% Windows DPI scaling and common resolutions (1080p, 1440p, 4K, windowed) without forcing 100% OS scaling
- [ ] **VISN-02**: Vision pipeline detects HUD anchors, backpack pollen fill percentage, hive claim/conversion prompts, hive balloons, active Haste stacks, character death, and Roblox disconnect modals under day and night lighting
- [ ] **VISN-03**: Bundled offline OCR scrolls and stitches the full BSS Quest Log (8+ active quests) into structured bear names, objective descriptions, and current/target progress counts without requiring Windows OS language packs

### Core Farming & Navigation

- [ ] **CORE-01**: Macro automatically detects or claims an available hive slot (1–6) and normalizes character spawn, Classic camera zoom/angle, and HUD hygiene (closing interfering chat/leaderboard overlays)
- [ ] **CORE-02**: Macro navigates from any hive slot (1–6) to all 17 BSS fields across all 6 bee gates using Cannon+Glider routes or early-game ground-walk fallbacks based on user settings
- [ ] **CORE-03**: Macro dynamically scales movement key-hold durations using configured base movespeed and live detected Haste buff stacks
- [ ] **CORE-04**: Macro places the configured sprinkler (Basic through Supreme Saturator) and gathers pollen using selectable geometric patterns (`Squares`, `Snake`, `CornerXSnake`, `Stationary`, `e_lol`-style) with continuous tool swing
- [ ] **CORE-05**: Macro compensates for in-field drift using Supreme Saturator re-centering (endgame) or periodic wall/corner alignment (early/mid-game without Saturator)
- [ ] **CORE-06**: Macro stops gathering at the configured bag-full threshold or max timer, returns to hive via `Walk`, `Whirligig`, or `Reset`, and converts pollen plus active hive balloons before resuming

### Overnight Reliability & Windows Input Safety

- [ ] **RELY-01**: User can start, pause/resume, and stop the macro instantly via global Windows hotkeys (default `F1`/`F2`/`F3`, rebindable) that release all held keys within 50 ms
- [ ] **RELY-02**: Input layer sends hardware scan-code keyboard/mouse events (using `,`/`.` camera snaps) and halts immediately whenever Roblox loses foreground focus so inputs never leak into other windows
- [ ] **RELY-03**: Macro detects stuck navigation, missed landmarks, and unexpected character deaths, escalating through bounded unstuck and character-reset recovery without infinite loops
- [ ] **RELY-04**: Macro detects Roblox disconnects (Error 267/277/279, idle kick, crash, or updater restart), relaunches via configured Private Server link or public game URI, re-claims a hive, and resumes automation

### 8-Bear Modular Quest Engine

- [ ] **QUST-01**: User can enable or disable automation individually for all 8 v1 bears (Black Bear, Mother Bear, Brown Bear, Panda Bear, Science Bear, Polar Bear, Gifted Bucko Bee, Gifted Riley Bee) with unlocked bee-gate and Translator settings
- [ ] **QUST-02**: Macro navigates to each enabled bear's NPC location, advances multi-page quest dialogs closed-loop until acceptance or turn-in completes, and persists Brown Bear's 1-hour cooldown across runs
- [ ] **QUST-03**: Multi-quest synergy scheduler prioritizes fields and mob patrols that advance multiple active bear quests simultaneously
- [ ] **QUST-04**: Quest engine executes field/color/general pollen, respawn-timer-aware field mob patrols (Ladybugs, Rhino Beetles, Spiders, Mantis, Scorpions, Werewolf), ability token sweeps, capped hotbar Gumdrops for Goo, and Blue/Red/Mountain Top Field Boosters
- [ ] **QUST-05**: Quest engine enforces a strict 3-tier safety policy — completing all automatable sub-tasks first, never touching scarce/destructive items (Royal Jelly, Star Treats), and cleanly quarantining manual or unsupported tasks (Discover Bee Types, Badges, Blender, Bee Feeding, Ant Challenge, unrecognized Bloom tasks) with a `Needs Player Action` UI badge while continuing other bears

### Modern Desktop UI & Onboarding

- [ ] **UIUX-01**: User navigates a modern dark-mode sidebar desktop UI (Dashboard, Gather, Quests, Recovery/Safety, Calibration, Logs, Settings) showing live macro state, active quest progress cards, session stats, and filterable logs
- [ ] **UIUX-02**: First-time users complete a Guided Setup Wizard (hive slot, movespeed, sprinkler, unlocked bee gates, Translators, private server URL) and a 1-click Live Preflight Check with plain-English fix guidance before starting
- [ ] **UIUX-03**: User can toggle a compact, always-on-top Mini-Mode status overlay showing live state and Start/Pause/Stop controls without obscuring Roblox
- [ ] **UIUX-04**: User can save and switch configuration profiles, import core settings from an existing Natro Macro config, and export a 1-click anonymized Diagnostic Snapshot (logs + UI capture) for GitHub bug reports

### Packaging & Distribution

- [ ] **DIST-01**: End users can install and launch the macro on Windows 10/11 via a standalone NSIS `.exe` installer with zero external runtime setup (no Python, AutoHotkey, or OS OCR language-pack installs)
- [ ] **DIST-02**: Application checks GitHub Releases for signed updates and lets users update in-app via the built-in updater

## v2 Requirements

Deferred to future releases. Tracked cleanly without bloating v1.

### Quest Extensions

- **QUST-V2-01**: Automated Ant Challenge module (claiming free Ant Pass + survival/dodge pattern for Panda Bear's 15 Ant Quests and Riley Bee Fire Ants)
- **QUST-V2-02**: Opt-in guarded Hive Bee-Feeding primitive with spend caps (basic Treats and Fruits for Mother Bear, Science Bear, Bucko, and Riley)
- **QUST-V2-03**: Remaining permanent & seasonal bears (Spirit Bear, Onett, Dapper Bear, Robo Bear, Gummy Bear, Beesmas NPCs)
- **QUST-V2-04**: Dedicated Winter Bloom / Petal field routing and Bloom Shaker support

### Opt-In AI & Endgame Modules

- **AIGT-V2-01**: Opt-in local AI/CV smart gathering & token chasing plugin (`ort` DirectML behind `GatherStrategy` plugin seam)
- **FARM-V2-01**: Planters management (nectar tracking, auto-plant, harvest timers, wax optimization)
- **FARM-V2-02**: Endgame bosses & server hopping (Vicious Bee, Mondo Chick, Coconut Crab, Stump Snail, Tunnel Bear, Stick Bug)
- **FARM-V2-03**: Puffshrooms & Sticker Seeker automation
- **NOTF-V2-01**: Discord webhook status reports, hourly honey charts, and remote control commands
- **PLAT-V2-01**: macOS / Linux platform adapters

## Out of Scope

Explicitly excluded to protect account safety, performance, and reliability.

| Feature | Reason |
|---------|--------|
| Roblox memory reading, DLL injection, or exploit hooks | Direct Roblox ToS violation and Hyperion anti-cheat ban risk; macro remains 100% external |
| Unattended spending of Royal Jelly, Star Treats, or scarce items | Risks overwriting Mythic/Event/Gifted bees or draining player resources; always requires player action |
| Background / minimized Roblox input injection | Roblox ignores unfocused synthetic input; workarounds are fragile or unsafe — foreground Windows session / RDP is required |
| Forcing Windows-wide 100% display scaling | Major Natro usability complaint; native Per-Monitor DPI v2 support is mandatory instead |
| Closed-source / paywalled "Pro" tiers | Project is 100% open-source and free for wide BSS community adoption |

## Traceability

Which phases cover which requirements. Updated during roadmap creation.

| Requirement | Phase | Status |
|-------------|-------|--------|
| FOUND-01 | Phase 1 | Complete |
| FOUND-02 | Phase 1 | Complete |
| FOUND-03 | Phase 2 | Pending |
| FOUND-04 | Phase 1 | Complete |
| VISN-01 | Phase 5 | Pending |
| VISN-02 | Phase 2 | Pending |
| VISN-03 | Phase 2 | Pending |
| CORE-01 | Phase 3 | Pending |
| CORE-02 | Phase 3 | Pending |
| CORE-03 | Phase 3 | Pending |
| CORE-04 | Phase 4 | Pending |
| CORE-05 | Phase 4 | Pending |
| CORE-06 | Phase 4 | Pending |
| RELY-01 | Phase 5 | Pending |
| RELY-02 | Phase 5 | Pending |
| RELY-03 | Phase 5 | Pending |
| RELY-04 | Phase 5 | Pending |
| QUST-01 | Phase 6 | Pending |
| QUST-02 | Phase 6 | Pending |
| QUST-03 | Phase 6 | Pending |
| QUST-04 | Phase 6 | Pending |
| QUST-05 | Phase 6 | Pending |
| UIUX-01 | Phase 7 | Pending |
| UIUX-02 | Phase 7 | Pending |
| UIUX-03 | Phase 7 | Pending |
| UIUX-04 | Phase 7 | Pending |
| DIST-01 | Phase 8 | Pending |
| DIST-02 | Phase 8 | Pending |

**Coverage:**
- v1 requirements: 28 total
- Mapped to phases: 28
- Unmapped: 0 ✓

---
*Requirements defined: 2026-12-30*
*Last updated: 2026-12-30 after roadmap creation*
