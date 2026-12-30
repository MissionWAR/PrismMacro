---
phase: 01-workspace-foundation-external-safety-boundary-offline-test-h
plan: "05"
subsystem: ui
tags: [typescript, tauri-ipc, zustand, react-19, vitest, mockipc, ring-buffer, tdd]

# Dependency graph
requires:
  - phase: 01-workspace-foundation-external-safety-boundary-offline-test-h
    provides: Root pnpm + Vite 8 + React 19 + TypeScript 7.1.2 + Vitest 5 jsdom/mockIPC test harness and zustand@5.1.1 / @tauri-apps/api@2.13.0 dependencies (01-02)
  - phase: 01-workspace-foundation-external-safety-boundary-offline-test-h
    provides: Committed LF-normalized TypeScript IPC DTOs under src/types/generated/* with number-typed u64 fields (01-03)
provides:
  - Sole frontend Tauri IPC boundary (src/lib/ipc.ts) exporting locked protocol constants, IpcResult<T>, normalizeIpcError, isIpcError, validateProfileName, all 8 typed command wrappers, and payload-guarded prism://snapshot / prism://log broadcast listeners
  - Reactive Zustand store (src/store/macroStore.ts) managing pre-hydration loading state, immutable EngineSnapshot telemetry, all 7 NAV_SECTIONS, emergency-safe stop() dispatch, strict 500-entry FIFO log ring buffer, React 19 StrictMode-safe connectBackend() teardown, and atomic/derived selectors
  - Headless 13-test Vitest contract suite (src/test/ipc.test.ts) verifying IPC commands, error sanitization, profile-name defense-in-depth, FIFO ring-buffer eviction, StrictMode unmount safety, 10 Hz selector re-render isolation, malformed payload resilience, and static IPC/DTO boundary compliance
affects:
  - 01-07-PLAN.md
  - 01-09-PLAN.md
  - phase-07-ui-polish

# Actuals (#2632) & Plan Commit Ledger (#3968)
actuals:
  tokens: 26500
  basis: touched
  tasks: 3
  commits: 5
plan_head_before: 50b5c36f341d258d273e8748549ce6b482fc40b8
plan_head_after: cee7c28178ac2f6b7ff2f3f9a3d40455e9588282

# Tech tracking
tech-stack:
  added: []
  patterns:
    - Single frontend IPC boundary (src/lib/ipc.ts) isolating all @tauri-apps/api/core and @tauri-apps/api/event imports, re-exporting UnlistenFn so downstream modules never import @tauri-apps/api/* directly (D-15)
    - Discriminated IpcResult<T> command envelope normalizing structured objects, JSON-stringified IpcError payloads, missing-runtime throws, and spoofed codes into allowlisted single-line IpcError values free of raw stack traces (T-01-11)
    - Broadcast-only listen() event subscriptions (prism://snapshot, prism://log) guarded by strict finite-number and enum-allowlist payload validators (T-01-12)
    - Immutable 500-entry FIFO log ring buffer and in-flight command counter ensuring emergency stop() is never blocked by pending start/pause/resume requests
    - React 19 StrictMode-safe connectBackend() with disposed flag guarding both async listen() resolution and initial getSnapshot() hydration
    - Atomic and derived Zustand selectors (selectActiveSection, selectLifecycle, selectHasLogs, selectHasError) eliminating extraneous re-renders across <= 10 Hz snapshot updates

key-files:
  created:
    - src/lib/ipc.ts
    - src/store/macroStore.ts
    - src/test/ipc.test.ts
  modified: []

key-decisions:
  - "Re-exported UnlistenFn type from src/lib/ipc.ts so src/store/macroStore.ts and downstream components maintain zero direct @tauri-apps/api/* imports even for TypeScript type annotations"
  - "Normalized saveProfile() successful Tauri responses explicitly to { ok: true, data: undefined } so Rust Result<(), IpcError> returning null or undefined across WebView/mockIPC always satisfies IpcResult<void>"
  - "Guarded both listener attachment and initial getSnapshot() hydration inside connectBackend() behind the disposed flag so React 19 StrictMode mount -> synchronous unmount leaves store state untouched and leaks zero listeners"
  - "Tracked concurrent in-flight transport calls with an integer counter so emergency stop() dispatches immediately even while start()/pause()/resume() is pending without prematurely clearing pendingCommand"

patterns-established:
  - "Frontend IPC Gate: All Tauri invokes and prism:// listeners funnel exclusively through src/lib/ipc.ts and consume strictly generated DTOs from @/types/generated/*"
  - "Re-render Isolation Gate: UI consumers subscribe via atomic/derived Zustand selectors verified under renderHook to incur 0 extra re-renders across 10 Hz EngineSnapshot ticks"
  - "Strict TDD Ancestry: Every behavior task recorded compiling RED test failures in .gsd/tdd-evidence/01-05/ and committed test(01-05): before feat(01-05):, followed by refactor(01-05): hardening"

requirements-completed:
  - FOUND-04

coverage:
  - id: D1
    description: "Typed frontend Tauri IPC wrapper (src/lib/ipc.ts) exporting locked protocol constants, all 8 snake_case commands returning IpcResult<T>, structured/sanitized IpcError normalization, and client-side profile-name defense-in-depth validation"
    requirement: FOUND-04
    verification:
      - kind: unit
        ref: "src/test/ipc.test.ts#exports locked protocol constants and dispatches all 8 snake_case Tauri commands"
        status: pass
      - kind: unit
        ref: "src/test/ipc.test.ts#normalizes structured IpcError objects and JSON-serialized IpcError strings"
        status: pass
      - kind: unit
        ref: "src/test/ipc.test.ts#sanitizes unknown, spoofed, missing-runtime, and nullish rejections into safe IpcError envelopes"
        status: pass
      - kind: unit
        ref: "src/test/ipc.test.ts#rejects invalid profile names client-side with INVALID_PROFILE_NAME without invoking Tauri"
        status: pass
    human_judgment: false
  - id: D2
    description: "Broadcast prism://snapshot and prism://log event subscriptions (onSnapshot, onLog) with clean UnlistenFn teardown and malformed-payload runtime guards"
    requirement: FOUND-04
    verification:
      - kind: integration
        ref: "src/test/ipc.test.ts#subscribes to prism://snapshot and prism://log broadcast events and stops delivery after unlisten"
        status: pass
      - kind: unit
        ref: "src/test/ipc.test.ts#drops malformed prism://snapshot and prism://log payloads without throwing or corrupting store state"
        status: pass
    human_judgment: false
  - id: D3
    description: "Zustand macroStore (src/store/macroStore.ts) managing initial hydration, 7-section NAV_SECTIONS routing, pendingCommand with non-blocking emergency stop(), strict 500-entry FIFO log ring buffer, and StrictMode-safe connectBackend()"
    requirement: FOUND-04
    verification:
      - kind: unit
        ref: "src/test/ipc.test.ts#initializes default state, exposes all 7 NAV_SECTIONS, and updates activeSection cleanly"
        status: pass
      - kind: integration
        ref: "src/test/ipc.test.ts#hydrates snapshot on success, records sanitized IpcError on failure without deadlocking, and clears errors"
        status: pass
      - kind: integration
        ref: "src/test/ipc.test.ts#tracks pendingCommand, guards re-entrant non-stop commands, and always dispatches emergency stop immediately"
        status: pass
      - kind: integration
        ref: "src/test/ipc.test.ts#caps live logs strictly at MAX_LOG_ENTRIES (500) with immutable FIFO eviction"
        status: pass
      - kind: integration
        ref: "src/test/ipc.test.ts#streams live snapshot/log updates via connectBackend() and prevents React 19 StrictMode listener leaks"
        status: pass
    human_judgment: false
  - id: D4
    description: "Atomic/derived Zustand selector re-render isolation under 10 Hz snapshots, static IPC boundary & zero-DTO-duplication audit, and full headless TypeScript + Vitest verification"
    requirement: FOUND-04
    verification:
      - kind: unit
        ref: "src/test/ipc.test.ts#isolates atomic and derived selectors with 0 extra re-renders across 10 Hz snapshot ticks"
        status: pass
      - kind: unit
        ref: "src/test/ipc.test.ts#enforces static IPC boundary isolation, zero hand-duplicated DTOs, and MAX_LOG_ENTRIES = 500 on disk"
        status: pass
      - kind: other
        ref: "pnpm.cmd typecheck && pnpm.cmd test --run"
        status: pass
    human_judgment: false

# Metrics
duration: 4min
completed: 2026-12-30
status: complete
---

# Phase 01 Plan 05: Typed Frontend IPC Client (`src/lib/ipc.ts`), Zustand `macroStore.ts` & Headless `mockIPC` Contract Suite Summary

**Implemented the sole typed Tauri IPC client (`src/lib/ipc.ts`), the reactive Zustand snapshot and 500-entry FIFO log ring-buffer store (`src/store/macroStore.ts`), and 13 headless Vitest `mockIPC` contract, re-render isolation, and static boundary tests via strict RED -> GREEN -> REFACTOR TDD cycles.**

## Performance

- **Duration:** 4 min
- **Started:** 2026-12-30T20:15:17Z
- **Completed:** 2026-12-30T20:19:26Z
- **Tasks:** 3
- **Files modified:** 3 (3 created, 0 modified)

## TDD Execution Audit (RED -> GREEN -> REFACTOR)

- **Task 1 RED (`f103fa7`):** Created a compiling stub `src/lib/ipc.ts` importing all DTO types from `@/types/generated/*` and wrote 5 contract tests in `src/test/ipc.test.ts` covering all 8 commands, structured/JSON `IpcError` normalization, sanitized unknown/spoofed/missing-bridge errors, client-side `INVALID_PROFILE_NAME` validation, and `prism://snapshot`/`prism://log` subscriptions. Confirmed `pnpm.cmd typecheck` exited 0 while `pnpm.cmd test --run src/test/ipc.test.ts` failed cleanly on all 5 assertions (`5 failed`, exit code `1`); saved evidence in gitignored `.gsd/tdd-evidence/01-05/task1-red.log`.
- **Task 1 GREEN (`b4f9e70`):** Implemented the full `src/lib/ipc.ts` boundary with `invokeSafe`, closed 8-value `IPC_ERROR_CODES` allowlist, single-line error sanitization free of stack traces, `PROFILE_NAME_REGEX` pre-validation, and runtime-validated `onSnapshot`/`onLog` broadcast listeners. Verified `pnpm.cmd typecheck` (0 errors) and 5/5 passing tests in 1.84s.
- **Task 2 RED (`703a64c`):** Created a compiling stub `src/store/macroStore.ts` with zero `@tauri-apps/api/*` imports and added 5 Zustand store tests in `src/test/ipc.test.ts` covering default state/`NAV_SECTIONS`, `hydrate()` success/error without deadlock, `pendingCommand` + emergency non-blocking `stop()`, 525-event FIFO eviction at `MAX_LOG_ENTRIES = 500`, and React 19 StrictMode unmount race protection. Confirmed `pnpm.cmd typecheck` exited 0 while the 5 new tests failed on assertions (`5 passed | 5 failed`, exit code `1`); saved evidence in gitignored `.gsd/tdd-evidence/01-05/task2-red.log`.
- **Task 2 GREEN (`2ebe9ae`):** Implemented `src/store/macroStore.ts` with immutable `appendLogEntry`, shared `runTransportCommand` with in-flight counter + concurrent `stop()` override, `disposed`-guarded `connectBackend()`, and all 10 atomic/derived selectors. Verified `pnpm.cmd typecheck` and 10/10 passing tests in 2.14s.
- **Task 3 REFACTOR (`cee7c28`):** Added 3 hardening tests in `src/test/ipc.test.ts` proving 0 extraneous re-renders for `selectActiveSection`, `selectLifecycle`, and `selectHasLogs` across 10 Hz `prism://snapshot` ticks via `renderHook`, safe dropping of malformed/NaN/out-of-enum snapshot and log payloads, and disk-level static verification of `@tauri-apps/api` confinement, broadcast-only transport, zero `any` casts, and zero hand-duplicated DTOs. Verified full `pnpm.cmd typecheck && pnpm.cmd test --run` (19/19 tests across `ipc.test.ts` and `smoke.test.tsx`, 0 errors, 2.75s).

## Exported Symbols

- **`src/lib/ipc.ts`:** `EVENT_SNAPSHOT`, `EVENT_LOG`, `MAX_LOG_ENTRIES`, `IPC_ERROR_CODES`, `PROFILE_NAME_REGEX`, `IpcResult`, `UnlistenFn`, `isIpcError`, `normalizeIpcError`, `validateProfileName`, `getSnapshot`, `startMacro`, `pauseMacro`, `resumeMacro`, `stopMacro`, `listProfiles`, `loadProfile`, `saveProfile`, `onSnapshot`, `onLog`.
- **`src/store/macroStore.ts`:** `NAV_SECTIONS`, `NavSection`, `MacroStoreState`, `MacroStoreActions`, `MacroStore`, `useMacroStore`, `selectActiveSection`, `selectSnapshot`, `selectLifecycle`, `selectIsHydrated`, `selectIsCommandPending`, `selectLogs`, `selectLogCount`, `selectHasLogs`, `selectLastError`, `selectHasError`.

## Accomplishments

- Established `src/lib/ipc.ts` as the sole frontend Tauri IPC boundary importing all wire DTOs strictly from `@/types/generated/*` with zero hand-duplicated interfaces (`D-04`, `D-15`, `T-01-11`).
- Implemented all 8 typed command wrappers with closed-allowlist `IpcError` normalization, stack-trace stripping, client-side profile-name pre-validation, and runtime-guarded `prism://snapshot` / `prism://log` broadcast listeners (`FOUND-04`, `T-01-11`, `T-01-12`).
- Implemented `src/store/macroStore.ts` with pre-hydration state, 7-section `NAV_SECTIONS` navigation, emergency-safe `stop()`, strict `MAX_LOG_ENTRIES = 500` immutable FIFO log eviction, React 19 StrictMode-safe `connectBackend()`, and re-render-isolated atomic/derived selectors (`FOUND-04`, `T-01-12`).
- Verified the full 19-test headless Vitest suite (`13` in `src/test/ipc.test.ts` + `6` in `src/test/smoke.test.tsx`) and strict TypeScript 7.1.2 compilation offline in `< 3s` with zero new npm dependencies (`T-01-SC`).

## Task Commits

Each TDD cycle was committed atomically:

1. **Task 1 (RED): Typed IPC client contract failing tests** - `f103fa7` (`test(01-05): add failing typed IPC client contract tests`)
2. **Task 1 (GREEN): Implement typed Tauri IPC client and error normalization** - `b4f9e70` (`feat(01-05): implement typed Tauri IPC client and error normalization`)
3. **Task 2 (RED): Zustand macroStore and ring-buffer failing tests** - `703a64c` (`test(01-05): add failing Zustand macroStore and ring-buffer tests`)
4. **Task 2 (GREEN): Implement Zustand macroStore with 500-entry FIFO ring buffer and StrictMode-safe connectBackend** - `2ebe9ae` (`feat(01-05): implement Zustand macroStore with 500-entry FIFO ring buffer and StrictMode-safe connectBackend`)
5. **Task 3 (REFACTOR): Harden IPC payload guards, selector isolation, and boundary checks** - `cee7c28` (`refactor(01-05): harden IPC payload guards, selector isolation, and boundary checks`)

## Files Created/Modified

- `src/lib/ipc.ts` — Sole frontend Tauri IPC wrapper exporting constants, `IpcResult<T>`, `normalizeIpcError`, `isIpcError`, `validateProfileName`, all 8 snake_case command wrappers, and payload-guarded `onSnapshot` / `onLog` broadcast listeners.
- `src/store/macroStore.ts` — Reactive Zustand store managing `EngineSnapshot`, hydration/`pendingCommand`, emergency `stop()`, 7-section `NAV_SECTIONS`, strict 500-entry FIFO log ring buffer, StrictMode-safe `connectBackend()`, and 10 atomic/derived selectors.
- `src/test/ipc.test.ts` — 13 headless Vitest `mockIPC` contract, store, FIFO eviction, StrictMode teardown, 10 Hz selector isolation, malformed-payload resilience, and static IPC/DTO boundary tests.

## Decisions Made

- Re-exported `type UnlistenFn` from `src/lib/ipc.ts` so `src/store/macroStore.ts` contains zero `@tauri-apps/api/*` references (even type-only imports).
- Explicitly normalized `saveProfile()` success results to `{ ok: true, data: undefined }` to shield consumers from `null` vs `undefined` differences across Tauri WebView and `mockIPC` void returns.
- Guarded both `onSnapshot`/`onLog` attachment and initial `getSnapshot()` hydration behind `connectBackend()`'s `disposed` flag, and caught unexpected `listen()` rejections into sanitized `lastError` so StrictMode unmounts never leak listeners or mutate reset state.

## Deviations from Plan

None - plan executed exactly as written.

## Issues Encountered

None — all RED -> GREEN -> REFACTOR cycles, TypeScript 7.1.2 checks, and headless Vitest runs passed cleanly on the first attempt.

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

- Wave 4 (`01-07` 7-section dark-mode desktop shell) can bind `App.tsx`, `SidebarNav`, `ControlBar`, `StatusSummary`, `LogStream`, and `IpcErrorAlert` directly to `useMacroStore`, `NAV_SECTIONS`, and the 10 exported atomic/derived selectors with zero direct `@tauri-apps/api` imports.
- Wave 6 (`01-09` `src-tauri/` commands & supervisor) has a locked, test-verified frontend wire contract for all 8 commands (`get_snapshot`, `start_macro`, `pause_macro`, `resume_macro`, `stop_macro`, `list_profiles`, `load_profile`, `save_profile`) and both broadcast channels (`prism://snapshot`, `prism://log`).
- Zero Rust/Cargo files or `package.json`/`pnpm-lock.yaml` were modified, preserving complete isolation from sibling Wave 3 Plan `01-04`.

## Self-Check: PASSED

- Verified all 3 created files (`src/lib/ipc.ts`, `src/store/macroStore.ts`, `src/test/ipc.test.ts`) exist on disk with zero `@tauri-apps/api` imports outside `src/lib/ipc.ts` and `src/test/*`, zero `any` casts, and zero hand-duplicated DTO interfaces.
- Verified all 5 atomic TDD commits exist in git history (`f103fa7`, `b4f9e70`, `703a64c`, `2ebe9ae`, `cee7c28`) on branch `gsd/phase-01-workspace-foundation-external-safety-boundary-offline-test-h`, with every `feat(01-05):` commit preceded by a `test(01-05):` RED commit.
- Verified `pnpm.cmd typecheck && pnpm.cmd test --run` exited 0 with 19/19 passing tests (`13` in `src/test/ipc.test.ts` + `6` in `src/test/smoke.test.tsx`) in 2.75s.

---
*Phase: 01-workspace-foundation-external-safety-boundary-offline-test-h*
*Completed: 2026-12-30*
