# Walking Skeleton — Prism Macro

**Phase:** 1
**Generated:** 2026-12-30

## Capability Proven End-to-End

> A developer or player can launch Prism Macro's dark-mode desktop shell in `--dry-run` mode (or run `prism-sim` / `cargo test`), click Start/Pause/Stop to drive a deterministic `StubGatherStrategy` cycle through `SafeInputController` and `VirtualClock`, observe live `<= 10 Hz` `prism://snapshot` and `prism://log` updates, persist TOML profiles atomically, and verify 100% external safety boundaries completely offline without launching Roblox.

## Architectural Decisions

| Decision | Choice | Rationale |
|---|---|---|
| Desktop Host & Runtime | Tauri v2 (`tauri 2.13.1`, bundle ID `com.prismmacro.app`, `asInvoker` standard user integrity) + Rust Edition 2024 (`rustc 1.88+`) | Delivers a ~18–22 MB standalone Windows `.exe`/NSIS installer with ~30–60 MB idle RAM via native WebView2, zero GC pauses for precision BSS walk patterns, and built-in GitHub Releases auto-updating (`D-01`). |
| Backend Architecture | 7-crate Hexagonal (Ports-and-Adapters) Cargo workspace (`prism-protocol`, `prism-ports`, `prism-plugins-api`, `prism-vision`, `prism-core`, `prism-platform-win32`, `prism-sim-harness`) | Compile-time isolation guarantees pure core, vision, protocol, port, and plugin crates never import Win32 or Tauri UI APIs, proving OS independence on `ubuntu-latest` CI (`D-01`, `D-07`, `D-08`). |
| External Safety Boundary | 3-layer guardrail: (1) `cargo_metadata` + source-scanner test, (2) workspace Clippy (`unwrap_used = "deny"`, `std::thread::sleep` disallowed via `clippy.toml`), (3) `deny.toml` v2 (`wrappers = ["prism-platform-win32"]`, banned hook/memory/injection/driver/ML crates) | Mechanically enforces 100% external screen-reading + standard Windows input compliance (`FOUND-01`) locally and on every CI push/PR (`D-05`, `D-06`, `D-08`). |
| Input Safety & Plugin Seam | Single-writer RAII `SafeInputController` (LIFO held-key ledger + `Clock::sleep_interruptible` + `Drop` release-all) consuming bounded data intents from versioned `GatherStrategy` / `VisionExtension` traits (`PLUGIN_API_VERSION = 1`) | Eliminates stuck keys across Stop/Pause/FocusLost/panics (`FOUND-02`, `D-10`) and isolates future v2 opt-in AI/CV plugins with zero ML runtime overhead in v1 lightweight mode (`D-12`). |
| Frontend & IPC Contract | React 19 + TypeScript + Vite 8 + Tailwind CSS v4 (dark OKLCH theme) + `shadcn/ui` (Base UI default) managed via `pnpm`; `ts-rs` DTOs committed to `src/types/generated/` with drift check; `Result<T, IpcError>` commands + `prism://snapshot` (`<= 10 Hz`) & `prism://log` events through `src/lib/ipc.ts` | Keeps frontend and Rust DTOs compile-time synchronized, prevents `bigint` JSON IPC mismatches (`TS_RS_LARGE_INT = "number"`), caps overnight log memory (500-entry FIFO ring buffer), and enables fast headless Vitest `mockIPC` testing (`D-03`, `D-04`, `D-13`, `D-15`, `D-16`). |
| Data & Config Layer | Human-readable TOML profiles in `%APPDATA%/PrismMacro/profiles/` written atomically via `tempfile::NamedTempFile::new_in` + `sync_all` + `persist`, overridden to `./portable/profiles/` when `portable.flag` exists next to the executable | Windows-safe atomic replacement (`MoveFileExW`), easy player backup/sharing, strict profile-name validation (`^[A-Za-z0-9_-]{1,64}$`), and clean self-contained portable/test runs (`D-01`, `D-14`). |
| Offline Testing & Verification | 3-surface simulator (`prism-sim-harness` lib, `prism-sim` CLI, Tauri `--dry-run`), `insta` golden JSON traces, seeded `ChaCha8Rng` 12-hour `VirtualClock` chaos soak, Vitest + `@tauri-apps/api/mocks`, dual-OS CI (`ubuntu-latest` + `windows-latest`) | Verifies safety boundaries, stuck-key freedom, state machines, and desktop UI headlessly in seconds across Phases 1–4 and 6–7, batching live Roblox checks to Milestone Checkpoints 1 & 2 (`D-05`, `D-07`, `D-09`, `D-10`, `D-11`). |
| Deployment Target | Standalone Windows 10/11 NSIS `.exe` installer (`tauri-action` + `tauri-plugin-updater` signed GitHub Releases, wired in Phase 8) | Zero runtime prerequisites for non-technical BSS players (no Python, AutoHotkey, or OS OCR language packs). |
| Directory Layout | Standard Tauri v2 root layout: root `Cargo.toml` + `package.json`, `crates/prism-*`, `src-tauri/`, `src/`, `data/`, `tests/fixtures/` (`D-02`) | Cleanly separates pure Rust crates, Tauri composition root, React desktop shell, declarative BSS assets, and offline verification corpora. |

## Stack Touched in Phase 1

- [ ] Project scaffold — Cargo workspace, `clippy.toml`, `deny.toml`, `.cargo/config.toml`, `pnpm` + Vite 8 + React 19 + Tailwind v4 + `shadcn/ui` Base UI + Vitest `jsdom`/`mockIPC` + dual-OS `.github/workflows/ci.yml` (`01-01`, `01-02`, `01-10`)
- [ ] Core domain & ports — 6 Hexagonal port traits, `SafeInputController` RAII ledger, `EngineRunner` FSM, `StubVisionPipeline`, `StubGatherStrategy`, and `Win32AdapterStub` (`01-01`, `01-04`)
- [ ] Typed IPC & serialization — `prism-protocol` `ts-rs` DTOs in `src/types/generated/` with CRLF-normalized drift test, `Result<T, IpcError>` commands, `prism://snapshot` (`<= 10 Hz`) & `prism://log` channels, and `src/lib/ipc.ts` + Zustand store (`01-03`, `01-05`, `01-09`)
- [ ] Persistence — atomic TOML `ConfigStore` read AND write under `%APPDATA%/PrismMacro/profiles/` with `portable.flag` override (`01-06`, `01-09`)
- [ ] Interactive UI — 7-section dark-mode sidebar shell wired to Start/Pause/Resume/Stop IPC commands, live `EngineSnapshot` display, and 500-entry capped log stream (`01-07`, `01-09`)
- [ ] Local full-stack & headless execution — `cargo test --workspace`, `pnpm test --run`, `cargo run -p prism-sim-harness --bin prism-sim -- --scenario quick-gather`, and `pnpm tauri dev -- --dry-run` (`01-08`, `01-09`, `01-10`)

## Out of Scope (Deferred to Later Slices)

- Real DXGI Desktop Duplication / WGC / `BitBlt` screen capture, Per-Monitor DPI v2 client mapping, hardware scan-code `SendInput`, focus guard, `<50ms` global hotkeys (`F1`/`F2`/`F3`), and disconnect auto-reconnect (Phase 5)
- Vision detectors (HUD anchors, backpack pollen, hive prompts, balloons, Haste stacks, death, disconnects), bundled `ocrs` offline scrolling Quest Log stitcher, and multi-DPI screenshot fixture suite (Phase 2)
- Hive slot 1–6 detection/claiming, camera/HUD normalization, 17-field Cannon+Glider/ground-walk navigation, and movespeed/Haste timing scaling (Phase 3)
- Sprinkler placement, 5 geometric gathering patterns behind `GatherStrategy`, Saturator + wall/corner drift compensation, and hive/balloon conversion loop (Phase 4)
- 8-bear declarative quest engine, NPC routing/dialog automation, multi-quest synergy scheduler, mob/goo/booster executors, and 3-tier scarce-item quarantine policy (Phase 6)
- Full configuration forms, active bear quest progress cards, Guided Setup Wizard, 1-click Live Preflight Check, always-on-top Mini-Mode overlay, Natro config importer, and Diagnostic Snapshot export (Phase 7)
- Standalone NSIS `.exe` packaging, signed GitHub Releases auto-updater (`tauri-plugin-updater`), and clean-VM release verification (Phase 8)
- Optional v2 local ONNX/DirectML AI token-chasing plugin (`ort`) behind `GatherStrategy` (v2+)

## Subsequent Slice Plan

Each later phase adds one vertical slice on top of this skeleton without altering its architectural decisions:

- **Phase 2:** Pure-Rust `ViewportMapper`, day/night HUD & disconnect detectors, bundled `ocrs` scrolling Quest Log stitcher, and multi-DPI screenshot fixture suite inside `prism-vision`
- **Phase 3:** Hive claiming (slots 1–6), spawn/camera/HUD normalization, declarative 17-field navigation across 6 bee gates, and dynamic movespeed/Haste duration scaling inside `prism-core` + `data/`
- **Phase 4:** Sprinkler placement, 5 geometric gathering patterns behind `GatherStrategy`, dual-tier drift compensation, hive return (`Walk`/`Whirligig`/`Reset`), and balloon conversion verified by 12-hour `VirtualClock` soak
- **Phase 5:** Real Win32 Per-Monitor DPI v2 capture, hardware scan-code `SendInput` + focus guard, `<50ms` global hotkeys, bounded stuck/death recovery, disconnect auto-reconnect inside `prism-platform-win32` + **Milestone Checkpoint 1 (Live Roblox)**
- **Phase 6:** Declarative 8-bear quest automation, closed-loop NPC dialogs, multi-quest synergy planner, mob/goo/booster executors, and 3-tier destructive-item quarantine inside `prism-core` + `data/bears/`
- **Phase 7:** Full dark-mode dashboard views, Guided Setup Wizard + Live Preflight Check, compact always-on-top Mini-Mode overlay, profile & Natro config importer, and 1-click anonymized Diagnostic Snapshot export inside `src/` + `src-tauri/`
- **Phase 8:** Standalone Windows 10/11 NSIS `.exe` installer, signed GitHub Releases in-app auto-updater, and **Milestone Checkpoint 2 (Live Roblox & Clean VM)**
