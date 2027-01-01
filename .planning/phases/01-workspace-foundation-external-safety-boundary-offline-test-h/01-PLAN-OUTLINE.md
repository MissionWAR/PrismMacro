# Phase 01 Plan Outline — Workspace Foundation, External Safety Boundary & Offline Test Harness

**Phase:** `01-workspace-foundation-external-safety-boundary-offline-test-h`
**Mode:** MVP + Walking Skeleton (`WALKING_SKELETON=true`, `TRACER_MODE=true`) · TDD (`tdd_mode=true`) · Fine Granularity
**Plans:** 10 plans across 7 waves
**Requirements:** `FOUND-01`, `FOUND-02`, `FOUND-04`
**Walking Skeleton Producer:** Plan `01-01` emits `01-SKELETON.md` alongside `01-01-PLAN.md`

---

## Plan Decomposition Table

| Plan ID | Objective | Wave | Depends On | Requirements |
|---------|-----------|------|------------|--------------|
| 01-01 | Establish Hexagonal Cargo workspace spine, safety guardrail configs (`clippy.toml`, `deny.toml`), pure port/vision/plugin/Win32-stub crates & Walking Skeleton contract (`01-SKELETON.md`) | 1 | none | FOUND-01, FOUND-02 |
| 01-02 | Initialize `pnpm`, Vite 8, React 19, Tailwind v4 dark OKLCH theme, `shadcn/ui` Base UI primitives & Vitest `jsdom`/`mockIPC` harness | 1 | none | FOUND-04 |
| 01-03 | Implement `prism-protocol` shared IPC DTOs, `ts-rs` TypeScript export (`src/types/generated/`) & CRLF-normalized drift guard | 2 | 01-01 | FOUND-04 |
| 01-04 | Implement `prism-core` RAII `SafeInputController` (LIFO held-key ledger + `Drop` cleanup) & Lifecycle/Gameplay `EngineRunner` wired to `StubGatherStrategy` | 3 | 01-01, 01-03 | FOUND-02 |
| 01-05 | Implement typed frontend IPC wrapper (`src/lib/ipc.ts`), Zustand snapshot & 500-entry FIFO log ring-buffer store (`macroStore.ts`) & `mockIPC` contract tests | 3 | 01-02, 01-03 | FOUND-04 |
| 01-06 | Implement `prism-core` atomic TOML `ConfigStore` with `%APPDATA%/PrismMacro/profiles/`, `portable.flag` override & path-traversal profile-name guard | 4 | 01-04 | FOUND-02 |
| 01-07 | Build dark-mode 7-section desktop shell (`App.tsx`, sidebar, transport controls, live snapshot, capped log stream, error/deferred states) & headless Vitest UI suite | 4 | 01-02, 01-05 | FOUND-04 |
| 01-08 | Build `prism-sim-harness` fault-injecting `VirtualClock`, `RecordingInputDriver`, `prism-sim` CLI, `insta` golden trace snapshots & seeded 12-hour chaos soak test | 5 | 01-04, 01-06 | FOUND-02 |
| 01-09 | Wire Tauri v2 desktop composition root (`src-tauri/`, `com.prismmacro.app`, `--dry-run`, `<= 10 Hz` `prism://snapshot` & `prism://log`, `Result<T, IpcError>` commands) | 6 | 01-06, 01-07, 01-08 | FOUND-01, FOUND-02, FOUND-04 |
| 01-10 | Implement Layer 1 `cargo_metadata`/source safety boundary suite (`safety_boundaries.rs`) & dual-OS GitHub Actions CI (`.github/workflows/ci.yml`) with full-workspace verification | 7 | 01-08, 01-09 | FOUND-01, FOUND-02, FOUND-04 |

---

## Per-Plan Scope & Coordination

### Plan `01-01` — Walking Skeleton Cargo Workspace, Hexagonal Port Spine & Guardrail Configs
- **Type:** `execute` (leads with `type="tracer"` task proving workspace compilation, Clippy guardrails, and an end-to-end `StubGatherStrategy` intent cycle over `prism-ports`)
- **Produces `01-SKELETON.md`:** **Yes** (emits `01-SKELETON.md` recording Phase 1 architectural backbone decisions for Phases 1–8)
- **Assigned Threat IDs:** `T-01-01`..`T-01-03` (plus reserved `T-01-SC`)
- **Key `files_modified`:** `Cargo.toml`, `.cargo/config.toml`, `clippy.toml`, `deny.toml`, `.gitattributes`, `data/.gitkeep`, `tests/fixtures/.gitkeep`, `crates/prism-ports/Cargo.toml`, `crates/prism-ports/src/lib.rs`, `crates/prism-vision/Cargo.toml`, `crates/prism-vision/src/lib.rs`, `crates/prism-plugins-api/Cargo.toml`, `crates/prism-plugins-api/src/lib.rs`, `crates/prism-platform-win32/Cargo.toml`, `crates/prism-platform-win32/src/lib.rs`
- **Covered Decisions:** `D-01` (`prism-*` crates, costly reversibility noted), `D-02` (workspace root layout, costly reversibility noted), `D-06` (Clippy `unwrap_used`/`disallowed_methods` + `deny.toml` v2 layers), `D-08` (`wrappers = ["prism-platform-win32"]`, zero ML/AI/hook/memory crates), `D-12` (versioned `GatherStrategy`/`VisionExtension` traits + `StubGatherStrategy`, zero `InputDriver` access)
- **Coordination Notes:** Sets `[workspace] members = ["crates/*"]` so Wave 2–5 crates auto-join without editing `Cargo.toml`; sets `TS_RS_EXPORT_DIR = "src/types/generated"` and `TS_RS_LARGE_INT = "number"` in `.cargo/config.toml`; puts all workspace crate dependencies in `[workspace.dependencies]` and `[workspace.lints.clippy]`.

### Plan `01-02` — Frontend Toolchain, Tailwind v4 Dark Theme, shadcn/ui Base UI & Vitest Setup
- **Type:** `execute` (runs in Wave 1 parallel with `01-01` — zero Rust/Cargo overlap)
- **Produces `01-SKELETON.md`:** No
- **Assigned Threat IDs:** `T-01-04`..`T-01-05` (plus reserved `T-01-SC`)
- **Key `files_modified`:** `package.json`, `pnpm-lock.yaml`, `vite.config.ts`, `vitest.config.ts`, `tsconfig.json`, `tsconfig.app.json`, `tsconfig.node.json`, `components.json`, `index.html`, `src/index.css`, `src/lib/utils.ts`, `src/components/ui/button.tsx`, `src/components/ui/badge.tsx`, `src/components/ui/card.tsx`, `src/components/ui/separator.tsx`, `src/components/ui/scroll-area.tsx`, `src/components/ui/alert.tsx`, `src/components/ui/empty.tsx`, `src/test/setup.ts`
- **Covered Decisions:** `D-02` (root `package.json` + `src/`), `D-03` (`pnpm` + `pnpm-lock.yaml` + root `packageManager`), `D-16` (`shadcn/ui` Base UI preset `base-nova` for React 19 + Tailwind CSS v4)
- **Coordination Notes:** Applies exact `01-UI-SPEC.md` dark OKLCH palette (`#111318`, `#181B22`, `#E5A93B`, `#F05D5E`, `class="dark"`, `color-scheme: dark`), initializes Vitest `jsdom` with Node `randomFillSync` WebCrypto `getRandomValues` shim + `clearMocks()` in `afterEach`, and re-enumerates installed shadcn components per UI checker Dimension 7.

### Plan `01-03` — `prism-protocol` Shared IPC DTOs, `ts-rs` Export & Drift Check
- **Type:** `tdd` (RED → GREEN → REFACTOR for DTO serialization contract + zero-drift `ts-rs` generation)
- **Produces `01-SKELETON.md`:** No
- **Assigned Threat IDs:** `T-01-06`..`T-01-07` (plus reserved `T-01-SC`)
- **Key `files_modified`:** `crates/prism-protocol/Cargo.toml`, `crates/prism-protocol/src/lib.rs`, `crates/prism-protocol/tests/ts_drift.rs`, `src/types/generated/*.ts`
- **Covered Decisions:** `D-01` (`prism-protocol` naming), `D-04` (committed `src/types/generated/` + automated drift test), `D-15` (structured `IpcError { code, message, details }`, `EngineSnapshot`, `LogEvent`, `AppConfig`, costly reversibility noted)
- **Coordination Notes:** Ensures `TS_RS_LARGE_INT = "number"` prevents `bigint` mismatches against Tauri JSON IPC; normalizes `\r\n` → `\n` in `ts_drift.rs`; gates regeneration behind `UPDATE_TS_BINDINGS=1` so plain `cargo test` never silently mutates committed bindings. Unlocks both Wave 3 Rust (`01-04`) and Wave 3 TypeScript (`01-05`).

### Plan `01-04` — `prism-core` `SafeInputController` & Lifecycle/Gameplay `EngineRunner`
- **Type:** `tdd` (RED → GREEN → REFACTOR for RAII LIFO held-key safety & FSM transitions)
- **Produces `01-SKELETON.md`:** No
- **Assigned Threat IDs:** `T-01-08`..`T-01-10` (plus reserved `T-01-SC`)
- **Key `files_modified`:** `crates/prism-core/Cargo.toml`, `crates/prism-core/src/lib.rs`, `crates/prism-core/src/input.rs`, `crates/prism-core/src/engine.rs`
- **Covered Decisions:** `D-01` (`prism-core`), `D-10` (`SafeInputController` zero-stuck-key guarantee across Stop/Pause/FocusLost/Drop/panic unwinds), `D-12` (wires `StubGatherStrategy` bounded intents through `SafeInputController` with zero ML runtime allocations)
- **Coordination Notes:** Sole owner of `InputDriver` inside `SafeInputController`; all sleeps go through `Clock::sleep_interruptible` (zero `std::thread::sleep`); inherits `[lints] workspace = true`. Runs in Wave 3 parallel with `01-05`.

### Plan `01-05` — Typed Frontend IPC Client (`src/lib/ipc.ts`) & Zustand Snapshot/Log Store
- **Type:** `tdd` (RED → GREEN → REFACTOR for `Result<T, IpcError>` normalization, event listeners, and 500-entry FIFO log ring buffer)
- **Produces `01-SKELETON.md`:** No
- **Assigned Threat IDs:** `T-01-11`..`T-01-12` (plus reserved `T-01-SC`)
- **Key `files_modified`:** `src/lib/ipc.ts`, `src/store/macroStore.ts`, `src/test/ipc.test.ts`
- **Covered Decisions:** `D-04` (imports strictly from `@/types/generated/*`), `D-15` (thin `src/lib/ipc.ts`, `prism://snapshot`, `prism://log`, headless Vitest `mockIPC(..., { shouldMockEvents: true })`)
- **Coordination Notes:** Sole frontend module importing `@tauri-apps/api/core` and `@tauri-apps/api/event`; enforces `MAX_LOG_ENTRIES = 500` FIFO eviction and atomic selector ergonomics (`vercel-react-best-practices` `rerender-derived-state`). Runs in Wave 3 parallel with `01-04`.

### Plan `01-06` — `prism-core` Atomic TOML `ConfigStore` & `portable.flag` Precedence
- **Type:** `tdd` (RED → GREEN → REFACTOR for atomic Windows-safe persistence, `portable.flag` override, and path-traversal rejection)
- **Produces `01-SKELETON.md`:** No
- **Assigned Threat IDs:** `T-01-13`..`T-01-14` (plus reserved `T-01-SC`)
- **Key `files_modified`:** `crates/prism-core/src/config.rs`, `crates/prism-core/src/lib.rs` (exports `pub mod config;`)
- **Covered Decisions:** `D-01` (`%APPDATA%/PrismMacro`), `D-14` (atomic TOML via `tempfile::NamedTempFile::new_in` + `sync_all` + `persist`, `portable.flag` override to `./portable/profiles/`, costly reversibility noted)
- **Coordination Notes:** Validates profile names strictly against `^[A-Za-z0-9_-]{1,64}$` to block `..`, `/`, `\`, and NUL traversal; supports explicit directory override for deterministic offline tests. Runs in Wave 4 parallel with `01-07`.

### Plan `01-07` — Dark-Mode 7-Section Desktop Shell & Headless Vitest Component Suite
- **Type:** `execute` (UI shell & interaction verification implementing `01-UI-SPEC.md` and `shadcn` Base UI rules)
- **Produces `01-SKELETON.md`:** No
- **Assigned Threat IDs:** `T-01-15`..`T-01-16` (plus reserved `T-01-SC`)
- **Key `files_modified`:** `src/main.tsx`, `src/App.tsx`, `src/components/SidebarNav.tsx`, `src/components/ControlBar.tsx`, `src/components/StatusSummary.tsx`, `src/components/LogStream.tsx`, `src/components/IpcErrorAlert.tsx`, `src/components/DeferredSectionCard.tsx`, `src/test/App.test.tsx`
- **Covered Decisions:** `D-13` (7-section sidebar `Dashboard`, `Gather`, `Quests`, `Recovery`, `Calibration`, `Logs`, `Settings`, Start/Pause/Resume/Stop controls, live `EngineSnapshot` status, capped live log stream), `D-15` (routes all backend actions through `src/lib/ipc.ts`), `D-16` (shadcn Base UI `render` prop, `data-icon="inline-start"`, `flex`/`gap-*`, semantic tokens only)
- **Coordination Notes:** Verifies all 8 covered `01-UI-SPEC.md` `## UI Considerations` categories (`empty`, `loading`, `error`, `populated`, `partial`, `overflow`, `zero-one-many`, `long-text`) in `src/test/App.test.tsx`, documents the 2 dismissed static-chrome items, and carries the `800×560` / 10 Hz `tabular-nums` visual backstop (`verification: backstop`). Runs in Wave 4 parallel with `01-06`.

### Plan `01-08` — `prism-sim-harness` Simulator, `prism-sim` CLI, `insta` Snapshots & 12-Hour Chaos Soak
- **Type:** `tdd` (RED → GREEN → REFACTOR for deterministic fault-injecting `VirtualClock`, canonical `(virtual_ms, action)` traces, and 12-hour soak invariants)
- **Produces `01-SKELETON.md`:** No
- **Assigned Threat IDs:** `T-01-17`..`T-01-18` (plus reserved `T-01-SC`)
- **Key `files_modified`:** `crates/prism-sim-harness/Cargo.toml`, `crates/prism-sim-harness/src/lib.rs`, `crates/prism-sim-harness/src/bin/prism_sim.rs`, `crates/prism-sim-harness/tests/trace_snapshots.rs`, `crates/prism-sim-harness/tests/soak_12h.rs`, `crates/prism-sim-harness/tests/snapshots/*.snap`
- **Covered Decisions:** `D-09` (`prism-sim-harness` lib + `prism-sim` CLI outputting JSON timelines), `D-10` (seeded `ChaCha8Rng` chaos matrix: mid-hold Stop, Pause/Resume, FocusLost, caught panic unwinds, 0 stuck keys), `D-11` (`insta` golden JSON snapshots for short scenarios + structural invariants, deterministic SHA-256 hash & PRNG seed logging for 12-hour `43_200_000 ms` soak), `D-12` (`StubGatherStrategy` exercised across full 12-hour soak)
- **Coordination Notes:** Exposes `RecordingInputDriver::handle()` (`Arc<Mutex<RecorderState>>`) so post-panic `catch_unwind` tests assert `held_keys().is_empty()` and LIFO `KeyUp` traces; includes `cargo_metadata` in `[dev-dependencies]` ready for Plan `01-10`.

### Plan `01-09` — Tauri v2 Desktop Composition Root (`src-tauri/`) & `--dry-run` Host Wiring
- **Type:** `execute` (composition root wiring React `dist/`, `MacroSupervisor`, `--dry-run` simulator adapter, and `ConfigStore`)
- **Produces `01-SKELETON.md`:** No
- **Assigned Threat IDs:** `T-01-19`..`T-01-21` (plus reserved `T-01-SC`)
- **Key `files_modified`:** `Cargo.toml` (adds `"src-tauri"` to `[workspace] members`), `src-tauri/Cargo.toml`, `src-tauri/build.rs`, `src-tauri/tauri.conf.json`, `src-tauri/capabilities/default.json`, `src-tauri/icons/32x32.png`, `src-tauri/icons/128x128.png`, `src-tauri/icons/icon.ico`, `src-tauri/src/main.rs`, `src-tauri/src/lib.rs`, `src-tauri/src/supervisor.rs`, `src-tauri/src/commands.rs`
- **Covered Decisions:** `D-01` (`com.prismmacro.app`, `Prism Macro`), `D-02` (`src-tauri/` host root), `D-09` (`--dry-run` CLI flag bypassing `tauri-plugin-single-instance` and wiring `prism-sim-harness`), `D-13` (powers Start/Pause/Resume/Stop, `EngineSnapshot`, live logs), `D-14` (wires `ConfigStore` commands `list_profiles`/`load_profile`/`save_profile`), `D-15` (all commands return `Result<T, IpcError>`; `app.emit("prism://snapshot", ...)` throttled `<= 10 Hz` + immediate on lifecycle transitions; `app.emit("prism://log", ...)`, never `emit_to`)
- **Coordination Notes:** Commits minimal valid PNG/ICO placeholder icons and verifies `pnpm build` creates `dist/` before `cargo test --workspace` so `tauri::generate_context!()` compiles cleanly; enforces least-privilege `["core:default", "log:default"]` capabilities; carries the `pnpm tauri dev -- --dry-run` visual backstop (`verification: backstop`).

### Plan `01-10` — Layer 1 Workspace Safety Boundary Suite & Dual-OS GitHub Actions CI
- **Type:** `execute` (end-to-end automated safety enforcement & CI verification across all 7 crates, `src-tauri/`, and React/Vitest)
- **Produces `01-SKELETON.md`:** No
- **Assigned Threat IDs:** `T-01-22`..`T-01-24` (plus reserved `T-01-SC`)
- **Key `files_modified`:** `crates/prism-sim-harness/tests/safety_boundaries.rs`, `.github/workflows/ci.yml`
- **Covered Decisions:** `D-03` (`pnpm install --frozen-lockfile` in CI), `D-04` (`ts-rs` drift check in CI), `D-05` (local `cargo test` safety checks + `.github/workflows/ci.yml`), `D-06` (completes 3-layer guardrail with Layer 1 `cargo_metadata` + source scanner + Layer 3 `EmbarkStudios/cargo-deny-action@v2`), `D-07` (dual `ubuntu-latest` pure-crate + UI + `cargo-deny` & `windows-latest` full-workspace matrix), `D-08` (3-scope boundary enforcement: pure direct Win32/UI ban, pure transitive UI/automation ban, repo-wide hook/memory/injection/driver/ML ban + Rust source token scanner avoiding transitive `windows-sys` false positives)
- **Coordination Notes:** Runs after `01-09` so `safety_boundaries.rs` inspects the entire finalized workspace including `src-tauri/src/**/*.rs`; finishes with full local suite verification (`pnpm typecheck && pnpm test --run && pnpm build && cargo test --workspace && cargo clippy --workspace --all-targets -- -D warnings` + `prism-sim` CLI smoke).

---

## Wave File-Disjointness & Coverage Audit

### Same-Wave File Overlap Check
- **Wave 1 (`01-01` || `01-02`):** `01-01` touches Cargo/Rust files (`Cargo.toml`, `.cargo/`, `clippy.toml`, `deny.toml`, `.gitattributes`, `crates/`, `data/`, `tests/fixtures/`, `01-SKELETON.md`); `01-02` touches Node/Frontend files (`package.json`, `pnpm-lock.yaml`, `vite/vitest/tsconfig/components.json`, `index.html`, `src/index.css`, `src/lib/utils.ts`, `src/components/ui/*`, `src/test/setup.ts`). **Overlap: 0.**
- **Wave 2 (`01-03`):** Single plan. **Overlap: 0.**
- **Wave 3 (`01-04` || `01-05`):** `01-04` touches `crates/prism-core/*`; `01-05` touches `src/lib/ipc.ts`, `src/store/macroStore.ts`, `src/test/ipc.test.ts`. **Overlap: 0.**
- **Wave 4 (`01-06` || `01-07`):** `01-06` touches `crates/prism-core/src/{config.rs,lib.rs}`; `01-07` touches `src/main.tsx`, `src/App.tsx`, `src/components/*.tsx`, `src/test/App.test.tsx`. **Overlap: 0.**
- **Waves 5, 6, 7 (`01-08`, `01-09`, `01-10`):** Serial single-plan waves. **Overlap: 0.**

### Multi-Source Coverage Summary
- **Requirements:** `FOUND-01` (`01-01`, `01-09`, `01-10`), `FOUND-02` (`01-01`, `01-04`, `01-06`, `01-08`, `01-09`, `01-10`), `FOUND-04` (`01-02`, `01-03`, `01-05`, `01-07`, `01-09`, `01-10`) — **3/3 COVERED.**
- **Locked Decisions (`01-CONTEXT.md`):** `D-01` through `D-16` — **16/16 COVERED.**
- **Pattern Map (`01-PATTERNS.md`):** All **49/49** classified file entries assigned cleanly to owning plans.
- **UI Contract (`01-UI-SPEC.md`):** All 8 covered `UI Considerations` categories verified in `01-05` + `01-07`, 1 visual backstop carried into `01-07` / `01-09`, 2 static-chrome dismissals preserved.
- **Threat IDs:** Disjoint ranges `T-01-01` through `T-01-24` across `01-01`..`01-10`, plus reserved `T-01-SC` in every plan.

## OUTLINE COMPLETE
