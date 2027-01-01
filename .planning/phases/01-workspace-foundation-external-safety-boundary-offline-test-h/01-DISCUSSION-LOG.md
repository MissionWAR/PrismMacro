# Phase 1: Workspace Foundation, External Safety Boundary & Offline Test Harness - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md — this log preserves the alternatives considered.

**Date:** 2026-12-30
**Phase:** 01-Workspace Foundation, External Safety Boundary & Offline Test Harness
**Areas discussed:** Workspace naming & layout, External safety enforcement & CI, Offline simulator & dry-run surface, Phase 1 desktop shell & config storage

---

## Workspace naming & layout

### Q1: How should Rust crates, app identifiers, and data directories be named?

| Option | Description | Selected |
|--------|-------------|----------|
| `prism-*` everywhere | Rename crates to `prism-core`, `prism-vision`, `prism-ports`, etc., app ID `com.prismmacro.app`, and `%APPDATA%/PrismMacro` to match the Prism Macro brand | ✓ |
| Keep `bss-*` for Rust crates, Prism Macro for app/UI | Keep `bss-core`, `bss-vision` matching the research docs while branding the installer, window title, and `%APPDATA%/PrismMacro` as Prism Macro | |
| You decide | Pick whichever is cleanest and most consistent across crates and docs | |

**User's choice:** `prism-*` everywhere
**Notes:** Aligns all crates, bundle ID, and AppData paths with the locked Prism Macro brand.

### Q2: Which top-level repository layout do you prefer?

| Option | Description | Selected |
|--------|-------------|----------|
| Standard Tauri root layout | Root `package.json` + `src/` (React/TS) + `src-tauri/` (Tauri host) + `crates/` (pure Rust crates) + `data/` + `tests/fixtures/` | ✓ |
| Separated `ui/` folder | Put `package.json` and React app inside `ui/` alongside `crates/` and `src-tauri/` | |
| You decide | Pick the cleanest layout for Tauri v2 + Cargo workspace | |

**User's choice:** Standard Tauri root layout
**Notes:** Zero friction with `@tauri-apps/cli`, shadcn/ui, Vite, and `tauri-action`.

### Q3: Which package manager should Prism Macro use for the React/TypeScript frontend?

| Option | Description | Selected |
|--------|-------------|----------|
| `pnpm` | Faster installs, strict dependency isolation, and smaller disk footprint (`pnpm-lock.yaml` + `packageManager` field) | ✓ |
| `npm` | Built into every Node.js install with zero extra setup for casual contributors | |
| You decide | Pick whichever works cleanest on Windows + GitHub Actions | |

**User's choice:** `pnpm`
**Notes:** Standardized with `pnpm-lock.yaml` and root `packageManager` field.

### Q4: How should `ts-rs` generated TypeScript IPC types be managed in the repo?

| Option | Description | Selected |
|--------|-------------|----------|
| Commit generated bindings + drift check | Export `ts-rs` files into `src/types/generated/` and commit them so frontend devs and Vitest run without needing Rust installed, while CI checks for stale bindings | ✓ |
| Gitignore and regenerate on build | Keep `src/types/generated/` out of git and require `cargo test` before running Vitest or Vite builds | |
| You decide | Pick the cleanest workflow for offline UI + Rust CI | |

**User's choice:** Commit generated bindings + drift check
**Notes:** Allows frontend-only tests and development without Rust installed while preventing DTO drift.

---

## External safety enforcement & CI

### Q1: Should GitHub Actions CI be set up in Phase 1 alongside local safety checks?

| Option | Description | Selected |
|--------|-------------|----------|
| Local `cargo test` + GitHub Actions CI in Phase 1 | Wire boundary/safety tests locally AND add `.github/workflows/ci.yml` now so every push/PR enforces safety, offline tests, and frontend Vitest from day one | ✓ |
| Local tests only in Phase 1 | Implement all safety boundary tests inside `cargo test` and Clippy now, and defer GitHub Actions CI setup to a later phase | |
| You decide | Pick the right balance for Phase 1 velocity and guardrails | |

**User's choice:** Local `cargo test` + GitHub Actions CI in Phase 1
**Notes:** Enforces safety and offline checks automatically on every push/PR from the start.

### Q2: Which enforcement layers should back the 100% external safety boundary?

| Option | Description | Selected |
|--------|-------------|----------|
| Full 3-layer guardrail | (1) Built-in `cargo test` scanning Cargo metadata & source for banned APIs/Win32 leaks, (2) Clippy workspace lints (`deny unwrap_used` + disallowed raw sleeps/hooks), and (3) `deny.toml` (`cargo-deny`) in CI for banned crates/licenses/advisories | ✓ |
| 2-layer built-in only | Built-in `cargo test` metadata+source audit + Clippy lints only | |
| You decide | Pick the strictest guardrail that stays frictionless locally | |

**User's choice:** Full 3-layer guardrail
**Notes:** Combines local Rust tests, Clippy workspace lints, and `cargo-deny` supply-chain checks in CI.

### Q3: Which runner matrix should GitHub Actions CI use?

| Option | Description | Selected |
|--------|-------------|----------|
| Dual Linux + Windows matrix | Run pure core/vision/sim/UI checks + `cargo-deny` on fast `ubuntu-latest` (physically proving OS independence) AND full workspace + Tauri host compile/tests on `windows-latest` | ✓ |
| Windows-only CI | Run all Rust, safety, and frontend checks on `windows-latest` only | |
| You decide | Pick what gives strongest guarantee with reasonable CI speed | |

**User's choice:** Dual Linux + Windows matrix
**Notes:** `ubuntu-latest` physically proves pure crates have zero Windows coupling.

### Q4: Should the automated boundary suite also enforce zero ML/AI/OpenCV dependencies in default v1 builds?

| Option | Description | Selected |
|--------|-------------|----------|
| Yes — single unified boundary suite | Enforce three hard rules together: (1) zero Win32/UI crates in core/vision/ports/protocol/plugins-api, (2) zero memory/DLL/hook/driver crates or APIs repo-wide (Win32 allowlisted strictly to `prism-platform-win32`), and (3) zero ML/AI/OpenCV crates in default v1 builds | ✓ |
| Safety-only in audit | Only audit banned anti-cheat/hook/memory APIs and Win32 isolation; check lightweight plugin seam manually | |
| You decide | Pick what gives strongest regression protection | |

**User's choice:** Yes — single unified boundary suite
**Notes:** Protects both `FOUND-01` and Success Criterion #4 in one automated gate.

---

## Offline simulator & dry-run surface

### Q1: How should the offline simulator and dry-run runner be exposed?

| Option | Description | Selected |
|--------|-------------|----------|
| Library + CLI + `--dry-run` app flag | Use `prism-sim-harness` in `cargo test`, ship a thin `prism-sim` CLI (runs named scenarios & dumps JSON timelines), and support `--dry-run` on the Tauri app so UI/E2E runs without Roblox | ✓ |
| Library + `--dry-run` app flag (no separate CLI) | Keep soak tests in `cargo test` and add `--dry-run` to the desktop app | |
| `cargo test` library only | Keep `prism-sim-harness` purely as a test crate in Phase 1 | |
| You decide | Pick the cleanest dry-run surface for offline verification | |

**User's choice:** Library + CLI + `--dry-run` app flag
**Notes:** Gives programmatic tests, CLI trace inspection, and desktop UI dry-run execution from Phase 1.

### Q2: Which fault scenarios should Phase 1's 12-hour soak test exercise?

| Option | Description | Selected |
|--------|-------------|----------|
| Full chaos matrix | Inject mid-hold Stop, Pause/Resume, simulated Roblox window focus-loss, and caught panic unwinds across a seeded 12-hour virtual run, asserting zero stuck keys after every interruption | ✓ |
| Core lifecycle only | Test normal 12-hour run plus mid-hold Stop, Pause/Resume, and panic unwind; defer focus-loss interruption tests to Phase 5 | |
| You decide | Pick the right coverage for `SafeInputController` in Phase 1 | |

**User's choice:** Full chaos matrix
**Notes:** Exercises every interruption path that could leave keys stuck held down.

### Q3: How should `RecordingInputDriver` timelines be verified in tests?

| Option | Description | Selected |
|--------|-------------|----------|
| Seeded deterministic traces + `insta` golden snapshots | `RecordingInputDriver` logs canonical `(virtual_ms, action)` JSON traces; short scenario traces are snapshot-tested with `insta` while the 12-hour soak asserts structural invariants (0 stuck keys, bounded state counts, deterministic hash) and prints its seed on failure | ✓ |
| Structural invariants only (no golden snapshots yet) | Assert zero stuck keys and state invariants without committing `insta` timeline snapshots until Phase 4 | |
| You decide | Pick the best regression testing balance for Phase 1 | |

**User's choice:** Seeded deterministic traces + `insta` golden snapshots
**Notes:** Prevents oversized soak snapshots while guaranteeing 1:1 seed reproducibility and golden regression diffs on short scenarios.

### Q4: How far should Phase 1 build out the `GatherStrategy` plugin seam?

| Option | Description | Selected |
|--------|-------------|----------|
| Versioned traits + dry-run stub strategy | Ship `GatherStrategy` and `VisionExtension` traits in `prism-plugins-api` (returning movement intents only, never owning `InputDriver`), plus a lightweight `StubGatherStrategy` wired into the Phase 1 engine/soak proving zero ML/AI overhead | ✓ |
| Traits only (no runtime registration yet) | Define `GatherStrategy` and `VisionExtension` traits in `prism-plugins-api` with compile-only tests | |
| You decide | Pick what best validates the plugin seam in Phase 1 | |

**User's choice:** Versioned traits + dry-run stub strategy
**Notes:** Proves the plugin seam end-to-end inside the Phase 1 engine and soak harness.

---

## Phase 1 desktop shell & config storage

### Q1: What should the Phase 1 desktop shell render and wire up?

| Option | Description | Selected |
|--------|-------------|----------|
| Thin vertical-slice shell | Dark-mode Prism Macro sidebar skeleton (Dashboard, Gather, Quests, Recovery, Calibration, Logs, Settings) with working Start/Pause/Stop controls, live dry-run `EngineSnapshot` status, and capped log stream — full polish & forms stay in Phase 7 | ✓ |
| Minimal IPC contract screen | Single basic diagnostic screen proving Start/Pause/Stop commands, snapshot/log events, and Vitest `mockIPC` wiring | |
| You decide | Pick the right balance between early end-to-end validation and avoiding Phase 7 rework | |

**User's choice:** Thin vertical-slice shell
**Notes:** Validates the real navigation shell and live IPC stream early without prematurely building Phase 7 views.

### Q2: Where should Prism Macro store user configuration and TOML profiles?

| Option | Description | Selected |
|--------|-------------|----------|
| `%APPDATA%/PrismMacro` + optional portable mode | Default to `%APPDATA%/PrismMacro/profiles/` with atomic writes, and auto-switch to a local `./portable/` folder if a `portable.flag` file exists next to the executable | ✓ |
| `%APPDATA%/PrismMacro` only | Always store TOML profiles under `%APPDATA%/PrismMacro/profiles/` with atomic writes | |
| You decide | Pick the cleanest config storage strategy for public Windows users | |

**User's choice:** `%APPDATA%/PrismMacro` + optional portable mode
**Notes:** Supports standard installer users while giving power users and isolated test runs clean portable storage.

### Q3: How should IPC errors and event streams be typed across Rust and TypeScript?

| Option | Description | Selected |
|--------|-------------|----------|
| Structured `IpcError` + namespaced event channels | All Tauri commands return `Result<T, IpcError>` (code + user-friendly message + details, exported via `ts-rs`), with `prism://snapshot` (throttled ≤10Hz) and `prism://log` events wrapped behind `src/lib/ipc.ts` | ✓ |
| Simple string errors + flat event names | Return `Result<T, String>` from commands and use plain event names (`snapshot`, `log`) | |
| You decide | Pick the cleanest IPC contract for Phases 1 through 7 | |

**User's choice:** Structured `IpcError` + namespaced event channels
**Notes:** Clean, stable contract for Phases 1–7 and headless `mockIPC` tests.

### Q4: Which `shadcn/ui` component primitive layer should Phase 1 initialize?

| Option | Description | Selected |
|--------|-------------|----------|
| Base UI (`shadcn/ui` default) | Official `shadcn/ui` default for React 19 + Tailwind v4 with clean accessibility, zero `forwardRef` boilerplate, and active upstream maintenance | ✓ |
| Radix UI (`-b radix`) | Traditional `shadcn/ui` primitive ecosystem with broadest existing community examples and familiarity | |
| You decide | Pick whichever integrates cleanest with React 19 + Tailwind v4 + Vitest jsdom | |

**User's choice:** Base UI (`shadcn/ui` default)
**Notes:** Matches the modern React 19 + Tailwind v4 `shadcn/ui` default.

---

## the agent's Discretion

- Exact workspace crate versions aligned with `.planning/research/STACK.md`
- `clippy.toml` and `deny.toml` allowlist details
- Internal module layout inside each `prism-*` crate
- Vitest `jsdom` WebCrypto shim setup and Phase 1 sidebar skeleton visual styling

## Deferred Ideas

None — discussion stayed within Phase 1 scope.
