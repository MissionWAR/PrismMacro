# Prism Macro

## What This Is

An open-source, standalone Windows desktop macro for Roblox *Bee Swarm Simulator* built as a modern, feature-rich rival to Natro Macro, Revolution Macro, and Fuzzy Macro. Aimed at wide public adoption by non-technical players, it pairs a clean modern UI and reliable overnight core loop with an extensible bear quest automation engine and an architecture designed for optional AI/vision modules and automated offline testing.

## Core Value

Reliable, zero-setup Windows automation for *Bee Swarm Simulator* — combining a rock-solid core farming/recovery loop and full core bear quest automation inside a modern UI that players can leave running unattended without constant babysitting.

## Requirements

### Validated

- ✓ 100% external safety boundary enforced across all 3 guardrail layers (workspace `safety_boundaries` test suite, strict Clippy lints, `deny.toml` + dual-OS CI) — Phase 1
- ✓ Clean separation of core decision logic (`prism-core`), pure port traits (`prism-ports`), vision (`prism-vision`), shared IPC DTOs (`prism-protocol` + `ts-rs`), Win32 stub (`prism-platform-win32`), offline 12-hour virtual-clock simulator (`prism-sim-harness`), and headless Vitest `mockIPC` UI shell (`src-tauri` + `src/`) — Phase 1
- ✓ Extensible `GatherStrategy` and `VisionExtension` plugin trait boundary (`prism-plugins-api`) with zero ML/AI runtime allocations or binaries in v1 lightweight mode — Phase 1

### Active

- [ ] Standalone Windows desktop app (`.exe` / installer) requiring zero developer setup for end users
- [ ] Modern, clean, approachable desktop UI (clear navigation, easy configuration, live status/logs, replacing dated macro UIs)
- [ ] Reliable core gameplay loop: hive claiming/detection, field navigation & gathering patterns, bag-full detection, hive return & honey conversion, character reset
- [ ] Overnight reliability: global hotkeys (Start / Pause / Stop), automatic stuck/drift detection and recovery, and auto-reconnect on disconnect (including private server / game rejoin links)
- [ ] Modular bear quest automation engine supporting 8 core progression & repeatable bears in v1: Black Bear, Mother Bear, Brown Bear, Panda Bear, Science Bear, Polar Bear, Bucko Bee, and Riley Bee
- [ ] Public GitHub repository setup and project sync (`PrismMacro`)

### Out of Scope

- Roblox memory reading, DLL injection, or exploits — violates Roblox Terms of Service and triggers anti-cheat bans; macro must remain 100% external (screen reading + standard Windows inputs only)
- macOS / Linux support in v1 — Windows Roblox desktop client is the primary target for wide adoption; cross-platform deferred to v2+
- Optional AI/computer-vision token chasing & smart gathering in v1 — architected as an opt-in module for v2+ so v1 stays fast, lightweight, and rock-solid
- Remaining permanent & event bears in v1 (Spirit Bear, Onett, Dapper Bear, Robo Bear, Beesmas NPCs) — deferred to v2+ on top of the modular v1 quest engine
- Special events & endgame farming modules in v1 (Puffshrooms, Planters, Bosses like Vicious/Mondo/Coco Crab, Sticker Seeker, Robo Bear Challenge, Boosting) — deferred to v2+
- Discord webhook reporting in v1 — deferred to v2+

## Context

- **Motivation:** The user currently runs Natro Macro, which works for basic farming and limited repeatable quests (Bucko, Riley, Polar), but has a dated UI, lacks full NPC quest automation (e.g., Black Bear), and lacks modern opt-in AI/vision capabilities advertised by newer alternatives like Revolution Macro and Fuzzy Macro.
- **Target audience:** Public open-source *Bee Swarm Simulator* community on Windows — non-programmers expecting an easy download-and-run experience that rivals or surpasses Natro, Revolution, and Fuzzy.
- **Testing reality:** The user does not want to manually test in Roblox after every single phase or wave. The architecture must maximize automated offline verification (unit/integration tests, UI tests, recorded BSS screenshot fixture tests for OCR/vision, and a dry-run simulator) and batch live Roblox verification to milestone checkpoints.
- **GitHub & branding:** Open-source public GitHub repository under the name **Prism Macro** (`PrismMacro`), with GSD `projects-sync` mirroring roadmap phases to GitHub Issues and Milestones.

## Constraints

- **Safety / Compliance:** 100% external automation only (screen capture, pixel/OCR/CV analysis, standard Windows keyboard/mouse input) — zero memory reading, process hooks, or exploits to stay safe with Roblox anti-cheat.
- **Distribution:** Must package as a standalone Windows desktop app (`.exe` / installer) with zero runtime setup required by end users.
- **Performance Modularity:** Heavy features (such as future local AI/vision models) must be optional toggles so users on modest hardware can run lightweight mode smoothly.
- **Testability:** Core logic, quest state machines, vision parsers, input drivers, and UI must be cleanly decoupled behind testable interfaces so automated GSD verification covers the vast majority of changes offline.
- **Platform:** Windows 10/11 running the standard Roblox desktop client; should handle common display resolutions and Windows DPI scaling gracefully.

## Key Decisions

| Decision | Rationale | Outcome |
|----------|-----------|---------|
| 100% external screen-reading + Windows input architecture | Keeps player accounts safe from Roblox anti-cheat / TOS bans (same boundary as Natro/Revolution/Fuzzy) | ✓ Good |
| Standalone Windows desktop app (`.exe` / installer) for v1 | Aimed at wide public adoption by non-programmers who expect zero-setup installation | — Pending |
| v1 scope: reliable core loop + 8 bears (Black, Mother, Brown, Panda, Science, Polar, Bucko, Riley) + hotkeys/recovery/auto-reconnect | Delivers immediate reason to switch off Natro while keeping v1 focused and shippable | — Pending |
| Defer AI/vision gathering, Discord webhooks, Puffshrooms, planters, bosses, and Spirit/Onett/Dapper Bear to v2+ | Keeps v1 lightweight and achievable while designing clean module seams up front | — Pending |
| Decouple logic, vision, input, and UI for automated offline testing | Eliminates manual Roblox testing after every wave; reserves live Roblox checks for milestone checkpoints | ✓ Good |
| Brand project as **Prism Macro** | Sleek, vision/optics-inspired identity with zero BSS macro collisions on GitHub | ✓ Good |
| Canonical `prism-*` 8-crate Hexagonal workspace (`prism-ports`, `prism-vision`, `prism-plugins-api`, `prism-protocol`, `prism-core`, `prism-platform-win32`, `prism-sim-harness`, `prism-app`) with Tauri v2 + React 19 + Tailwind v4 dark shell | Enforces compile-time OS isolation, `ts-rs` zero-drift IPC typing, RAII zero-stuck-key `SafeInputController`, and 12-hour offline soak determinism | ✓ Good |

## Evolution

This document evolves at phase transitions and milestone boundaries.

**After each phase transition** (via `/gsd-transition`):
1. Requirements invalidated? → Move to Out of Scope with reason
2. Requirements validated? → Move to Validated with phase reference
3. New requirements emerged? → Add to Active
4. Decisions to log? → Add to Key Decisions
5. "What This Is" still accurate? → Update if drifted

**After each milestone** (via `/gsd-complete-milestone`):
1. Full review of all sections
2. Core Value check — still the right priority?
3. Audit Out of Scope — reasons still valid?
4. Update Context with current state

---
*Last updated: 2026-12-31 after Phase 1*
