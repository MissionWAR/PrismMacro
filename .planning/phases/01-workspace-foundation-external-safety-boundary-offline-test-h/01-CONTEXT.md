# Phase 1: Workspace Foundation, External Safety Boundary & Offline Test Harness - Context

**Gathered:** 2026-12-30
**Status:** Ready for planning

<domain>
## Phase Boundary

Establish the greenfield Hexagonal Cargo workspace and Tauri v2 desktop shell for **Prism Macro** where 100% external safety boundaries (`FOUND-01`), zero-stuck-key `SafeInputController` + 12-hour `VirtualClock` dry-run soak tests (`FOUND-02`), the v1 zero-overhead `GatherStrategy` plugin seam, and headless React/TypeScript UI + typed IPC contracts (`FOUND-04`) verify completely offline without launching Roblox.

Out of scope for Phase 1 (owned by later phases): live DXGI/WGC screen capture and real Win32 `SendInput` (Phase 5), vision/OCR detectors and screenshot fixtures (Phase 2), hive/field navigation and gathering patterns (Phases 3–4), 8-bear quest engine (Phase 6), full UI views/wizard/Mini-Mode/Natro importer (Phase 7), and NSIS installer/auto-updater packaging (Phase 8).

</domain>

<decisions>
## Implementation Decisions

### Workspace Naming & Layout
- **D-01:** Rename all workspace Rust crates to the `prism-*` prefix (`prism-protocol`, `prism-ports`, `prism-core`, `prism-vision`, `prism-plugins-api`, `prism-platform-win32`, `prism-sim-harness`), set the Tauri bundle identifier to `com.prismmacro.app`, and use `%APPDATA%/PrismMacro` for application data (superseding the `bss-*` working names in `.planning/research/`). — **Reversibility:** costly — Changing crate names, bundle ID, or AppData paths later touches every `Cargo.toml`, Rust import path, Tauri config, and user data directory across all phases.
- **D-02:** Use the standard Tauri v2 root repository layout: root `package.json`, `src/` (React/TypeScript frontend), `src-tauri/` (Tauri composition root), `crates/` (pure Rust workspace crates), `data/` (declarative game assets), and `tests/fixtures/` (offline test corpora). — **Reversibility:** costly — Relocating the frontend or Tauri host root later requires reconfiguring Vite, Tauri CLI, shadcn/ui, TypeScript paths, and CI workflows.
- **D-03:** Standardize on `pnpm` (`pnpm-lock.yaml` and root `packageManager` field) for frontend dependency management and scripts.
- **D-04:** Export `ts-rs` Rust-to-TypeScript DTO bindings into `src/types/generated/` and commit them to git so frontend development and Vitest run without requiring a Rust toolchain, backed by an automated drift check in tests/CI that fails when generated files diverge from Rust DTOs.

### External Safety Enforcement & CI
- **D-05:** Set up both local `cargo test` safety checks and `.github/workflows/ci.yml` in Phase 1 so every push and pull request enforces safety boundaries, Rust offline tests, and frontend Vitest suites from day one.
- **D-06:** Implement a 3-layer guardrail for the 100% external safety boundary (`FOUND-01`): (1) built-in `cargo test` inspecting `cargo metadata` and workspace source for banned APIs and architectural leaks, (2) workspace Clippy lints (`deny(clippy::unwrap_used)` plus disallowed raw sleeps/hooks), and (3) `deny.toml` (`cargo-deny`) enforced in CI for banned crates, licenses, and advisories.
- **D-07:** Run `.github/workflows/ci.yml` on a dual `ubuntu-latest` + `windows-latest` runner matrix: `ubuntu-latest` runs pure core/vision/sim/UI checks and `cargo-deny` (physically proving OS independence of pure crates), while `windows-latest` compiles and tests the full workspace including `prism-platform-win32` and `src-tauri`.
- **D-08:** Enforce three unified rules inside the automated boundary suite: (1) zero Win32 or Tauri UI dependencies in `prism-core`, `prism-vision`, `prism-ports`, `prism-protocol`, and `prism-plugins-api`; (2) zero memory-reading, DLL-injection, global-hook (`SetWindowsHookEx`/`WH_KEYBOARD_LL`), or kernel-driver crates/APIs anywhere in the repository (allowlisting approved external Win32 crates strictly to `prism-platform-win32`); and (3) zero ML/AI/OpenCV crates (`ort`, `opencv`, `candle`, `tch`) in default v1 builds.

### Offline Simulator & Dry-Run Surface
- **D-09:** Expose the offline simulator across three surfaces in Phase 1: (1) `prism-sim-harness` library for `cargo test`, (2) a thin `prism-sim` CLI binary that runs named scenarios and outputs inspectable JSON input timelines, and (3) a `--dry-run` launch flag on the Tauri desktop app so UI and E2E flows run cleanly without Roblox.
- **D-10:** Exercise a full chaos matrix in Phase 1's seeded 12-hour `VirtualClock` soak test through `SafeInputController`: inject mid-hold `Stop`, `Pause`/`Resume`, simulated Roblox window focus-loss, and caught panic unwinds, asserting zero stuck/held keys after every interruption.
- **D-11:** Verify `RecordingInputDriver` timelines via canonical `(virtual_ms, action)` JSON traces: short deterministic scenario traces are locked with `insta` golden snapshots, while the 12-hour soak test asserts structural invariants (0 stuck keys, bounded state counts, deterministic trace hash) and logs its PRNG seed on failure for exact reproduction.
- **D-12:** Ship versioned `GatherStrategy` and `VisionExtension` traits in `prism-plugins-api` (returning movement/action intents only, never owning `InputDriver` directly), plus a lightweight `StubGatherStrategy` wired into the Phase 1 engine and 12-hour soak test to prove zero ML/AI runtime allocations or dependencies in v1 lightweight mode.

### Phase 1 Desktop Shell & Config Storage
- **D-13:** Build a thin vertical-slice dark-mode desktop shell in Phase 1 containing the 7-section Prism Macro sidebar skeleton (`Dashboard`, `Gather`, `Quests`, `Recovery`, `Calibration`, `Logs`, `Settings`), working Start/Pause/Stop controls, live dry-run `EngineSnapshot` status display, and a capped live log stream — leaving full configuration forms, quest cards, Guided Setup Wizard, Mini-Mode overlay, and visual polish to Phase 7.
- **D-14:** Persist user configurations and profiles as TOML files under `%APPDATA%/PrismMacro/profiles/` using atomic temp-file-in-same-directory + rename writes, and automatically switch storage to a local `./portable/` folder whenever a `portable.flag` file is present next to the executable. — **Reversibility:** costly — Changing config storage precedence or file layout later requires profile migration logic for existing users.
- **D-15:** Standardize the Rust ↔ React IPC contract on structured `Result<T, IpcError>` (`code`, user-friendly `message`, optional `details`) exported via `ts-rs`, namespaced event channels (`prism://snapshot` throttled ≤10 Hz and `prism://log`), and a thin typed `src/lib/ipc.ts` wrapper tested headlessly via Vitest + `@tauri-apps/api/mocks` (`mockIPC(..., { shouldMockEvents: true })`). — **Reversibility:** costly — Changing the IPC error envelope or event channel naming later breaks frontend invoke/listen wrappers and mocked UI test suites across Phases 1–7.
- **D-16:** Initialize `shadcn/ui` with its Base UI primitive default for React 19 + Tailwind CSS v4.

### the agent's Discretion
- Exact Cargo workspace crate dependency versions (aligned with `.planning/research/STACK.md`), `clippy.toml` / `deny.toml` license allowlist tuning, internal module splits within each `prism-*` crate, Vitest `jsdom` WebCrypto shim details, and stub visual styling of the Phase 1 dark-mode sidebar skeleton.

</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### Project & Scope
- `.planning/PROJECT.md` — Prism Macro product identity, core value, 100% external safety constraint, and v1/v2 scope boundaries
- `.planning/REQUIREMENTS.md` — Formal v1 requirements (`FOUND-01`, `FOUND-02`, `FOUND-04` owned by Phase 1) and traceability matrix
- `.planning/ROADMAP.md` — Phase 1 goal, success criteria, and downstream milestone checkpoint strategy

### Architecture, Stack & Pitfalls
- `.planning/research/STACK.md` — Verified Rust, Tauri v2, React 19, Tailwind v4, shadcn/ui, `ts-rs`, `insta`, and Vitest versions and compatibility matrix
- `.planning/research/ARCHITECTURE.md` — Hexagonal 6-port contract (`ScreenCapture`, `InputDriver`, `WindowManager`, `Clock`, `HotkeyProvider`, `GameLauncher`), `SafeInputController` RAII pattern, `GatherStrategy` plugin seam, and 4-tier offline testing pyramid (note: crate prefixes updated from `bss-*` to `prism-*` per D-01)
- `.planning/research/PITFALLS.md` — Pitfalls #1, #2, #9, and #10 (scan-code/stuck-key safety, banned hook/memory/AV-trigger crates, offline test blind spots)
- `.planning/research/SUMMARY.md` — Cross-cutting synthesis of stack, architecture, and risk mitigations

</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets
- Greenfield repository — no Rust crates or React/TypeScript source files exist yet (only `.planning/`, `.agents/skills/`, `GEMINI.md`, `README.md`, and `skills-lock.json`).
- Project-local frontend/UI skills available in `.agents/skills/` (`shadcn`, `frontend-design`, `vercel-react-best-practices`, `web-design-guidelines`).

### Established Patterns
- Strict Hexagonal (Ports-and-Adapters) workspace isolation documented in `.planning/research/ARCHITECTURE.md`: pure domain crates (`prism-core`, `prism-vision`, `prism-ports`, `prism-protocol`, `prism-plugins-api`) never depend on Win32 or Tauri UI crates.
- Single-writer input safety via `SafeInputController` (held-key ledger + `Clock::sleep_interruptible` + `Drop` release-all).
- Backend as single source of truth streaming immutable throttled `EngineSnapshot` and log events to the React/Zustand UI.

### Integration Points
- Phase 1 creates the foundational Cargo workspace, Tauri composition root (`src-tauri/`), typed IPC bridge (`src/lib/ipc.ts` + `src/types/generated/`), and offline simulator (`prism-sim-harness` + `prism-sim` CLI) that Phases 2–8 plug into directly.

</code_context>

<specifics>
## Specific Ideas

- Use `prism-*` naming consistently across crates, app ID (`com.prismmacro.app`), event namespaces (`prism://snapshot`, `prism://log`), and `%APPDATA%/PrismMacro/profiles/` rather than carrying over the early `bss-*` working names from research docs.
- Keep the Phase 1 desktop shell visibly representative of Prism Macro's final 7-section sidebar architecture while strictly deferring rich forms, quest cards, setup wizard, and polish to Phase 7.
- Support `portable.flag` next to the executable so power users and clean test runs can run Prism Macro self-contained without mutating `%APPDATA%`.

</specifics>

<deferred>
## Deferred Ideas

None — discussion stayed within Phase 1 scope.

</deferred>

---

*Phase: 01-workspace-foundation-external-safety-boundary-offline-test-harness*
*Context gathered: 2026-12-30*
