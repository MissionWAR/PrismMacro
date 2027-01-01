# Phase 1: Workspace Foundation, External Safety Boundary & Offline Test Harness - Research

**Researched:** 2026-12-30
**Domain:** Hexagonal Rust Cargo Workspace + Tauri v2 Desktop Shell + External Automation Safety Guardrails + Deterministic Offline Testing (VirtualClock / `insta` / Vitest `mockIPC`)
**Confidence:** HIGH

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions

#### Workspace Naming & Layout
- **D-01:** Rename all workspace Rust crates to the `prism-*` prefix (`prism-protocol`, `prism-ports`, `prism-core`, `prism-vision`, `prism-plugins-api`, `prism-platform-win32`, `prism-sim-harness`), set the Tauri bundle identifier to `com.prismmacro.app`, and use `%APPDATA%/PrismMacro` for application data (superseding the `bss-*` working names in `.planning/research/`). — **Reversibility:** costly — Changing crate names, bundle ID, or AppData paths later touches every `Cargo.toml`, Rust import path, Tauri config, and user data directory across all phases.
- **D-02:** Use the standard Tauri v2 root repository layout: root `package.json`, `src/` (React/TypeScript frontend), `src-tauri/` (Tauri composition root), `crates/` (pure Rust workspace crates), `data/` (declarative game assets), and `tests/fixtures/` (offline test corpora). — **Reversibility:** costly — Relocating the frontend or Tauri host root later requires reconfiguring Vite, Tauri CLI, shadcn/ui, TypeScript paths, and CI workflows.
- **D-03:** Standardize on `pnpm` (`pnpm-lock.yaml` and root `packageManager` field) for frontend dependency management and scripts.
- **D-04:** Export `ts-rs` Rust-to-TypeScript DTO bindings into `src/types/generated/` and commit them to git so frontend development and Vitest run without requiring a Rust toolchain, backed by an automated drift check in tests/CI that fails when generated files diverge from Rust DTOs.

#### External Safety Enforcement & CI
- **D-05:** Set up both local `cargo test` safety checks and `.github/workflows/ci.yml` in Phase 1 so every push and pull request enforces safety boundaries, Rust offline tests, and frontend Vitest suites from day one.
- **D-06:** Implement a 3-layer guardrail for the 100% external safety boundary (`FOUND-01`): (1) built-in `cargo test` inspecting `cargo metadata` and workspace source for banned APIs and architectural leaks, (2) workspace Clippy lints (`deny(clippy::unwrap_used)` plus disallowed raw sleeps/hooks), and (3) `deny.toml` (`cargo-deny`) enforced in CI for banned crates, licenses, and advisories.
- **D-07:** Run `.github/workflows/ci.yml` on a dual `ubuntu-latest` + `windows-latest` runner matrix: `ubuntu-latest` runs pure core/vision/sim/UI checks and `cargo-deny` (physically proving OS independence of pure crates), while `windows-latest` compiles and tests the full workspace including `prism-platform-win32` and `src-tauri`.
- **D-08:** Enforce three unified rules inside the automated boundary suite: (1) zero Win32 or Tauri UI dependencies in `prism-core`, `prism-vision`, `prism-ports`, `prism-protocol`, and `prism-plugins-api`; (2) zero memory-reading, DLL-injection, global-hook (`SetWindowsHookEx`/`WH_KEYBOARD_LL`), or kernel-driver crates/APIs anywhere in the repository (allowlisting approved external Win32 crates strictly to `prism-platform-win32`); and (3) zero ML/AI/OpenCV crates (`ort`, `opencv`, `candle`, `tch`) in default v1 builds.

#### Offline Simulator & Dry-Run Surface
- **D-09:** Expose the offline simulator across three surfaces in Phase 1: (1) `prism-sim-harness` library for `cargo test`, (2) a thin `prism-sim` CLI binary that runs named scenarios and outputs inspectable JSON input timelines, and (3) a `--dry-run` launch flag on the Tauri desktop app so UI and E2E flows run cleanly without Roblox.
- **D-10:** Exercise a full chaos matrix in Phase 1's seeded 12-hour `VirtualClock` soak test through `SafeInputController`: inject mid-hold `Stop`, `Pause`/`Resume`, simulated Roblox window focus-loss, and caught panic unwinds, asserting zero stuck/held keys after every interruption.
- **D-11:** Verify `RecordingInputDriver` timelines via canonical `(virtual_ms, action)` JSON traces: short deterministic scenario traces are locked with `insta` golden snapshots, while the 12-hour soak test asserts structural invariants (0 stuck keys, bounded state counts, deterministic trace hash) and logs its PRNG seed on failure for exact reproduction.
- **D-12:** Ship versioned `GatherStrategy` and `VisionExtension` traits in `prism-plugins-api` (returning movement/action intents only, never owning `InputDriver` directly), plus a lightweight `StubGatherStrategy` wired into the Phase 1 engine and 12-hour soak test to prove zero ML/AI runtime allocations or dependencies in v1 lightweight mode.

#### Phase 1 Desktop Shell & Config Storage
- **D-13:** Build a thin vertical-slice dark-mode desktop shell in Phase 1 containing the 7-section Prism Macro sidebar skeleton (`Dashboard`, `Gather`, `Quests`, `Recovery`, `Calibration`, `Logs`, `Settings`), working Start/Pause/Stop controls, live dry-run `EngineSnapshot` status display, and a capped live log stream — leaving full configuration forms, quest cards, Guided Setup Wizard, Mini-Mode overlay, and visual polish to Phase 7.
- **D-14:** Persist user configurations and profiles as TOML files under `%APPDATA%/PrismMacro/profiles/` using atomic temp-file-in-same-directory + rename writes, and automatically switch storage to a local `./portable/` folder whenever a `portable.flag` file is present next to the executable. — **Reversibility:** costly — Changing config storage precedence or file layout later requires profile migration logic for existing users.
- **D-15:** Standardize the Rust ↔ React IPC contract on structured `Result<T, IpcError>` (`code`, user-friendly `message`, optional `details`) exported via `ts-rs`, namespaced event channels (`prism://snapshot` throttled ≤10 Hz and `prism://log`), and a thin typed `src/lib/ipc.ts` wrapper tested headlessly via Vitest + `@tauri-apps/api/mocks` (`mockIPC(..., { shouldMockEvents: true })`). — **Reversibility:** costly — Changing the IPC error envelope or event channel naming later breaks frontend invoke/listen wrappers and mocked UI test suites across Phases 1–7.
- **D-16:** Initialize `shadcn/ui` with its Base UI primitive default for React 19 + Tailwind CSS v4.

### the agent's Discretion
- Exact Cargo workspace crate dependency versions (aligned with `.planning/research/STACK.md`), `clippy.toml` / `deny.toml` license allowlist tuning, internal module splits within each `prism-*` crate, Vitest `jsdom` WebCrypto shim details, and stub visual styling of the Phase 1 dark-mode sidebar skeleton.

### Deferred Ideas (OUT OF SCOPE)
None — discussion stayed within Phase 1 scope.
</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| FOUND-01 | Application runs 100% externally using Windows screen capture and standard OS input without reading Roblox memory, injecting DLLs, or installing kernel drivers | 3-layer guardrail: (1) `cargo_metadata` + workspace source scanner test in `prism-sim-harness`, (2) root `[workspace.lints.clippy]` + `clippy.toml` (`unwrap_used = "deny"`, `disallowed_methods = "deny"` banning `std::thread::sleep`), (3) `deny.toml` v2 with `wrappers = ["prism-platform-win32"]` + `EmbarkStudios/cargo-deny-action@v2` in dual-OS CI |
| FOUND-02 | Developer and CI can run automated offline unit, state-machine, and 12-hour virtual-clock dry-run tests with zero stuck keys without launching Roblox | Hexagonal 6-port traits (`prism-ports`), RAII `SafeInputController` with LIFO held-key ledger + `Drop` cleanup, deterministic fault-injecting `VirtualClock`, shared-handle `RecordingInputDriver` (`Arc<Mutex<...>>` for post-panic inspection), `insta` JSON golden snapshots for short scenarios, seeded `ChaCha8Rng` 12-hour chaos soak test + `prism-sim` CLI + `StubGatherStrategy` plugin seam |
| FOUND-04 | Developer and CI can verify desktop UI views and IPC commands headlessly using mocked backend state | `ts-rs` v12 DTO generation to `src/types/generated/` with `TS_RS_LARGE_INT = "number"` and CRLF-normalized drift test, thin typed `src/lib/ipc.ts` wrapper (`Result<T, IpcError>`, `prism://snapshot`, `prism://log`), Zustand snapshot + capped log ring-buffer store, Vitest + `jsdom` + WebCrypto `getRandomValues` shim + `@tauri-apps/api/mocks` (`mockIPC(..., { shouldMockEvents: true })`) |
</phase_requirements>

## Project Constraints (from GEMINI.md & Project Skills)

- **Safety / Compliance (`GEMINI.md`):** 100% external automation only (screen capture, pixel/OCR/CV analysis, standard Windows keyboard/mouse input) — zero memory reading, process hooks (`SetWindowsHookEx`/`WH_KEYBOARD_LL`), DLL injection, or kernel drivers. Never run elevated (`asInvoker` manifest).
- **Performance Modularity (`GEMINI.md`):** Heavy features (local AI/vision models) must remain optional toggles; v1 lightweight builds compile with zero ML/AI/OpenCV runtime dependencies or allocations.
- **Testability (`GEMINI.md`):** Core logic, state machines, vision, input drivers, and UI must be decoupled behind testable interfaces so automated offline verification runs without Roblox.
- **TDD Mode (`.planning/config.json`):** `workflow.tdd_mode: true` — write failing tests first (red → green → refactor) across boundary tests, `SafeInputController` chaos tests, config storage tests, and Vitest `mockIPC` UI tests.
- **shadcn/ui Base UI Rules (`.agents/skills/shadcn/SKILL.md` & `rules/base-vs-radix.md`):**
  - Use `pnpm dlx shadcn@latest` (matching `pnpm` per D-03).
  - Use Base UI `render={<Button />}` composition (never Radix `asChild`), and pass `nativeButton={false}` when rendering non-button elements.
  - Icons inside `Button` use `data-icon="inline-start"` / `data-icon="inline-end"` with no manual `size-4`/`w-4 h-4` classes.
  - Use `flex`/`flex-col` + `gap-*` (never `space-x-*`/`space-y-*`), `size-*` for square dimensions, `cn()` for conditional classes, semantic color tokens (`bg-background`, `text-muted-foreground`, `Badge` variants — never raw colors or manual `dark:` overrides), and full `Card`/`Separator`/`ScrollArea`/`Badge`/`Button` composition.
- **React Performance Practices (`.agents/skills/vercel-react-best-practices/SKILL.md`):** Direct imports over deep barrel re-exports where avoidable; keep store selectors narrow so ≤10 Hz `EngineSnapshot` updates do not re-render unrelated sidebar/static views.
- **Windows Tooling Guardrail (`user_global`):** Set explicit timeouts on long-running Windows `pwsh` commands (e.g., `cargo test`, `pnpm test`) during execution.

## Summary

Phase 1 establishes the entire structural spine of **Prism Macro** as a greenfield, MVP walking-skeleton repository. Every architectural boundary that protects Prism Macro across Phases 2–8 is created and mechanically enforced now: a 7-crate Hexagonal Cargo workspace (`prism-protocol`, `prism-ports`, `prism-plugins-api`, `prism-vision`, `prism-core`, `prism-platform-win32`, `prism-sim-harness`) plus the Tauri v2 composition root (`src-tauri/`) and React 19 / TypeScript / Tailwind CSS v4 / shadcn/ui (Base UI) desktop shell (`src/`). All decisions on naming (`prism-*`, `com.prismmacro.app`, `%APPDATA%/PrismMacro`), `pnpm`, 3-layer external safety enforcement, dual-OS CI (`ubuntu-latest` + `windows-latest`), 3-surface offline simulator (`prism-sim-harness` lib, `prism-sim` CLI, Tauri `--dry-run`), atomic TOML profile persistence with `portable.flag`, and structured `Result<T, IpcError>` / `prism://snapshot` / `prism://log` IPC are locked in `01-CONTEXT.md`.

Technical research surfaced several concrete gotchas that the planner must bake into Phase 1 tasks so execution succeeds on the first pass: (1) Layer 1 dependency-graph boundary tests must distinguish **direct** Win32 crate bans from **transitive** `windows-sys` shims pulled by `tokio`/`tempfile` on Windows targets, while banning UI/automation/hook/memory/ML crates transitively everywhere; (2) `ts-rs` v12 maps Rust `u64`/`i64` to TypeScript `bigint` by default unless `TS_RS_LARGE_INT = "number"` is set in `.cargo/config.toml` (otherwise Tauri JSON IPC runtime `number` values mismatch TS types), and Windows CRLF checkouts must be normalized in the `ts-rs` drift check; (3) `tauri::generate_context!()` fails to compile in `src-tauri/` if placeholder icon files in `src-tauri/icons/` or `../dist` do not exist on disk; (4) `tauri-plugin-single-instance` must be bypassed when `--dry-run` is passed so automated runs do not collide with a live instance; and (5) `@tauri-apps/api/mocks` requires a `window.crypto.getRandomValues` shim in Vitest `jsdom`, supports `emit`/`listen` (not `emitTo`) via `mockIPC(..., { shouldMockEvents: true })`, and requires `clearMocks()` in `afterEach`.

**Primary recommendation:** Build bottom-up in strict DAG waves — (1) Cargo workspace + `prism-protocol`/`prism-ports`/`prism-plugins-api` + 3-layer safety guardrails (`clippy.toml`, `deny.toml`, boundary test), (2) `SafeInputController` + `prism-core` FSM/config storage + `prism-vision` stub + `prism-sim-harness` (fault-injecting `VirtualClock`, `insta` traces, 12-hour chaos soak, `prism-sim` CLI), (3) `ts-rs` generation + `src-tauri` (`--dry-run`, `prism://snapshot`/`prism://log`) + `prism-platform-win32` stub, and (4) `pnpm` React 19 / Tailwind v4 / shadcn/ui (Base UI) 7-section dark shell + `src/lib/ipc.ts` + Vitest `mockIPC` suite + `.github/workflows/ci.yml`.

## Architectural Responsibility Map

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|-------------|----------------|-----------|
| Desktop UI Shell, Sidebar Navigation & Log Viewer | Browser / Client (`src/` React 19 + Zustand) | — | Pure reactive rendering of immutable `EngineSnapshot` and capped log ring buffer; never owns timers, Win32 APIs, or gameplay state. |
| Typed IPC Bridge, Lifecycle Supervisor & App Wiring | Frontend Server / Desktop Host (`src-tauri/`) | Shared Protocol (`crates/prism-protocol`) | Owns Tauri commands (`Result<T, IpcError>`), `prism://snapshot` (≤10 Hz) / `prism://log` emission, `--dry-run` adapter selection, and single-instance lock. |
| Core Automation FSM, `SafeInputController` & Config Store | API / Backend Domain (`crates/prism-core`) | Hexagonal Ports (`crates/prism-ports`) | Pure OS-agnostic state transitions, RAII held-key ledger, atomic TOML profile persistence, and plugin dispatch; compiles identically on Linux & Windows. |
| Plugin / Opt-In AI Extension Boundary | Plugin API (`crates/prism-plugins-api`) | Core Domain (`crates/prism-core`) | Versioned `GatherStrategy` and `VisionExtension` traits emit bounded intents only and never touch `InputDriver`; v1 ships `StubGatherStrategy` with zero ML deps. |
| Vision & OCR Domain Boundary (Phase 1 stub) | Perception Domain (`crates/prism-vision`) | Hexagonal Ports (`crates/prism-ports`) | Pure OS-agnostic perception crate; Phase 1 locks compile-time isolation and minimal `GameFacts` types before Phase 2 detectors/OCR land. |
| Windows OS Integration (Phase 1 stub) | Platform Adapter (`crates/prism-platform-win32`) | — | Sole workspace crate permitted to depend on approved external Win32 crates (`windows`, later `xcap`/`windows-capture`) under `#[cfg(windows)]`. |
| Deterministic Offline Simulator & Safety Verification | Test & Sim Harness (`crates/prism-sim-harness`) | CI Pipeline (`.github/workflows/ci.yml`) | Provides `VirtualClock`, `RecordingInputDriver`, `ScriptedWorldSim`, `prism-sim` CLI, 12-hour chaos soak, and `cargo_metadata` boundary enforcement. |
| Profile & Config Persistence | Database / Storage (`%APPDATA%/PrismMacro/profiles/` or `./portable/profiles/`) | Core Domain (`crates/prism-core`) | Human-readable TOML profiles written atomically via temp-file-in-same-dir + rename (`tempfile::NamedTempFile::persist`) with `portable.flag` override. |

## Standard Stack

### Core
| Library | Version | Purpose | Why Standard | Provenance |
|---------|---------|---------|--------------|------------|
| **Rust (Edition 2024)** | `1.100.1` local / `1.101.0` latest (MSRV `1.88+`) | Workspace backend, pure domain crates, offline sim | Single native binary, zero GC pauses, compile-time crate boundary enforcement | `[VERIFIED: local rustc 1.100.1]` / `[CITED: .planning/research/STACK.md]` |
| **Tauri v2 (`tauri` / `tauri-build`)** | `2.13.1` / `2.8.1` | Desktop application shell, IPC bridge, WebView2 host | Native Windows WebView2 footprint (~30–60 MB RAM), capability-based permissions, official Rust/JS ecosystem | `[CITED: .planning/research/STACK.md]` / `[CITED: context7 /tauri-apps/tauri-docs]` |
| **React / React DOM** | `19.3.1` | Desktop GUI component framework | Dominant ecosystem for dense dashboards; ref-as-prop support required by latest shadcn/ui | `[CITED: .planning/research/STACK.md]` |
| **TypeScript** | `7.1.2` | Strictly typed frontend logic & IPC contracts | Compile-time alignment with `ts-rs`-generated Rust DTOs | `[CITED: .planning/research/STACK.md]` |
| **Vite + `@vitejs/plugin-react`** | `8.4.6` / `6.4.0` | Frontend bundler & dev server | Fast HMR and seamless `@tailwindcss/vite` + Vitest integration | `[CITED: .planning/research/STACK.md]` / `[CITED: npmjs.com via search_web]` |
| **Tailwind CSS v4 + `@tailwindcss/vite`** | `4.3.5` | Utility-first styling (`@import "tailwindcss";`) | CSS-first `@theme` tokens; zero `tailwind.config.js` boilerplate | `[CITED: .planning/research/STACK.md]` / `[CITED: context7 /websites/ui_shadcn]` |
| **shadcn/ui (Base UI default)** | CLI `@latest` (`@base-ui/react` `1.10.0`) | Copy-owned accessible UI components | Locked by D-16; Tailwind v4 + React 19 native; uses Base UI `render` prop | `[CITED: .agents/skills/shadcn/SKILL.md]` / `[CITED: npmjs.com via search_web]` |
| **Microsoft `windows` crate** *(win32 adapter only)* | `0.101.0` (MSRV `1.85.0`) | Official Win32 Rust bindings (scoped strictly to `prism-platform-win32`) | Microsoft-maintained safe/direct Win32 bindings; compiles cleanly on local `rustc 1.100.1` | `[CITED: .planning/research/STACK.md]` / `[CITED: crates.io via search_web]` |

### Supporting

#### Rust Workspace Crates (Phase 1)
| Library | Version | Purpose | When to Use | Provenance |
|---------|---------|---------|-------------|------------|
| **`serde` / `serde_json` / `toml`** | `1.0.230` / `1.0.157` / `1.2.3` | DTO serialization, canonical JSON traces, TOML profiles | `prism-protocol`, `prism-core`, `prism-sim-harness`, `src-tauri` | `[CITED: .planning/research/STACK.md]` |
| **`thiserror`** | `2.0.27` | Typed domain & IPC error enums | All `prism-*` crates | `[CITED: .planning/research/STACK.md]` |
| **`ts-rs`** | `12.0.1` (`features = ["serde-compat"]`) | Rust → TypeScript DTO generation into `src/types/generated/` | `prism-protocol` + drift check test | `[CITED: context7 /aleph-alpha/ts-rs]` / `[CITED: .planning/research/STACK.md]` |
| **`tracing` / `tracing-subscriber` / `tracing-appender`** | `0.1.45` / `0.3.24` / `0.2.5` | Structured logging & rotating disk logs | `prism-core`, `prism-sim-harness`, `src-tauri` | `[CITED: .planning/research/STACK.md]` |
| **`tokio` / `tokio-util`** | `1.55.0` / `0.7.20` | Async supervisor runtime & `CancellationToken` (if async host needed) | `src-tauri` (keep `prism-core`/`prism-ports` sync/lightweight with `AtomicU8`/`Condvar` `RunSignal` so core has minimal deps!) | `[CITED: .planning/research/STACK.md]` / `[CITED: crates.io via search_web]` |
| **`tempfile`** | `3.27.0` | Atomic temp-file-in-same-directory + `persist()` rename (Windows `MOVEFILE_REPLACE_EXISTING` safe) | `prism-core` config store + isolated unit tests | `[CITED: crates.io via search_web]` |
| **`clap`** | `4.6.10` (`features = ["derive"]`) | CLI argument parsing for `prism-sim` binary | `prism-sim-harness` (`prism-sim` bin) | `[CITED: crates.io via search_web]` |
| **`rand` / `rand_chacha`** | `0.10.5` / `0.10.1` | Deterministic seeded PRNG (`ChaCha8Rng`) for 12-hour chaos soak | `prism-sim-harness` | `[CITED: docs.rs & crates.io via search_web]` |
| **`sha2`** | `0.11.3` | Deterministic SHA-256 hash over 12-hour soak trace invariants | `prism-sim-harness` | `[CITED: crates.io via search_web]` |
| **`cargo_metadata`** | `0.23.1` | Programmatic inspection of workspace dependency graph in Layer 1 safety test | `prism-sim-harness` `[dev-dependencies]` | `[CITED: crates.io via search_web]` |
| **`insta`** | `1.49.0` (`features = ["json"]`) | Golden JSON snapshot tests for short deterministic input traces | `prism-sim-harness` `[dev-dependencies]` | `[CITED: context7 /mitsuhiko/insta]` / `[CITED: .planning/research/STACK.md]` |
| **`tauri-plugin-single-instance`** | `2.5.5` | Enforce one desktop instance (bypassed under `--dry-run`) | `src-tauri` (`cfg(desktop)`) | `[CITED: .planning/research/STACK.md]` / `[CITED: tauri.app via search_web]` |
| **`tauri-plugin-log`** | `2.10.2` | Bridge backend logs into desktop app & log files | `src-tauri` | `[CITED: context7 /tauri-apps/tauri-docs]` / `[CITED: .planning/research/STACK.md]` |

*(Note: `xcap`, `image`, `imageproc`, `ocrs`, `rten`, `spin_sleep`, `tauri-plugin-global-shortcut`, and `tauri-plugin-updater` are intentionally deferred to Phases 2, 5, and 8 so Phase 1 stays fast, lean, and strictly scoped to the MVP walking skeleton.)*

#### Frontend npm Packages (Phase 1)
| Library | Version | Purpose | When to Use | Provenance |
|---------|---------|---------|-------------|------------|
| **`@tauri-apps/api`** | `2.13.0` | `invoke`, `listen`, `emit`, and `@tauri-apps/api/mocks` (`mockIPC`, `clearMocks`) | `src/lib/ipc.ts` + Vitest tests | `[CITED: context7 /tauri-apps/tauri-docs]` / `[CITED: .planning/research/STACK.md]` |
| **`@tauri-apps/cli`** | `2.13.1` | `pnpm tauri dev` / `pnpm tauri build` | Root `devDependencies` | `[CITED: .planning/research/STACK.md]` |
| **`zustand`** | `5.1.1` | Lightweight client state store for `EngineSnapshot`, nav section, capped log ring buffer | `src/store/` | `[CITED: .planning/research/STACK.md]` |
| **`lucide-react`** | `1.97.0` | Clean vector icons for 7-section sidebar & transport controls | `src/components/` | `[CITED: .planning/research/STACK.md]` |
| **`clsx` / `tailwind-merge` / `class-variance-authority` / `tw-animate-css`** | `2.1.1` / `3.7.3` / `0.7.1` / `1.4.0` | `cn()` utility + shadcn/ui Tailwind v4 styling primitives | Installed alongside `shadcn/ui` | `[CITED: npmjs.com via search_web]` |
| **`vitest` / `jsdom`** | `5.1.2` / `31.3.0` | Headless frontend test runner + DOM environment | `devDependencies` (`pnpm test`) | `[CITED: .planning/research/STACK.md]` |
| **`@testing-library/react` / `user-event` / `jest-dom`** | `16.3.3` / `14.6.15` / `8.0.0` | Accessible React component & interaction assertions | `devDependencies` | `[CITED: .planning/research/STACK.md]` |
| **`@types/react` / `@types/react-dom` / `@types/node`** | Latest matching React 19 / Node 24 | TypeScript ambient definitions (needed for `path.resolve` in `vite.config.ts` and `crypto` in `vitest.setup.ts`) | `devDependencies` | `[ASSUMED]` *(standard TS peer types; resolved during `pnpm add -D`)* |

### Alternatives Considered
| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| `ts-rs` `12.0.1` + thin `src/lib/ipc.ts` | `tauri-specta` `2.0.0-rc.x` | Locked to `ts-rs` (D-04, D-15): stable v12 release, zero RC churn, clean `mockIPC` testing without generated proxy wrappers |
| `tempfile::NamedTempFile::persist` | Hand-rolled `fs::write` + `fs::rename` | Hand-rolled `fs::rename` fails on Windows when replacing an existing profile file; `tempfile` uses `MoveFileExW(MOVEFILE_REPLACE_EXISTING)` |
| `cargo_metadata` + `deny.toml` + `clippy.toml` | Bash `grep` script only | Bash `grep` misses transitive Cargo dependencies and cannot run natively inside `cargo test` on Windows without bash; the 3-layer Rust setup (D-06) runs everywhere identically |
| `pnpm` | `npm` / `bun` | Locked to `pnpm` (D-03) with `pnpm-lock.yaml` and root `packageManager` field |

**Installation:**
```bash
# Frontend runtime dependencies (using pnpm per D-03)
pnpm add react@19.3.1 react-dom@19.3.1 zustand@5.1.1 lucide-react@1.97.0 @tauri-apps/api@2.13.0 @base-ui/react@1.10.0 clsx@2.1.1 tailwind-merge@3.7.3 class-variance-authority@0.7.1

# Frontend dev, build, styling & headless testing dependencies
pnpm add -D vite@8.4.6 @vitejs/plugin-react@6.4.0 typescript@7.1.2 tailwindcss@4.3.5 @tailwindcss/vite@4.3.5 tw-animate-css@1.4.0 @tauri-apps/cli@2.13.1 vitest@5.1.2 jsdom@31.3.0 @testing-library/react@16.3.3 @testing-library/user-event@14.6.15 @testing-library/jest-dom@8.0.0 @types/react @types/react-dom @types/node

# Initialize shadcn/ui (Base UI default + Vite + Tailwind v4 per D-16)
pnpm dlx shadcn@latest init --preset base-nova -t vite
pnpm dlx shadcn@latest add button badge card separator scroll-area
```

**Version verification note:** In this research sandbox, direct shell commands (`npm view`, `cargo search`, and `gsd-tools.cjs`) were blocked by sandbox filesystem/network policy (`EPERM` on `~/.gemini/...` and proxy `403`/untrusted TLS root). Core versions were verified via Context7 official documentation (`/tauri-apps/tauri-docs`, `/aleph-alpha/ts-rs`, `/mitsuhiko/insta`, `/websites/embarkstudios_github_io_cargo-deny`, `/websites/ui_shadcn`), `search_web` against `crates.io`/`npmjs.com`, and the project's `STACK.md` (audited 2026-12-30). Exact lockfile resolution (`pnpm-lock.yaml` and `Cargo.lock`) will verify live registry availability during Phase 1 Wave 1 execution.

## Package Legitimacy Audit

> **Environment Note:** Executing `gsd_run query package-legitimacy check`, `npm view <pkg> scripts.postinstall`, and `cargo search` directly from the research subagent shell was blocked by sandbox constraints (`EPERM` reading `C:\Users\User\.gemini\antigravity\gsd-core\bin\gsd-tools.cjs`, HTTP `403` proxy on `registry.npmjs.org`, and TLS untrusted root on `crates.io`). Every package below is a well-known first-party or canonical ecosystem package confirmed via official documentation (Context7) and `.planning/research/STACK.md`, and **zero** obscure or unverified third-party packages are recommended. During execution, `cargo deny check` (advisories, bans, licenses, sources) and `pnpm install --frozen-lockfile` enforce supply-chain integrity in CI.

| Package | Registry | Provenance | Verdict | Disposition |
|---------|----------|------------|---------|-------------|
| `tauri`, `tauri-build`, `tauri-plugin-single-instance`, `tauri-plugin-log` | crates.io | Official Tauri org (`github.com/tauri-apps/tauri`, Context7 `/tauri-apps/tauri-docs`, `STACK.md`) | Verified via official docs (seam blocked by sandbox) | Approved |
| `windows` | crates.io | Official Microsoft (`github.com/microsoft/windows-rs`, `STACK.md`) | Verified via official docs (seam blocked by sandbox) | Approved (restricted to `prism-platform-win32` via `deny.toml` `wrappers`) |
| `serde`, `serde_json`, `toml`, `thiserror`, `tracing`, `tracing-subscriber`, `tracing-appender`, `tokio`, `tokio-util` | crates.io | Canonical Rust ecosystem (`serde-rs`, `toml-rs`, `dtolnay`, `tokio-rs`, `STACK.md`) | Verified via official docs (seam blocked by sandbox) | Approved |
| `ts-rs`, `insta` | crates.io | Official repos (Context7 `/aleph-alpha/ts-rs`, `/mitsuhiko/insta`, `STACK.md`) | Verified via official docs (seam blocked by sandbox) | Approved |
| `tempfile`, `clap`, `rand`, `rand_chacha`, `sha2`, `cargo_metadata` | crates.io | Canonical Rust ecosystem (`Stebalien/tempfile`, `clap-rs`, `rust-random`, `RustCrypto`, `oli-obk/cargo_metadata`) | Verified via crates.io/docs.rs search (seam blocked by sandbox) | Approved (`[ASSUMED]` for live post-seam check until `cargo fetch` + `cargo deny check` runs) |
| `react`, `react-dom`, `typescript`, `vite`, `@vitejs/plugin-react`, `tailwindcss`, `@tailwindcss/vite`, `vitest`, `jsdom`, `zustand`, `lucide-react`, `@tauri-apps/api`, `@tauri-apps/cli`, `@testing-library/*` | npm | Official repos & Context7 (`/tauri-apps/tauri-docs`, `/websites/ui_shadcn`, `STACK.md`) | Verified via official docs (seam blocked by sandbox) | Approved |
| `@base-ui/react`, `clsx`, `tailwind-merge`, `class-variance-authority`, `tw-animate-css` | npm | Official shadcn/ui Base UI + Tailwind v4 dependency set (`.agents/skills/shadcn/SKILL.md`, `npmjs.com`) | Verified via official docs (seam blocked by sandbox) | Approved |

**Packages removed due to `[SLOP]` verdict:** none
**Packages flagged as suspicious `[SUS]`:** none *(executor should inspect `pnpm` lifecycle scripts / `onlyBuiltDependencies` when running `pnpm install` since pnpm v10 blocks untrusted package postinstall scripts by default!)*

## Architecture Patterns

### System Architecture Diagram

```
                      ┌──────────────────────────────────────────┐
                      │         Desktop UI (`src/` React 19)     │
                      │  7-Section Sidebar | Controls | Log Feed │
                      └───────────┬──────────────────▲───────────┘
                                  │ Typed invoke()   │ listen("prism://snapshot" ≤10Hz,
                                  │ Result<T,IpcErr> │        "prism://log")
                      ┌───────────▼──────────────────┴───────────┐
                      │     Composition Root (`src-tauri/`)      │
                      │  CLI Args (`--dry-run`) | MacroSupervisor│
                      │  SingleInstance (bypassed in --dry-run)  │
                      └───────────┬──────────────────┬───────────┘
                                  │                  │
                 [Default Mode]   │                  │  [`--dry-run` / `cargo test` / `prism-sim`]
                                  ▼                  ▼
          ┌────────────────────────────────┐  ┌─────────────────────────────────────┐
          │ `prism-platform-win32` (Stub)  │  │ `prism-sim-harness` + `prism-sim`   │
          │ (cfg(windows) ONLY; approved   │  │ VirtualClock (fault-injecting)      │
          │  external Win32 crates only)   │  │ RecordingInputDriver (JSON traces)  │
          └───────────────┬────────────────┘  │ ScriptedWorldSim + 12h Chaos Soak   │
                          │                   └──────────────────┬──────────────────┘
                          └──────────────┬───────────────────────┘
                                         │ implements 6 pure traits
                          ┌──────────────▼───────────────────────┐
                          │         `prism-ports` (Pure)         │
                          │ ScreenCapture | InputDriver | Clock  │
                          │ WindowManager | Hotkey | GameLauncher│
                          └──────────────┬───────────────────────┘
                                         │ consumed by
         ┌───────────────────────────────▼───────────────────────────────┐
         │                   `prism-core` (Pure / OS-Free)               │
         │  Outer Lifecycle FSM ↔ Inner Gameplay FSM                     │
         │  SafeInputController (LIFO Held-Key Ledger + RAII Drop)       │
         │  Atomic TOML ConfigStore (%APPDATA%/PrismMacro | ./portable/) │
         └──────────┬───────────────────────────────────┬────────────────┘
                    │ calls next_step() -> Intent only  │ calls analyze() -> GameFacts
         ┌──────────▼──────────────┐         ┌──────────▼──────────────┐
         │ `prism-plugins-api`     │         │ `prism-vision` (Pure)   │
         │ GatherStrategy (v1)     │         │ Phase 1 stub boundary   │
         │ VisionExtension (v1)    │         │ (zero Win32/UI/ML deps) │
         │ + StubGatherStrategy    │         └─────────────────────────┘
         └─────────────────────────┘
                    │
         ┌──────────▼────────────────────────────────────────────────────┐
         │ `prism-protocol` (Pure DTOs + `ts-rs` -> `src/types/generated/`)
         │ EngineSnapshot | IpcError | LogEvent | AppConfig | RunMode    │
         └───────────────────────────────────────────────────────────────┘
```

### Recommended Project Structure

```
prism-macro/
├── .cargo/
│   └── config.toml                  # TS_RS_EXPORT_DIR = "src/types/generated", TS_RS_LARGE_INT = "number"
├── .github/
│   └── workflows/
│       └── ci.yml                   # Dual matrix: ubuntu-latest (pure + UI + cargo-deny) & windows-latest (full)
├── .gitattributes                   # Enforce LF line endings for .rs/.ts/.toml/.json (prevents ts-rs CRLF drift)
├── Cargo.toml                       # Cargo workspace root + [workspace.dependencies] + [workspace.lints.clippy]
├── clippy.toml                      # allow-unwrap-in-tests, disallowed-methods (std::thread::sleep)
├── deny.toml                        # cargo-deny v2: banned crates, wrappers = ["prism-platform-win32"], licenses, advisories
├── package.json                     # pnpm packageManager, scripts (dev, build, test, typecheck, tauri)
├── pnpm-lock.yaml
├── vite.config.ts                   # @vitejs/plugin-react, @tailwindcss/vite, "@" alias -> ./src
├── vitest.config.ts                 # environment: "jsdom", setupFiles: ["./src/test/setup.ts"]
├── tsconfig.json / tsconfig.app.json / tsconfig.node.json
├── components.json                  # shadcn/ui Base UI + Tailwind v4 config
├── index.html                       # Dark-mode root shell mount
├── crates/
│   ├── prism-protocol/              # Shared DTOs, IpcError, EngineSnapshot, LogEvent, AppConfig, ts-rs exports + drift test
│   ├── prism-ports/                 # 6 pure port traits, RunSignal, WaitOutcome, LogicalKey, MouseButton, FrameBuffer
│   ├── prism-plugins-api/           # Versioned GatherStrategy & VisionExtension traits + StrategyAction + StubGatherStrategy
│   ├── prism-vision/                # Pure perception domain stub (GameFacts, VisionPipeline trait; Phase 2 fills detectors)
│   ├── prism-core/                  # SafeInputController, EngineRunner, Lifecycle/Gameplay FSM, Atomic ConfigStore
│   ├── prism-platform-win32/        # Thin cfg(windows) adapter stub (only crate permitted external Win32 crates)
│   └── prism-sim-harness/           # VirtualClock, RecordingInputDriver, ScriptedWorldSim, 12h chaos soak, boundary tests, `prism-sim` CLI bin
├── src-tauri/                       # Tauri v2 composition root (identifier: com.prismmacro.app)
│   ├── Cargo.toml                   # package name: prism-app
│   ├── build.rs                     # tauri_build::build()
│   ├── tauri.conf.json              # productName: "Prism Macro", identifier: "com.prismmacro.app", beforeDevCommand: "pnpm dev"
│   ├── capabilities/
│   │   └── default.json             # core:default, log:default
│   ├── icons/                       # Minimal valid placeholder PNG/ICO assets so tauri::generate_context!() compiles
│   └── src/
│       ├── main.rs                  # Windows subsystem attribute + calls prism_app::run()
│       ├── lib.rs                   # CLI --dry-run parsing, single-instance guard, MacroSupervisor setup, command registration
│       ├── supervisor.rs            # Background dry-run/live engine thread, throttled <=10Hz prism://snapshot & prism://log emitter
│       └── commands.rs              # #[tauri::command] handlers returning Result<T, IpcError>
├── src/                             # React 19 + TypeScript + Tailwind v4 + shadcn/ui (Base UI) desktop shell
│   ├── main.tsx
│   ├── index.css                    # @import "tailwindcss"; + shadcn dark theme OKLCH tokens
│   ├── App.tsx                      # 7-section sidebar shell + Start/Pause/Stop + snapshot header + log panel
│   ├── lib/
│   │   ├── utils.ts                 # cn() helper
│   │   └── ipc.ts                   # Thin typed wrapper over invoke/listen using src/types/generated/*
│   ├── store/
│   │   └── macroStore.ts            # Zustand store: snapshot, activeSection, capped log ring buffer (e.g. 500 items), lastError
│   ├── types/
│   │   └── generated/               # Committed ts-rs generated .ts files (checked by drift test in CI)
│   ├── components/
│   │   ├── ui/                      # shadcn/ui Base UI primitives (button, badge, card, separator, scroll-area)
│   │   ├── SidebarNav.tsx           # 7-section nav (Dashboard, Gather, Quests, Recovery, Calibration, Logs, Settings)
│   │   ├── ControlBar.tsx           # Start / Pause / Resume / Stop buttons + run state pill
│   │   ├── StatusSummary.tsx        # Live EngineSnapshot status display
│   │   └── LogStream.tsx            # Capped live log stream view
│   └── test/
│       ├── setup.ts                 # @testing-library/jest-dom + jsdom WebCrypto getRandomValues shim + clearMocks()
│       ├── ipc.test.ts              # Headless invoke/Result<T, IpcError> & prism://snapshot/prism://log mockIPC tests
│       └── App.test.tsx             # Headless 7-section shell render, Start/Pause/Stop IPC dispatch & live event stream tests
├── data/
│   └── .gitkeep                     # Declarative BSS assets land here in Phases 2–6
└── tests/
    └── fixtures/
        └── .gitkeep                 # Versioned screenshot & golden trace corpora
```

### Pattern 1: 3-Layer External Safety & Hexagonal Boundary Enforcement (`FOUND-01`, D-06, D-08)
**What:** Combine (1) a `cargo_metadata` + Rust source-scanner integration test, (2) workspace Clippy lints + `clippy.toml`, and (3) `deny.toml` (`cargo-deny`) so external-only safety and crate isolation are enforced both locally in `cargo test` and in CI.
**When to use:** Always — runs on every `cargo test`, `cargo clippy`, and PR via `.github/workflows/ci.yml`.
**Critical Design Detail (Avoiding Transitive `windows-sys` False Positives):**
On Windows hosts, `tempfile`, `tokio`, `tracing-subscriber`, and `rand` legitimately pull `windows-sys` / `windows-targets` transitively for standard file/entropy/socket operations. Therefore, Layer 1 enforces **three distinct scopes**:
1. **Pure-crate direct dependency ban** (`prism-core`, `prism-vision`, `prism-ports`, `prism-protocol`, `prism-plugins-api`): zero *direct* dependencies on `windows`, `windows-sys`, `windows-core`, `winapi`, `xcap`, `windows-capture`, `tauri*`, `wry`, `tao`, `global-hotkey`.
2. **Pure-crate transitive UI/automation ban**: zero *transitive* dependencies on `tauri`, `tauri-runtime`, `wry`, `tao`, `xcap`, `windows-capture`, `global-hotkey`.
3. **Repository-wide security & v1-lightweight transitive ban**: zero direct OR transitive dependencies anywhere in the default workspace graph on:
   - Hook/memory/injection/driver crates: `rdev`, `device_query`, `enigo`, `inputbot`, `interception`, `read-process-memory`, `process-memory`, `dll-syringe`, `retour`, `detour`, `minhook`, `winhook`
   - ML/AI/OpenCV crates in default v1 builds: `ort`, `opencv`, `candle-core`, `candle-nn`, `tch`
4. **Repository-wide Rust source scanner** (all `crates/**/src/**/*.rs` and `src-tauri/src/**/*.rs`, excluding the scanner test itself): fail if any file contains banned Win32 exploitation/hooking tokens (`SetWindowsHookEx`, `WH_KEYBOARD_LL`, `WH_MOUSE_LL`, `ReadProcessMemory`, `WriteProcessMemory`, `OpenProcess`, `VirtualAllocEx`, `CreateRemoteThread`, `LoadLibrary`, `NtReadVirtualMemory`, `interception_create_context`) — and inside the 5 pure crates, also fail on `windows::`, `windows_sys::`, `winapi::`, `tauri::`.

### Pattern 2: `SafeInputController` RAII Ledger + Deterministic Fault-Injecting `VirtualClock` (`FOUND-02`, D-10, D-11)
**What:** `SafeInputController<I: InputDriver, C: Clock>` is the **sole** holder of `InputDriver`. It tracks every held key and mouse button in ordered LIFO `Vec` ledgers (deduplicated so duplicate `key_down` never double-tracks), checks `RunSignal` and focus state before every down-event and across `Clock::sleep_interruptible`, releases all held inputs immediately on `Pause`, `Stop`, `FocusLost`, or error, AND calls `release_all_held()` in `impl Drop`.
**When to use:** Every movement, key hold, mouse click, and chaos soak test.
**Deterministic Mid-Hold Fault Injection Design:**
- `VirtualClock` stores `now_ms: AtomicU64` plus an interior-mutable queue of scheduled fault triggers (`VecDeque<ScheduledFault>` sorted by `trigger_at_ms`).
- When `sleep_interruptible(duration, signal)` is called at `t0` for `d` ms, `VirtualClock` checks whether the next scheduled fault falls in `[t0, t0 + d]`:
  - If NO fault fires: advances `now_ms` to `t0 + d` and returns `WaitOutcome::Completed`.
  - If a fault fires at `t_fault`: advances `now_ms` to `t_fault`, applies the fault (`signal.request_stop()`, `signal.request_pause()`, `signal.notify_focus_lost()`, or `panic!("injected chaos panic")` for `SimulatedPanic`), and returns `WaitOutcome::Stopped` / `WaitOutcome::Paused` / `WaitOutcome::FocusLost` (or unwinds through `SafeInputController::drop()`).
- `RecordingInputDriver` stores its timeline (`Vec<RecordedInputEvent>`) and live held-key set inside an `Arc<Mutex<RecorderState>>`. Calling `driver.handle()` before passing `driver` into `SafeInputController` allows `std::panic::catch_unwind` tests to verify `handle.held_keys().is_empty()` and inspect the exact LIFO `KeyUp` events emitted during unwind!

### Pattern 3: Versioned `GatherStrategy` / `VisionExtension` Plugin Seam (D-12)
**What:** `prism-plugins-api` defines versioned plugin metadata (`PLUGIN_API_VERSION: u32 = 1`), `GatherStrategy` (`id`, `api_version`, `on_enter_field`, `next_step(&mut self, frame: Option<&FrameBuffer>, facts: &GameFacts) -> StrategyAction`), and `VisionExtension` (`id`, `api_version`, `analyze_extension(&mut self, frame: &FrameBuffer) -> Vec<ExtensionSignal>`).
**Key Safety Invariant:** Neither trait receives `&mut dyn InputDriver` or `&mut SafeInputController`. `GatherStrategy::next_step` returns pure data intents (`StrategyAction::HoldKey { key, duration_ms }`, `StrategyAction::TapKey(key)`, `StrategyAction::Wait { duration_ms }`, `StrategyAction::Yield`) bounded by a maximum single-step slice (e.g., `<= 500ms`) which `prism-core` executes through `SafeInputController`.
**Phase 1 Wiring:** Ship `StubGatherStrategy` (zero allocations per step, deterministic bounded key-hold sequence) wired into `prism-core`'s `EngineRunner`, `prism-sim`, `--dry-run`, and the 12-hour soak test.

### Pattern 4: Atomic TOML Config Storage with `portable.flag` Precedence (D-14)
**What:** `ConfigStore` resolves the profiles root in strict precedence order:
1. Explicit directory override (for unit tests / CLI `--config-dir`).
2. Portable mode: if `<exe_dir>/portable.flag` exists, store profiles in `<exe_dir>/portable/profiles/`.
3. Standard mode: Windows `%APPDATA%/PrismMacro/profiles/` (on Linux CI, fallback to `$XDG_CONFIG_HOME/PrismMacro/profiles/` or `$HOME/.config/PrismMacro/profiles/`).
**Write Path:** Serialize `AppConfig` via `toml::to_string_pretty`, create `tempfile::NamedTempFile::new_in(&profiles_dir)`, write bytes, call `as_file().sync_all()`, and atomically commit via `persist(&target_path)`. Validate profile names against a strict allowlist regex (`^[A-Za-z0-9_-]{1,64}$`) to block path traversal (`../`).

### Pattern 5: Typed Rust ↔ React IPC & Headless `mockIPC` Testing (`FOUND-04`, D-04, D-15)
**What:**
- Every Tauri command returns `Result<T, IpcError>` where `IpcError { code: IpcErrorCode, message: String, details: Option<String> }` derives `Serialize, Deserialize, TS`.
- Backend pushes two namespaced events via `app.emit(...)`:
  - `prism://snapshot` — immutable `EngineSnapshot`, throttled to at most once every `100ms` (`<= 10 Hz`) while running, plus immediate emission on lifecycle state transitions (`Idle`, `Running`, `Paused`, `Stopping`).
  - `prism://log` — structured `LogEvent { timestamp_ms, level, target, message }`.
- Frontend centralizes all Tauri calls inside `src/lib/ipc.ts` (zero direct `@tauri-apps/api` calls inside React components).
- Frontend Zustand store (`src/store/macroStore.ts`) caps the live log array at a fixed ring size (e.g., `MAX_LOG_ENTRIES = 500`) so overnight runs never leak browser memory.

### Anti-Patterns to Avoid
- **Never call `std::thread::sleep` in domain code:** Blocks emergency stop and breaks `VirtualClock`. Enforced by `clippy.toml` `disallowed-methods`.
- **Never let `GatherStrategy` or UI own `InputDriver`:** Violates single-writer input safety and breaks stuck-key guarantees.
- **Never use `app.emit_to` / `emitTo` if testing with `mockIPC`:** Tauri v2's `@tauri-apps/api/mocks` explicitly documents that `emitTo` and `emit_filter` are not supported yet — use `app.emit("prism://...", payload)` and `listen("prism://...", handler)`.
- **Never let `cargo test` silently overwrite committed `src/types/generated/*.ts`:** Running tests should check drift against a tempdir and fail loudly; regeneration should be opt-in (`UPDATE_TS_BINDINGS=1 cargo test ...` or dedicated export binary/test) so CI catches uncommitted schema changes.
- **Never use Radix `asChild` with shadcn Base UI:** Per D-16 and `.agents/skills/shadcn/rules/base-vs-radix.md`, Base UI uses `render={<Element />}`.

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| Atomic config writes on Windows | Custom `write(".tmp")` + `std::fs::rename` | `tempfile::NamedTempFile::new_in` + `.persist()` | `std::fs::rename` fails replacing existing files on Windows under antivirus/indexer locks; `tempfile` uses `MoveFileExW(MOVEFILE_REPLACE_EXISTING)` and cleans up on drop/panic |
| Rust → TypeScript DTO sync | Hand-maintained parallel `.d.ts` files | `ts-rs` `12.0.1` + tempdir drift test | Manual TS mirrors drift silently across 8 phases; `ts-rs` guarantees compile-time + CI schema identity |
| Dependency graph license & crate banning | Custom `Cargo.lock` parser | `cargo-deny` (`deny.toml` v2 + `wrappers`) + `cargo_metadata` | Handles transitive graphs, target triples (`windows-msvc` + `linux-gnu`), SPDX license expressions, and RustSec advisories |
| Golden JSON trace diffing | Custom string equality on multiline JSON | `insta` `1.49.0` (`assert_json_snapshot!`) | Deterministic pretty JSON, readable diffs, standard `INSTA_UPDATE` workflow |
| Deterministic cross-platform chaos PRNG | `std::collections::hash_map::RandomState` or LCG | `rand_chacha::ChaCha8Rng::seed_from_u64` | Bit-exact reproducible chaos sequences across Windows MSVC and Ubuntu GNU runners |
| Tauri frontend IPC mocking | Custom `window.__TAURI_INTERNALS__` monkey-patch | `@tauri-apps/api/mocks` (`mockIPC`, `clearMocks`) | Official Tauri v2 test harness matching internal callback/event wire protocol |
| UI accessible primitives & class merging | Hand-coded buttons/scrollbars/string concat | `shadcn/ui` (Base UI) + `cn()` (`clsx` + `tailwind-merge`) | Matches D-16 and project `shadcn` skill conventions cleanly |

**Key insight:** Every piece of Phase 1 infrastructure (atomic Windows file replacement, cross-OS crate graph auditing, Tauri mock event wire format, deterministic PRNG) has subtle OS-level edge cases — using the canonical crate/API avoids burning days debugging Windows-only CI flakes.

## Common Pitfalls

### Pitfall 1: Transitive `windows-sys` False Positives in Layer 1 Boundary Tests
**What goes wrong:** A naive `cargo_metadata` test asserts that `prism-core` has zero transitive dependency on `windows-sys`, then fails immediately on Windows because `tempfile` (needed for atomic config writes) or `tracing-subscriber` pulls `windows-sys` internally under `cfg(windows)`.
**Why it happens:** Rust's ecosystem uses `windows-sys` as the standard libc-equivalent on Windows for safe std-adjacent utilities (temp files, console colors, timers).
**How to avoid:** Enforce **direct** bans on `windows`/`windows-sys`/`winapi` for pure crates AND **transitive** bans on UI/automation/hook/memory/driver/ML crates (`tauri*`, `wry`, `tao`, `xcap`, `windows-capture`, `global-hotkey`, `rdev`, `enigo`, `interception`, `ort`, `opencv`, etc.) + source-code token scanning for `windows::`, `windows_sys::`, `winapi::`, `tauri::`, and banned Win32 APIs. Use `deny.toml`'s `wrappers = ["prism-platform-win32"]` specifically on high-level `windows`, `xcap`, and `windows-capture`.
**Warning signs:** Boundary test passes on `ubuntu-latest` but fails on `windows-latest` with `prism-core -> tempfile -> windows-sys`.

### Pitfall 2: `ts-rs` `u64` → `bigint` Mismatch Against Tauri JSON IPC
**What goes wrong:** `ts-rs` v12 maps Rust `u64` / `i64` fields (like `timestamp_ms: u64`, `tick_count: u64`, `virtual_ms: u64`) to TypeScript `bigint` by default, but Tauri serializes IPC payloads via `serde_json` where JSON numbers deserialize as JS `number` — causing runtime type errors (`Cannot mix BigInt and other types`) and failing Vitest tests.
**Why it happens:** `TS_RS_LARGE_INT` defaults to `"bigint"` in `ts-rs` v12 `[CITED: context7 /aleph-alpha/ts-rs]`.
**How to avoid:** Set `TS_RS_LARGE_INT = "number"` in `.cargo/config.toml` `[env]` (and pass matching `Config` in programmatic export helpers) AND avoid `u128` in IPC DTOs. Millisecond counters fit safely in IEEE-754 `number` (`2^53 - 1` ms ≈ 285,000 years).
**Warning signs:** Generated `.ts` files contain `bigint` for timestamp or counter fields.

### Pitfall 3: Windows CRLF vs Linux LF Failing `ts-rs` Drift Check in Dual-OS CI
**What goes wrong:** `ts-rs` generates LF (`\n`) files; Git on Windows with `core.autocrlf=true` checks out `src/types/generated/*.ts` with CRLF (`\r\n`), causing byte-for-byte drift checks to fail on `windows-latest` while passing on `ubuntu-latest`.
**Why it happens:** Line-ending normalization mismatch between Git checkout and generated strings.
**How to avoid:** Add a root `.gitattributes` enforcing `*.ts text eol=lf`, `*.rs text eol=lf`, `*.toml text eol=lf`, `*.json text eol=lf`, AND normalize `\r\n` → `\n` inside the `ts-rs` drift comparison test.
**Warning signs:** Drift test reports every line changed with identical visible text on Windows.

### Pitfall 4: `tauri::generate_context!()` Failing Compile Without `icons/` or `dist/`
**What goes wrong:** `cargo check` / `cargo test` inside `src-tauri/` fails at compile time with `icons/icon.ico not found` or `frontendDist "../dist" does not exist`.
**Why it happens:** `tauri::generate_context!()` validates `tauri.conf.json` icon paths and frontend assets during macro expansion.
**How to avoid:** Commit valid minimal placeholder icon files in `src-tauri/icons/` (`32x32.png`, `128x128.png`, `icon.ico`), and in `windows-latest` CI run `pnpm build` (creating `dist/`) *before* `cargo test --workspace` / `cargo clippy --workspace`.
**Warning signs:** `error: proc macro panicked` inside `src-tauri/src/lib.rs` on `tauri::generate_context!()`.

### Pitfall 5: `ubuntu-latest` CI Failing Because `src-tauri` Requires Linux GTK/WebKit System Libraries
**What goes wrong:** Running bare `cargo test --workspace` on `ubuntu-latest` tries to compile `src-tauri` (`wry`/`gtk`/`webkit2gtk`), failing with missing `pkg-config` system headers even though Prism Macro is a Windows desktop app.
**Why it happens:** `src-tauri` is a workspace member and defaults to building all members on `--workspace`.
**How to avoid:** Per D-07, on `ubuntu-latest` explicitly target the pure OS-independent crates:
`cargo test -p prism-protocol -p prism-ports -p prism-plugins-api -p prism-vision -p prism-core -p prism-sim-harness` (and matching `cargo clippy` command), plus `cargo deny check` with `[graph] targets = ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"]`. Run full `cargo test --workspace` on `windows-latest`!
**Warning signs:** `The system library 'webkit2gtk-4.1' required by crate 'webkit2gtk-sys' was not found` on Ubuntu CI.

### Pitfall 6: `tauri-plugin-single-instance` Blocking `--dry-run` Launches
**What goes wrong:** Launching `prism-app --dry-run` while another dev instance is open immediately exits because `tauri-plugin-single-instance` hands off to the existing instance.
**Why it happens:** `tauri-plugin-single-instance` intercepts every second launch when registered unconditionally.
**How to avoid:** Parse `--dry-run` from `std::env::args()` *before* building `tauri::Builder`, and skip registering `tauri-plugin-single-instance` when `dry_run == true`.
**Warning signs:** `--dry-run` smoke runs exit with code 0 immediately without opening a window.

### Pitfall 7: Vitest `jsdom` Missing `window.crypto.getRandomValues` for `@tauri-apps/api/mocks`
**What goes wrong:** Tests using `mockIPC` throw `TypeError: window.crypto.getRandomValues is not a function` under `jsdom`.
**Why it happens:** `@tauri-apps/api` generates random callback IDs using `window.crypto.getRandomValues`, which `jsdom` does not always polyfill identically across versions `[CITED: context7 /tauri-apps/tauri-docs]`.
**How to avoid:** Polyfill `window.crypto.getRandomValues` using Node's `crypto.randomFillSync` inside `src/test/setup.ts` (`beforeAll`), and call `clearMocks()` in `afterEach`.
**Warning signs:** First `invoke()` or `listen()` call in Vitest crashes before hitting the `mockIPC` handler.

### Pitfall 8: `cargo-deny` License Failures on Transitive Tauri / Rust Crates
**What goes wrong:** `cargo deny check licenses` fails in CI on first PR because a transitive Tauri/Windows/Ring/WebView2 crate uses `BSD-2-Clause`, `MPL-2.0`, `CC0-1.0`, `CDLA-Permissive-2.0`, or `Unicode-3.0`.
**Why it happens:** Default `deny.toml` templates include a minimal allowlist.
**How to avoid:** Allowlist the standard permissive/weak-copyleft licenses used by the Tauri v2 + Rust ecosystem (`MIT`, `Apache-2.0`, `Apache-2.0 WITH LLVM-exception`, `BSD-2-Clause`, `BSD-3-Clause`, `ISC`, `Unicode-3.0`, `Zlib`, `BSL-1.0`, `MPL-2.0`, `CC0-1.0`, `CDLA-Permissive-2.0`, `OpenSSL`) and keep strong copyleft (`GPL-*`, `AGPL-*`) denied.

## Code Examples

Verified patterns from official sources and Context7 docs:

### 1. `SafeInputController` RAII Held-Key Ledger with Deterministic Unwind Cleanup
```rust
// crates/prism-core/src/input.rs
use std::time::Duration;
use prism_ports::{Clock, InputDriver, InputError, LogicalKey, MouseButton, RunSignal, SignalState, WaitOutcome};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepOutcome {
    Completed,
    Interrupted(SignalState),
}

pub struct SafeInputController<I: InputDriver, C: Clock> {
    driver: I,
    clock: C,
    held_keys: Vec<LogicalKey>,
    held_buttons: Vec<MouseButton>,
}

impl<I: InputDriver, C: Clock> SafeInputController<I, C> {
    pub fn new(driver: I, clock: C) -> Self {
        Self {
            driver,
            clock,
            held_keys: Vec::new(),
            held_buttons: Vec::new(),
        }
    }

    pub fn hold_key(
        &mut self,
        key: LogicalKey,
        duration: Duration,
        signal: &RunSignal,
    ) -> Result<StepOutcome, InputError> {
        if let Some(state) = signal.interrupted_state() {
            self.release_all_held();
            return Ok(StepOutcome::Interrupted(state));
        }

        self.key_down_tracked(key)?;
        let wait = self.clock.sleep_interruptible(duration, signal);
        // Always release the key first; on any interruption, sweep all remaining held inputs.
        let release_res = self.key_up_tracked(key);
        match wait {
            WaitOutcome::Completed => {
                release_res?;
                Ok(StepOutcome::Completed)
            }
            WaitOutcome::Paused => {
                self.release_all_held();
                release_res?;
                Ok(StepOutcome::Interrupted(SignalState::Paused))
            }
            WaitOutcome::Stopped => {
                self.release_all_held();
                release_res?;
                Ok(StepOutcome::Interrupted(SignalState::Stopped))
            }
            WaitOutcome::FocusLost => {
                self.release_all_held();
                release_res?;
                Ok(StepOutcome::Interrupted(SignalState::FocusLost))
            }
        }
    }

    pub fn key_down_tracked(&mut self, key: LogicalKey) -> Result<(), InputError> {
        if !self.held_keys.contains(&key) {
            self.driver.key_down(key)?;
            self.held_keys.push(key);
        }
        Ok(())
    }

    pub fn key_up_tracked(&mut self, key: LogicalKey) -> Result<(), InputError> {
        if let Some(pos) = self.held_keys.iter().rposition(|k| *k == key) {
            self.held_keys.remove(pos);
            self.driver.key_up(key)?;
        }
        Ok(())
    }

    pub fn release_all_held(&mut self) {
        while let Some(key) = self.held_keys.pop() {
            let _ = self.driver.key_up(key);
        }
        while let Some(btn) = self.held_buttons.pop() {
            let _ = self.driver.mouse_up(btn);
        }
    }

    pub fn held_count(&self) -> usize {
        self.held_keys.len() + self.held_buttons.len()
    }
}

impl<I: InputDriver, C: Clock> Drop for SafeInputController<I, C> {
    fn drop(&mut self) {
        self.release_all_held();
    }
}
```

### 2. `ts-rs` v12 Configuration & Drift Check (No Silent Mutation in `cargo test`)
```toml
# .cargo/config.toml
# Source: https://github.com/aleph-alpha/ts-rs/blob/main/README.md (via Context7)
[env]
TS_RS_EXPORT_DIR = { value = "src/types/generated", relative = true }
TS_RS_LARGE_INT = "number"
```

```rust
// crates/prism-protocol/src/lib.rs (programmatic export + drift test)
// Source: Context7 /aleph-alpha/ts-rs Config::from_env().with_out_dir(...)
use std::path::Path;
use ts_rs::{Config, ExportError, TS};

pub fn export_all_ts_bindings(out_dir: &Path) -> Result<(), ExportError> {
    let cfg = Config::from_env().with_out_dir(out_dir);
    EngineSnapshot::export_all(&cfg)?;
    IpcError::export_all(&cfg)?;
    LogEvent::export_all(&cfg)?;
    AppConfig::export_all(&cfg)?;
    // ... export all root protocol DTOs
    Ok(())
}
```

### 3. `deny.toml` v2 Configuration with `wrappers` & Banned Crates
```toml
# deny.toml
# Source: https://embarkstudios.github.io/cargo-deny/checks/bans/cfg.html (via Context7)
[graph]
targets = [
    "x86_64-unknown-linux-gnu",
    "x86_64-pc-windows-msvc",
]
all-features = false

[advisories]
ignore = []

[bans]
multiple-versions = "warn"
wildcards = "deny"
deny = [
    # External safety boundary: banned hooks, memory readers, DLL injection, kernel drivers
    { crate = "rdev", reason = "Uses WH_KEYBOARD_LL global hooks (violates FOUND-01)" },
    { crate = "device_query", reason = "Global key-state polling outside approved boundary" },
    { crate = "enigo", reason = "Lacks explicit hardware scan-code control required by Roblox" },
    { crate = "inputbot", reason = "Uses low-level hooks / non-standard input injection" },
    { crate = "interception", reason = "Kernel input driver violates 100% external boundary (FOUND-01)" },
    { crate = "read-process-memory", reason = "Memory reading violates FOUND-01" },
    { crate = "process-memory", reason = "Memory reading violates FOUND-01" },
    { crate = "dll-syringe", reason = "DLL injection violates FOUND-01" },
    { crate = "retour", reason = "API hooking violates FOUND-01" },
    { crate = "detour", reason = "API hooking violates FOUND-01" },
    { crate = "minhook", reason = "API hooking violates FOUND-01" },

    # v1 lightweight boundary: zero ML/AI/OpenCV crates in default builds (D-08)
    { crate = "ort", reason = "ML runtime forbidden in v1 default builds" },
    { crate = "opencv", reason = "C++ OpenCV forbidden in v1 lightweight builds" },
    { crate = "candle-core", reason = "ML runtime forbidden in v1 default builds" },
    { crate = "tch", reason = "LibTorch forbidden in v1 default builds" },

    # Approved Win32 crates strictly isolated to prism-platform-win32 (D-08)
    { crate = "windows", wrappers = ["prism-platform-win32"] },
    { crate = "xcap", wrappers = ["prism-platform-win32"] },
    { crate = "windows-capture", wrappers = ["prism-platform-win32"] },
]

[licenses]
confidence-threshold = 0.93
allow = [
    "MIT",
    "Apache-2.0",
    "Apache-2.0 WITH LLVM-exception",
    "BSD-2-Clause",
    "BSD-3-Clause",
    "ISC",
    "Unicode-3.0",
    "Zlib",
    "BSL-1.0",
    "MPL-2.0",
    "CC0-1.0",
    "CDLA-Permissive-2.0",
]

[sources]
unknown-registry = "deny"
unknown-git = "deny"
```

### 4. Workspace `clippy.toml` & `[workspace.lints.clippy]`
```toml
# clippy.toml
# Source: Rust Clippy configuration docs
allow-unwrap-in-tests = true
allow-expect-in-tests = true

disallowed-methods = [
    { path = "std::thread::sleep", reason = "Use Clock::sleep_interruptible via SafeInputController so Pause/Stop never hangs or leaks held keys." },
]
```

```toml
# Root Cargo.toml excerpt
[workspace.lints.clippy]
unwrap_used = "deny"
disallowed_methods = "deny"
```

### 5. Vitest + `@tauri-apps/api/mocks` (`mockIPC` with `shouldMockEvents: true`)
```typescript
// src/test/setup.ts
// Source: https://github.com/tauri-apps/tauri-docs/blob/v2/src/content/docs/develop/Tests/mocking.mdx (via Context7)
import "@testing-library/jest-dom/vitest";
import { randomFillSync } from "node:crypto";
import { afterEach, beforeAll } from "vitest";
import { cleanup } from "@testing-library/react";
import { clearMocks } from "@tauri-apps/api/mocks";

beforeAll(() => {
  Object.defineProperty(window, "crypto", {
    configurable: true,
    value: {
      getRandomValues: <T extends ArrayBufferView>(buffer: T): T => {
        randomFillSync(buffer as NodeJS.ArrayBufferView);
        return buffer;
      },
    },
  });
});

afterEach(() => {
  cleanup();
  clearMocks();
});
```

```typescript
// Example headless UI/IPC test using mockIPC + shouldMockEvents
// Source: Context7 /tauri-apps/tauri-docs
import { expect, test, vi } from "vitest";
import { mockIPC } from "@tauri-apps/api/mocks";
import { emit } from "@tauri-apps/api/event";
import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { App } from "@/App";

test("dispatches start command and renders prism://snapshot updates", async () => {
  const invoked = vi.fn();
  mockIPC(
    (cmd, args) => {
      invoked(cmd, args);
      if (cmd === "get_snapshot") {
        return { lifecycle: "Idle", phase: "Idle", virtual_ms: 0, tick_count: 0, dry_run: true, active_profile: "default" };
      }
      if (cmd === "start_macro") {
        return null;
      }
      return null;
    },
    { shouldMockEvents: true },
  );

  render(<App />);
  await userEvent.click(screen.getByRole("button", { name: /start/i }));
  expect(invoked).toHaveBeenCalledWith("start_macro", expect.anything());

  await emit("prism://snapshot", {
    lifecycle: "Running",
    phase: "Gathering",
    virtual_ms: 1500,
    tick_count: 3,
    dry_run: true,
    active_profile: "default",
  });

  await waitFor(() => {
    expect(screen.getByText(/Running/i)).toBeInTheDocument();
  });
});
```

### 6. Tauri v2 Composition Root (`src-tauri/src/lib.rs`) with `--dry-run` & `app.emit`
```rust
// src-tauri/src/lib.rs
// Source: Context7 /tauri-apps/tauri-docs (single-instance, log, emit)
use tauri::{Emitter, Manager};

pub fn run() {
    let dry_run = std::env::args().any(|arg| arg == "--dry-run");
    let mut builder = tauri::Builder::default();

    // Register single-instance first on desktop, EXCEPT under --dry-run so tests/dev can run cleanly
    #[cfg(desktop)]
    if !dry_run {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }));
    }

    builder = builder.plugin(tauri_plugin_log::Builder::new().build());

    builder
        .setup(move |app| {
            // Initialize MacroSupervisor with SimAdapter (dry_run) or Win32StubAdapter
            // Wire <=10Hz throttled app.emit("prism://snapshot", &snapshot)
            // and app.emit("prism://log", &log_event)
            let _ = app.handle();
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // commands::get_snapshot, commands::start_macro, commands::pause_macro,
            // commands::resume_macro, commands::stop_macro, commands::list_profiles,
            // commands::load_profile, commands::save_profile
        ])
        .run(tauri::generate_context!())
        .expect("error while running Prism Macro");
}
```

## State of the Art

| Old Approach | Current Approach | When Changed | Impact |
|--------------|------------------|--------------|--------|
| `deny.toml` v1 (`vulnerability = "deny"`, `unmaintained = "deny"`) | `deny.toml` v2 schema (`[graph]`, `[advisories] ignore = []`, `[bans] deny = [{ crate, wrappers }]`) | `cargo-deny` 0.14+ / 0.16+ | Old v1 keys emit errors in `cargo-deny-action@v2` `[CITED: context7 /websites/embarkstudios_github_io_cargo-deny]` |
| Tailwind CSS v3 `tailwind.config.js` + PostCSS | Tailwind CSS v4 `@tailwindcss/vite` + `@import "tailwindcss";` + `@theme` | Tailwind v4 (2025–2026) | `components.json` leaves `"tailwind.config": ""`; zero PostCSS config file needed `[CITED: context7 /websites/ui_shadcn]` |
| shadcn/ui Radix default (`asChild`) | shadcn/ui Base UI default (`@base-ui/react`, `render` prop) | shadcn/ui CLI v3/v4 (2026) | Triggers use `render={<Button />}` instead of `asChild` `[CITED: .agents/skills/shadcn/rules/base-vs-radix.md]` |
| `ts-rs` v7–v8 per-type hardcoded export paths | `ts-rs` v12 `Config::from_env().with_out_dir(...)` + `.cargo/config.toml` `TS_RS_EXPORT_DIR` & `TS_RS_LARGE_INT` | `ts-rs` v10–v12 | Clean programmatic export + tempdir drift checks without mutating git working tree `[CITED: context7 /aleph-alpha/ts-rs]` |
| Tauri v1 `allowlist` & `tauri` config block | Tauri v2 `capabilities/default.json`, top-level `identifier`/`productName`, `app.windows`, `build.frontendDist` | Tauri v2 (2024–2026) | Fine-grained permissions (`core:default`, `log:default`) required for IPC & events `[CITED: context7 /tauri-apps/tauri-docs]` |

**Deprecated/outdated:**
- `tauri.conf.json` v1 keys (`package.productName`, `tauri.allowlist`, `build.distDir`, `build.devPath`) — replaced by top-level `productName`, `capabilities/*.json`, `build.frontendDist`, `build.devUrl`.
- `tailwindcss-animate` — replaced by `tw-animate-css` for Tailwind CSS v4.

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | `@types/react`, `@types/react-dom`, `@types/node` resolve cleanly via `pnpm add -D` to versions compatible with `react@19.3.1` and `node@24.22.3` | Standard Stack | Minor TypeScript type adjustment during Wave 1 `pnpm install`; zero architectural impact |
| A2 | Package legitimacy check (`gsd-tools query package-legitimacy check`) and live `npm view` / `cargo search` pass cleanly once executed outside the research sandbox | Package Legitimacy Audit | Every recommended crate/npm package is first-party or canonical (`tauri`, `serde`, `tokio`, `ts-rs`, `insta`, `tempfile`, `clap`, `rand`, `rand_chacha`, `sha2`, `cargo_metadata`, `react`, `vite`, `vitest`, `zustand`, `shadcn`/`@base-ui/react`); `cargo deny check` + `pnpm install` verify live checksums in Wave 1/CI |
| A3 | `typescript@7.1.2` works with `vite@8.4.6` and `vitest@5.1.2` `tsconfig.json` (`baseUrl` / `paths` / `vitest/globals`) | Standard Stack | If `typescript@7.1.2` deprecates `baseUrl` or hits a plugin quirk during Wave 1, fall back to `typescript@5.x` or omit `baseUrl` (using `"paths": { "@/*": ["./src/*"] }` directly, which TS 5.x+ supports without `baseUrl`) |

## Open Questions

None — all Phase 1 architectural, naming, CI, simulator, storage, and IPC decisions are locked in `01-CONTEXT.md` (D-01 through D-16), and remaining implementation choices fall within agent discretion.

## Environment Availability

| Dependency | Required By | Available | Version | Fallback |
|------------|------------|-----------|---------|----------|
| `rustc` / `cargo` (MSVC) | Rust workspace compilation & `cargo test` | ✓ | `1.100.1` (`stable-x86_64-pc-windows-msvc`, `clippy` + `rustfmt` installed) | — |
| Visual Studio VC BuildTools | MSVC linker for Rust & Tauri on Windows | ✓ | VS 18 Community & BuildTools VC | — |
| WebView2 Runtime | Tauri v2 desktop window rendering | ✓ | `159.0.4402.78` | — |
| `node` | Vite, Vitest, shadcn CLI | ✓ | `v24.22.3` | — |
| `pnpm` | Frontend dependency management (D-03) | ✓ | `10.26.1` | — |
| `git` | Versioning & GSD workflow | ✓ | `2.50.0.windows.1` | — |
| `cargo-tauri` | Optional Tauri CLI shortcut | ✓ | `2.9.6` (global); project installs `@tauri-apps/cli@2.13.1` locally via `pnpm` | `pnpm tauri ...` |
| `cargo-deny` | Local `deny.toml` check (Layer 3 guardrail) | ✗ | — | Enforced automatically in `.github/workflows/ci.yml` via `EmbarkStudios/cargo-deny-action@v2`; optional local install via `cargo install --locked cargo-deny` |
| `cargo-insta` | Interactive snapshot review CLI | ✗ | — | Not required — `cargo test` runs `insta` natively, and `INSTA_UPDATE=always cargo test` updates golden snapshots without `cargo-insta` |

**Missing dependencies with no fallback:**
- None — every blocking build and test runtime for Phase 1 is installed locally on this Windows machine.

**Missing dependencies with fallback:**
- `cargo-deny` (runs in CI via `EmbarkStudios/cargo-deny-action@v2`; Layer 1 `cargo_metadata` test + Layer 2 `cargo clippy` run locally immediately).
- `cargo-insta` (`insta` executes directly inside `cargo test` with `INSTA_UPDATE` env var).

## Validation Architecture

### Test Framework
| Property | Rust Backend & Simulator | Frontend UI & IPC |
|----------|--------------------------|-------------------|
| Framework | Rust `cargo test` (`rustc 1.100.1`) + `insta 1.49.0` | Vitest `5.1.2` + `jsdom 31.3.0` + Testing Library `16.3.3` + `@tauri-apps/api/mocks` |
| Config file | Root `Cargo.toml` + `clippy.toml` + `deny.toml` (Wave 0) | `vitest.config.ts` + `src/test/setup.ts` (Wave 0) |
| Quick run command | `cargo test -p prism-protocol -p prism-ports -p prism-plugins-api -p prism-vision -p prism-core -p prism-sim-harness` | `pnpm test --run` |
| Full suite command | `cargo test --workspace && cargo clippy --workspace --all-targets -- -D warnings` (Windows) | `pnpm typecheck && pnpm test --run && pnpm build` |

### Phase Requirements → Test Map
| Req ID | Behavior | Test Type | Automated Command | File Exists? |
|--------|----------|-----------|-------------------|-------------|
| FOUND-01 | Layer 1: `prism-core`, `prism-vision`, `prism-ports`, `prism-protocol`, `prism-plugins-api` have zero Win32/UI direct deps, zero UI/automation transitive deps, zero banned hook/memory/driver/ML deps or source APIs repo-wide | integration (`cargo_metadata` + source scan) | `cargo test -p prism-sim-harness --test safety_boundaries` | ❌ Wave 0 |
| FOUND-01 | Layer 2: Workspace Clippy enforces `deny(clippy::unwrap_used)` and `disallowed_methods` (`std::thread::sleep`) | static lint | `cargo clippy -p prism-protocol -p prism-ports -p prism-plugins-api -p prism-vision -p prism-core -p prism-sim-harness --all-targets -- -D warnings` | ❌ Wave 0 |
| FOUND-01 | Layer 3: `deny.toml` bans hook/memory/driver/ML crates and restricts `windows` to `prism-platform-win32` via `wrappers` | CI / supply-chain check | `EmbarkStudios/cargo-deny-action@v2` (`cargo deny check`) | ❌ Wave 0 |
| FOUND-02 | `SafeInputController` releases all held keys in LIFO order on normal completion, `Stop`, `Pause`, `FocusLost`, and caught panic unwinds | unit | `cargo test -p prism-core safe_input` | ❌ Wave 0 |
| FOUND-02 | Atomic TOML `ConfigStore` persists/reloads profiles cleanly under `%APPDATA%/PrismMacro/profiles/` and switches to `./portable/profiles/` when `portable.flag` exists | unit | `cargo test -p prism-core config_store` | ❌ Wave 0 |
| FOUND-02 | Short deterministic dry-run scenario produces canonical `(virtual_ms, action)` JSON trace locked by `insta` golden snapshot | snapshot | `cargo test -p prism-sim-harness --test trace_snapshots` | ❌ Wave 0 |
| FOUND-02 | Seeded 12-hour (`43_200_000 ms`) `VirtualClock` chaos soak test (mid-hold `Stop`, `Pause`/`Resume`, `FocusLost`, caught panic) completes with 0 stuck keys, bounded states, deterministic trace hash, and exercises `StubGatherStrategy` with zero ML deps | soak / integration | `cargo test -p prism-sim-harness --test soak_12h` | ❌ Wave 0 |
| FOUND-02 | `prism-sim` CLI runs named scenarios and outputs valid canonical JSON timeline | CLI smoke | `cargo run -p prism-sim-harness --bin prism-sim -- --scenario quick-gather` | ❌ Wave 0 |
| FOUND-04 | `ts-rs` generated files in `src/types/generated/` match current Rust `prism-protocol` DTOs with zero drift (CRLF-normalized) | contract | `cargo test -p prism-protocol ts_bindings_are_up_to_date` | ❌ Wave 0 |
| FOUND-04 | Thin `src/lib/ipc.ts` wrapper handles `Result<T, IpcError>` and `prism://snapshot` / `prism://log` via `mockIPC(..., { shouldMockEvents: true })` | unit (Vitest) | `pnpm test --run src/test/ipc.test.ts` | ❌ Wave 0 |
| FOUND-04 | 7-section dark-mode desktop shell renders all nav sections, dispatches Start/Pause/Stop IPC commands, updates live `EngineSnapshot` status, and enforces capped log ring buffer headlessly | component (Vitest) | `pnpm test --run src/test/App.test.tsx` | ❌ Wave 0 |

### Sampling Rate
- **Per task commit:** Run the task's targeted Rust crate test (`cargo test -p <crate>`) or Vitest file (`pnpm test --run <file>`) — executes in `< 5s`.
- **Per wave merge:** Run pure-crate Rust tests + Clippy + `pnpm typecheck && pnpm test --run` — executes in `< 20s`.
- **Phase gate:** Full Windows workspace `pnpm typecheck && pnpm test --run && pnpm build && cargo test --workspace && cargo clippy --workspace --all-targets -- -D warnings` + `prism-sim` CLI smoke test before `/gsd-verify-work`.

### Wave 0 Gaps
Because Phase 1 is a greenfield repository, all test scaffolding is created in Wave 0 / Wave 1 alongside the workspace skeleton (following TDD red→green per `workflow.tdd_mode: true`):
- [ ] Root `Cargo.toml`, `.cargo/config.toml`, `clippy.toml`, `deny.toml`, `.gitattributes`
- [ ] `crates/prism-sim-harness/tests/safety_boundaries.rs` — covers `FOUND-01` (Layer 1)
- [ ] `crates/prism-sim-harness/tests/trace_snapshots.rs` & `soak_12h.rs` — covers `FOUND-02`
- [ ] `crates/prism-protocol/tests/ts_drift.rs` — covers `FOUND-04` (`ts-rs` drift check)
- [ ] `vitest.config.ts`, `src/test/setup.ts`, `src/test/ipc.test.ts`, `src/test/App.test.tsx` — covers `FOUND-04` (headless UI + `mockIPC`)
- [ ] `.github/workflows/ci.yml` — enforces all 3 safety layers, dual-OS Rust tests, and Vitest on every push/PR

## Security Domain

> Enabled via `.planning/config.json` (`security_enforcement: true`, `security_asvs_level: 3`).

### Applicable ASVS Categories

| ASVS Category | Applies | Standard Control |
|---------------|---------|-----------------|
| V2 Authentication | No | Local standalone desktop utility with zero accounts, remote auth, or telemetry |
| V3 Session Management | No | No web/server sessions |
| V4 Access Control | Yes (OS Privilege & Tauri Capabilities) | Standard user integrity (`asInvoker`, never elevated); least-privilege Tauri v2 `src-tauri/capabilities/default.json` (`core:default`, `log:default` only); strict external-only safety boundary (`FOUND-01`) |
| V5 Input Validation | Yes | Strict profile name validation (`^[A-Za-z0-9_-]{1,64}$`) preventing path traversal in `ConfigStore`; typed `serde` deserialization of IPC commands & TOML profiles; structured `IpcError` sanitization (never leak raw panic/stack traces as unvalidated strings) |
| V6 Cryptography | Yes (Hashing / PRNG only) | Standard `sha2` (`0.11.3`) for trace integrity hashes and `rand_chacha` (`0.10.1`) for seeded simulation — never hand-roll hash/PRNG primitives |

### Known Threat Patterns for Tauri v2 + External Windows Desktop Macro

| Pattern | STRIDE | Standard Mitigation |
|---------|--------|---------------------|
| Anti-cheat / keylogger API leakage (`SetWindowsHookEx`, `ReadProcessMemory`, `interception.sys`, DLL injection) | Tampering / Elevation of Privilege | 3-layer CI + local enforcement (`safety_boundaries.rs` + `clippy.toml` + `deny.toml` `wrappers`) blocking banned APIs/crates |
| Path traversal via profile name (`../../Windows/...`) in TOML `ConfigStore` | Tampering | Strict alphanumeric/dash/underscore filename allowlist + canonicalized write strictly inside resolved `profiles/` directory |
| Corrupt partial config writes on crash or power loss | Denial of Service / Tampering | Atomic `tempfile::NamedTempFile::new_in` + `sync_all()` + `persist()` rename |
| Stuck OS keys or focus-loss input leakage during crash/interruption | Denial of Service / Tampering | Single-writer `SafeInputController` LIFO held-key ledger + `Clock::sleep_interruptible` + `Drop` release-all verified across 12-hour chaos soak |
| Excessive WebView privileges or arbitrary shell execution from frontend | Elevation of Privilege | Tauri v2 least-privilege `capabilities/default.json` (no `shell:allow-open`/`fs` plugins exposed to JS); all storage/engine actions mediated by typed Rust commands |
| Untrusted npm postinstall supply-chain script execution | Tampering | `pnpm` v10 default lifecycle script blocking + committed `pnpm-lock.yaml` + `cargo-deny` `[sources]` unknown registry/git denial |

## Sources

### Primary (HIGH confidence)
- Context7 `/tauri-apps/tauri-docs` — Verified Tauri v2 `mockIPC` (`shouldMockEvents: true`), `clearMocks`, `jsdom` `window.crypto.getRandomValues` shim, `emit`/`listen` vs unsupported `emitTo`, `capabilities/default.json` (`core:default`, `log:default`), `tauri.conf.json` v2 schema, and `tauri-plugin-log` setup.
- Context7 `/aleph-alpha/ts-rs` — Verified `ts-rs` v12 `TS` derive, `TS_RS_EXPORT_DIR`, `TS_RS_LARGE_INT = "number"`, `Config::from_env().with_out_dir(...)`, and `TS::export_all`.
- Context7 `/websites/embarkstudios_github_io_cargo-deny` — Verified `deny.toml` v2 schema (`[graph]`, `[advisories]`, `[bans] deny = [{ crate, wrappers }]`, `[licenses]`, `[sources]`).
- Context7 `/mitsuhiko/insta` — Verified `insta` `json` feature (`assert_json_snapshot!`) and `INSTA_UPDATE` workflow.
- Context7 `/websites/ui_shadcn` & `.agents/skills/shadcn/SKILL.md` + `rules/base-vs-radix.md` — Verified shadcn/ui Vite + Tailwind CSS v4 + Base UI setup (`render` prop, `nativeButton`, `data-icon`, semantic tokens, `components.json`).
- Local environment probe (`pwsh`) — Verified `rustc 1.100.1`, `cargo 1.100.1`, `node v24.22.3`, `pnpm 10.26.1`, `WebView2 159.0.4402.78`, `Visual Studio 18 VC`, `cargo-tauri 2.9.6`, and absence of local `cargo-deny` / `cargo-insta`.
- Project canonical docs (`.planning/research/STACK.md`, `ARCHITECTURE.md`, `PITFALLS.md`, `SUMMARY.md`, `01-CONTEXT.md`, `REQUIREMENTS.md`, `ROADMAP.md`, `GEMINI.md`).

### Secondary (MEDIUM confidence)
- `search_web` against `crates.io`, `docs.rs`, `npmjs.com`, `rust-lang.org`, `tauri.app`, `github.com` — Verified `windows` `0.101.0` MSRV `1.85.0`, `tokio-util 0.7.20`, `tempfile 3.27.0`, `clap 4.6.10`, `rand 0.10.5`, `rand_chacha 0.10.1`, `sha2 0.11.3`, `cargo_metadata 0.23.1`, `@vitejs/plugin-react 6.4.0`, `@base-ui/react 1.10.0`, `clsx 2.1.1`, `tailwind-merge 3.7.3`, `class-variance-authority 0.7.1`, `tw-animate-css 1.4.0`, `clippy.toml` `allow-unwrap-in-tests` + `disallowed-methods`, `tauri-plugin-single-instance` desktop setup, and `EmbarkStudios/cargo-deny-action@v2`.

### Tertiary (LOW confidence)
- None.

## Metadata

**Confidence breakdown:**
- Standard stack: HIGH — Core versions cross-verified against Context7 official docs, `STACK.md` live audit, and local toolchain probe (`rustc 1.100.1`, `pnpm 10.26.1`, `node v24.22.3`).
- Architecture: HIGH — Hexagonal 7-crate `prism-*` workspace, RAII `SafeInputController`, fault-injecting `VirtualClock`, atomic `ConfigStore`, and Tauri v2 IPC/mockIPC boundaries follow locked decisions (D-01–D-16) and verified official APIs.
- Pitfalls: HIGH — All 8 Phase 1 gotchas (transitive `windows-sys`, `ts-rs` `bigint`, Windows CRLF drift, `generate_context!()` icons/`dist/`, Ubuntu `src-tauri` exclusion, `--dry-run` single-instance, `jsdom` WebCrypto, `cargo-deny` licenses) are grounded in verified tool behavior.

**Research date:** 2026-12-30
**Valid until:** 2027-01-29 (30 days — stable Rust/Tauri v2/React 19/Tailwind v4 ecosystem)
