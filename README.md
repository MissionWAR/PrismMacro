# Prism Macro

An open-source, standalone Windows desktop macro for Roblox *Bee Swarm Simulator* — built with **Rust + Tauri v2 + React / TypeScript** as a modern, lightweight, 100% external rival to Natro Macro, Revolution Macro, and Fuzzy Macro.

> **Status:** Early development (v1 planning complete — see [ROADMAP.md](.planning/ROADMAP.md)).

## Highlights (Planned for v1)

- **100% External & Account-Safe:** Uses only Windows screen capture, bundled offline OCR, and standard Win32 hardware scan-code input — zero Roblox memory reading, DLL injection, or kernel drivers.
- **Zero-Setup Windows App:** Standalone NSIS `.exe` installer (~20 MB) with built-in signed GitHub Releases auto-updates — no AutoHotkey, Python, or OS OCR language-pack setup required.
- **Native Multi-DPI Support:** Works cleanly across 100%, 125%, and 150% Windows display scaling and 1080p/1440p/4K resolutions without forcing 100% scaling.
- **Rock-Solid Core Loop & Overnight Recovery:** Hive slot detection/claiming (1–6), all 17 field paths (Cannon+Glider + early-game ground walk), live Haste compensation, Saturator & non-Saturator wall/corner drift comp, bag-full & balloon conversion, instant `<50ms` global hotkeys, and Private Server auto-reconnect.
- **8-Bear Modular Quest Engine:** Automates **Black Bear** (75-quest chain + repeatables), **Mother Bear**, **Brown Bear** (1h cooldown tracking), **Panda Bear**, **Science Bear** (31 quests + Translator awareness), **Polar Bear**, **Gifted Bucko Bee**, and **Gifted Riley Bee** with multi-quest shared-field synergy and strict safety guardrails that never touch scarce/destructive items.
- **Modern Dark-Mode UI & Offline-Tested Core:** Clean sidebar dashboard, Guided Setup Wizard, 1-click Live Preflight Check, compact Mini-Mode overlay, Natro config importer, and an architecture built for automated offline testing and future opt-in v2 AI/vision modules.

## Roadmap

Development is organized into 8 vertical-slice phases tracked in [.planning/ROADMAP.md](.planning/ROADMAP.md) and mirrored to GitHub Issues & Milestones.
