---
phase: 01-workspace-foundation-external-safety-boundary-offline-test-h
plan: "07"
subsystem: ui
tags: [react-19, tailwind-v4, shadcn, base-ui, zustand, vitest, mockipc, tdd, desktop-shell]

# Dependency graph
requires:
  - phase: 01-workspace-foundation-external-safety-boundary-offline-test-h
    provides: Root pnpm + Vite 8 + React 19 + Tailwind v4 dark OKLCH theme, shadcn/ui Base UI primitives (Button, Badge, Card, Separator, ScrollArea, Alert, Empty), and Vitest jsdom/mockIPC harness (01-02)
  - phase: 01-workspace-foundation-external-safety-boundary-offline-test-h
    provides: Sole typed frontend IPC boundary (src/lib/ipc.ts), Zustand macroStore with 500-entry FIFO log ring buffer, NAV_SECTIONS, and atomic selectors (01-05)
provides:
  - React 19 StrictMode root (src/main.tsx) and bounded dark-mode desktop shell (src/App.tsx) wiring StrictMode-safe connectBackend() lifecycle and overflow-x-hidden layout
  - Fixed 224px 7-section SidebarNav with semantic buttons, aria-current="page", 2px honey-amber active indicator bar, and truncated profile footer isolated from 10 Hz snapshot ticks
  - Fixed 56px ControlBar header with aria-live="polite" lifecycle/mode badges, Start/Resume/Pause/Stop controls using data-icon="inline-start", Connecting…/Stopping… states, and zero-dialog emergency Stop Macro dispatch
  - StatusSummary Engine Snapshot card with pure formatVirtualMs formatter and 4 fixed Display-scale tabular-nums telemetry cells (Lifecycle, Phase, Virtual Time, Ticks)
  - LogStream Live Log Stream card with N / 500 tabular counter, shadcn Empty state, bounded ScrollArea, semantic severity badges, escaped monospace rows, and fullHeight toggle for the Logs section
  - Dismissible destructive IpcErrorAlert (role="alert", aria-live="polite") with conditional escaped details and accessible "Dismiss error alert" action, plus DeferredSectionCard placeholder across all 5 deferred Phase 7 sections
  - 10-test headless Vitest mockIPC UI suite (src/test/App.test.tsx) proving all 8 covered 01-UI-SPEC.md UI Considerations categories, XSS-safe rendering, 0 extra SidebarNav/ControlBar re-renders at 10 Hz, and static shadcn/IPC compliance, plus clean Vite production dist/ bundle
affects:
  - 01-09-PLAN.md
  - 01-10-PLAN.md
  - phase-07-ui-polish

# Actuals (#2632) & Plan Commit Ledger (#3968)
actuals:
  tokens: 31500
  basis: touched
  tasks: 3
  commits: 6
plan_head_before: e34dbfd649ac33593e72bc7fe1fec129dbecc3ce
plan_head_after: 65d4d16006fa7cf5b1a239e8575ef72b8429fbf9

# Tech tracking
tech-stack:
  added: []
  patterns:
    - Bounded dark-mode walking-skeleton shell (flex h-screen overflow-hidden overflow-x-hidden) delegating all backend calls strictly through useMacroStore and src/lib/ipc.ts with zero direct @tauri-apps/api imports in UI files (D-13, D-15)
    - Atomic primitive Zustand selectors in SidebarNav and ControlBar plus imperative useMacroStore.getState() dispatch in click handlers, guaranteeing 0 extra re-renders across <= 10 Hz EngineSnapshot ticks (T-01-16)
    - Zero-dialog emergency Stop Macro dispatch ungated by pendingCommand so held keys release immediately even while another transport command is in flight (FOUND-02, RELY-01)
    - Full shadcn/ui Base UI composition (Card + CardAction, Alert, Empty, ScrollArea, Badge, Button, Separator) with data-icon="inline-start" button icons, flex/gap-* spacing, semantic OKLCH tokens only, zero Radix asChild, and zero raw HTML injection sinks (D-16, T-01-15)

key-files:
  created:
    - src/components/SidebarNav.tsx
    - src/components/ControlBar.tsx
    - src/components/StatusSummary.tsx
    - src/components/LogStream.tsx
    - src/components/IpcErrorAlert.tsx
    - src/components/DeferredSectionCard.tsx
    - src/test/App.test.tsx
  modified:
    - src/main.tsx
    - src/App.tsx

key-decisions:
  - "Used shadcn CardAction inside LogStream's CardHeader for the tabular N / 500 ring-buffer counter to follow the installed base-nova Card grid layout natively"
  - "Kept AlertCircle as a direct child of Alert (with no manual size-* classes) and X with data-icon='inline-start' inside Button so shadcn Base UI CSS manages icon sizing per icons.md"
  - "Batched the 515 overflow prism://log mockIPC emissions via Promise.all inside act() in App.test.tsx so Vitest verifies the full 516->500 FIFO eviction through real mockIPC event dispatch in ~350ms without 500x synchronous jsdom full-list re-renders"

patterns-established:
  - "Shell Compliance Gate: Disk-level Vitest audit in src/test/App.test.tsx enforces zero @tauri-apps/api imports, zero Radix asChild, zero space-x-/space-y-, zero raw Tailwind palette/hex colors, zero dark: overrides, and zero raw HTML injection sinks across src/main.tsx, src/App.tsx, and src/components/*.tsx"
  - "10 Hz Re-render Isolation Gate: React.Profiler regression test proves 0 extra SidebarNav and ControlBar renders across 9 consecutive 10 Hz prism://snapshot ticks while StatusSummary updates live"
  - "Strict TDD Ancestry: Every task committed compiling RED failing tests (test(01-07):) strictly before its implementation commit (feat(01-07):)"

requirements-completed:
  - FOUND-04

coverage:
  - id: D1
    description: "Dark-mode desktop shell root (src/main.tsx, src/App.tsx), fixed 224px 7-section SidebarNav with aria-current=page and truncated profile footer, and fixed 56px ControlBar with Connecting…/Stopping… states, Dry-Run badge, Start/Resume/Pause controls, and zero-dialog emergency Stop Macro dispatch"
    requirement: FOUND-04
    verification:
      - kind: integration
        ref: "src/test/App.test.tsx#shows Connecting… while hydrating, then enables Start Macro and navigates all 7 sidebar sections"
        status: pass
      - kind: integration
        ref: "src/test/App.test.tsx#drives Start/Pause/Resume/Stop over mockIPC and dispatches emergency Stop Macro immediately with zero confirmation dialog"
        status: pass
    human_judgment: false
  - id: D2
    description: "StatusSummary Engine Snapshot card (formatVirtualMs + 4 fixed tabular-nums telemetry cells across pre-hydration, 0, 1, and many ticks) and LogStream Live Log Stream card (shadcn Empty at 0, formatted monospace rows with severity badges, 500-entry FIFO cap, full-height Logs view, and XSS-safe literal text rendering)"
    requirement: FOUND-04
    verification:
      - kind: integration
        ref: "src/test/App.test.tsx#renders StatusSummary pre-hydration defaults and updates all 4 tabular telemetry cells across 0, 1, and many ticks"
        status: pass
      - kind: integration
        ref: "src/test/App.test.tsx#renders LogStream Empty at 0 entries, single formatted row at 1, and enforces 500-entry FIFO ring-buffer cap on overflow"
        status: pass
      - kind: integration
        ref: "src/test/App.test.tsx#expands LogStream on the Logs section without StatusSummary and renders malicious HTML payloads as inert text"
        status: pass
    human_judgment: false
  - id: D3
    description: "Dismissible destructive IpcErrorAlert (role=alert, aria-live=polite, escaped optional details, Dismiss error alert button) and DeferredSectionCard across all 5 deferred Phase 7 sections with Dashboard/Logs quick navigation and live top ControlBar"
    requirement: FOUND-04
    verification:
      - kind: integration
        ref: "src/test/App.test.tsx#renders IpcErrorAlert with escaped details, accessible dismiss, and omits details when null"
        status: pass
      - kind: integration
        ref: "src/test/App.test.tsx#renders DeferredSectionCard across all 5 deferred Phase 7 sections while keeping ControlBar live"
        status: pass
    human_judgment: false
  - id: D4
    description: "Long-text/overflow resilience (min-w-0, truncate, break-words, overflow-x-hidden), 0-rerender 10 Hz isolation for SidebarNav and ControlBar, static shadcn/IPC/XSS disk compliance audit, full frontend regression suite, and production Vite dist/ bundle"
    requirement: FOUND-04
    verification:
      - kind: integration
        ref: "src/test/App.test.tsx#handles long unspaced strings cleanly with min-w-0, truncate, break-words, and root overflow-x-hidden"
        status: pass
      - kind: integration
        ref: "src/test/App.test.tsx#isolates SidebarNav and ControlBar with 0 extra re-renders across 10 Hz prism://snapshot ticks"
        status: pass
      - kind: unit
        ref: "src/test/App.test.tsx#enforces static shadcn Base UI, semantic-token, IPC-boundary, and XSS-hygiene compliance across all shell files"
        status: pass
      - kind: other
        ref: "pnpm.cmd typecheck && pnpm.cmd test --run && pnpm.cmd build"
        status: pass
    human_judgment: false
  - id: D5
    description: "Visual layout spot-check in pnpm tauri dev -- --dry-run (Windows WebView2) confirming zero clipping at minimum 800x560 window dimensions, stable tabular-nums width during 10 Hz prism://snapshot updates, and dark-mode contrast/scrollbars across E1-E6"
    requirement: FOUND-04
    verification: []
    human_judgment: true
    rationale: "Headless jsdom Vitest suite cannot measure physical Windows WebView2 pixel layout, scrollbars, or 10 Hz tabular-nums width stability at minimum 800x560 window dimensions; requires visual spot-check in pnpm tauri dev -- --dry-run (anchored in Plan 01-09)."

# Metrics
duration: 12min
completed: 2026-12-30
status: complete
---

# Phase 01 Plan 07: Dark-Mode 7-Section Desktop Shell & Headless Vitest `mockIPC` UI Suite Summary

**Built the complete Phase 1 dark-mode desktop shell (`src/main.tsx`, `src/App.tsx`, `SidebarNav`, `ControlBar`, `StatusSummary`, `LogStream`, `IpcErrorAlert`, `DeferredSectionCard`), verified all 8 covered `01-UI-SPEC.md` UI Considerations categories and 10 Hz re-render isolation headlessly in 10 Vitest `mockIPC` tests, and emitted a clean production `dist/` Vite bundle for Wave 6 Tauri integration.**

## Performance

- **Duration:** 12 min (across interrupted session + seamless resume)
- **Started:** 2026-12-30T20:28:00Z
- **Completed:** 2026-12-30T21:08:00Z
- **Tasks:** 3
- **Files modified:** 9 (7 created, 2 modified)

## TDD Execution Audit (RED -> GREEN)

- **Task 1 RED (`cb0d36e`) -> GREEN (`19f5ad6`):** Created compiling stubs and 2 failing end-to-end tracer tests in `src/test/App.test.tsx` (hydration loading state, 7-section navigation, Start/Pause/Resume/Stop + emergency Stop Macro with zero dialog), then implemented `src/main.tsx`, `src/App.tsx`, `src/components/SidebarNav.tsx`, and `src/components/ControlBar.tsx`. Verified `pnpm.cmd typecheck` and 2/2 passing tests.
- **Task 2 RED (`15afa45`) -> GREEN (`d1d7f63`):** Added compiling stubs for `StatusSummary` and `LogStream` and 3 failing tests (pre-hydration & 0/1/many ticks + `formatVirtualMs`, `LogStream` Empty -> 1 -> 516->500 FIFO ring-buffer eviction, and expanded `Logs` view + XSS-inert `<img onerror=...><script>` payload). Implemented `src/components/StatusSummary.tsx` and `src/components/LogStream.tsx`; verified 5/5 passing tests in 1.27s.
- **Task 3 RED (`a2e700a`) -> GREEN (`65d4d16`):** Added compiling stubs for `IpcErrorAlert` and `DeferredSectionCard` and 5 new tests (`IpcErrorAlert` escaped details / null omission / dismiss, all 5 deferred Phase 7 sections with live `ControlBar`, long unspaced string truncation/wrapping & root `overflow-x-hidden`, `React.Profiler` 10 Hz 0-rerender isolation for `SidebarNav` and `ControlBar`, and static disk compliance audit). Implemented `src/components/IpcErrorAlert.tsx` and `src/components/DeferredSectionCard.tsx`; verified full `pnpm.cmd typecheck && pnpm.cmd test --run && pnpm.cmd build` exiting 0 cleanly.

## Exported Symbols

- **`src/App.tsx`:** `App`
- **`src/components/SidebarNav.tsx`:** `SidebarNav`
- **`src/components/ControlBar.tsx`:** `ControlBar`
- **`src/components/StatusSummary.tsx`:** `StatusSummary`, `formatVirtualMs`
- **`src/components/LogStream.tsx`:** `LogStream`, `LogStreamProps`
- **`src/components/IpcErrorAlert.tsx`:** `IpcErrorAlert`
- **`src/components/DeferredSectionCard.tsx`:** `DeferredSectionCard`, `DeferredSectionCardProps`

## Accomplishments

- Delivered the complete Phase 1 dark-mode walking-skeleton desktop shell implementing every visual, spacing, typography, accessibility, and copywriting contract rule in `01-UI-SPEC.md` (`D-13`, `D-15`, `D-16`, `FOUND-04`).
- Verified all 8 covered `01-UI-SPEC.md` `## UI Considerations` categories (`empty`, `loading`, `error`, `populated`, `partial`, `overflow`, `zero-one-many`, `long-text`) headlessly in `src/test/App.test.tsx` via `@tauri-apps/api/mocks` (`mockIPC(..., { shouldMockEvents: true })`) with zero native Tauri or Roblox launch required.
- Documented both static-chrome dismissals (`E1` `SidebarNav` and `E5` `IpcErrorAlert` self-load `loading`/`error` states) and preserved the `verification: backstop` visual spot-check deliverable (`D5`) for `pnpm tauri dev -- --dry-run` at minimum `800×560` window dimensions in Windows WebView2 (anchored in Plan `01-09`).
- Proven `0` extra re-renders on `SidebarNav` and `ControlBar` across 10 Hz `prism://snapshot` updates via `React.Profiler`, zero raw HTML injection under `<img onerror=...>` and `<script>` payloads (`T-01-15`), zero direct `@tauri-apps/api` imports outside `src/lib/ipc.ts` (`D-15`), and clean production bundle emission (`dist/index.html`, `dist/assets/index-Vq0IANSU.css`, `dist/assets/index-CzOtl9sV.js` in 1.46s).

## Task Commits

Each task was committed atomically in strict TDD pairs:

1. **Task 1 (RED): Failing desktop shell tracer tests** - `cb0d36e` (`test(01-07): add failing desktop shell tracer tests for hydration, navigation, and transport controls`)
2. **Task 1 (GREEN): Desktop shell tracer with SidebarNav and ControlBar** - `19f5ad6` (`feat(01-07): implement dark-mode desktop shell tracer with SidebarNav and ControlBar`)
3. **Task 2 (RED): Failing StatusSummary and LogStream FIFO/XSS tests** - `15afa45` (`test(01-07): add failing StatusSummary and LogStream FIFO/XSS tests`)
4. **Task 2 (GREEN): StatusSummary telemetry card and capped 500-entry LogStream** - `d1d7f63` (`feat(01-07): implement StatusSummary telemetry card and capped 500-entry LogStream`)
5. **Task 3 (RED): Failing IpcErrorAlert, DeferredSectionCard, long-text, re-render isolation, and compliance tests** - `a2e700a` (`test(01-07): add failing IpcErrorAlert, DeferredSectionCard, long-text, re-render isolation, and compliance tests`)
6. **Task 3 (GREEN): IpcErrorAlert and DeferredSectionCard completing desktop shell** - `65d4d16` (`feat(01-07): implement IpcErrorAlert and DeferredSectionCard completing desktop shell`)

## Files Created/Modified

- `src/main.tsx` — React 19 `StrictMode` application root mounting `App` onto `#root` after importing `./index.css`.
- `src/App.tsx` — Bounded dark-mode desktop shell calling `connectBackend()` in `useEffect` with teardown, rendering `SidebarNav`, `ControlBar`, `IpcErrorAlert`, `Dashboard` (`StatusSummary` + `LogStream`), full-height `Logs`, and `DeferredSectionCard`.
- `src/components/SidebarNav.tsx` — Fixed `224px` (`w-56`) 7-section primary navigation rail with `aria-current="page"`, 2px honey-amber active bar, and truncated `Profile: {activeProfile}` footer.
- `src/components/ControlBar.tsx` — Fixed `56px` (`h-14`) top transport header with `aria-live="polite"` lifecycle/mode badges, `Start Macro`/`Resume Macro`/`Pause Macro`/`Stop Macro` (`data-icon="inline-start"`), `Connecting…`/`Stopping…`, and zero-dialog emergency stop.
- `src/components/StatusSummary.tsx` — `Engine Snapshot` `Card` displaying 4 fixed `Display`-scale `tabular-nums` telemetry cells and pure `formatVirtualMs(ms)` helper.
- `src/components/LogStream.tsx` — `Live Log Stream` `Card` with `N / 500` tabular counter (`CardAction`), shadcn `Empty` state, bounded `ScrollArea`, semantic `Badge` severities, escaped monospace rows, and `fullHeight` toggle.
- `src/components/IpcErrorAlert.tsx` — Dismissible destructive shadcn `Alert` (`role="alert"`, `aria-live="polite"`) displaying `{code}: {message}`, next-step recovery guidance, conditional escaped `details`, and `aria-label="Dismiss error alert"`.
- `src/components/DeferredSectionCard.tsx` — Full shadcn `Card` placeholder for deferred Phase 7 sections (`Gather`, `Quests`, `Recovery`, `Calibration`, `Settings`) with `Return to Dashboard` and `Open Logs` actions.
- `src/test/App.test.tsx` — 10-test headless Vitest `mockIPC` component, FIFO overflow, XSS hygiene, 10 Hz `React.Profiler` re-render isolation, and static disk compliance suite.

## Decisions Made

- Used shadcn `CardAction` inside `LogStream`'s `CardHeader` for the `N / 500` tabular counter so the header uses `base-nova`'s built-in 2-column action slot rather than custom wrapper flex overrides.
- Placed `<AlertCircle aria-hidden="true" />` as a direct child of `<Alert>` (without manual sizing classes) and `<X data-icon="inline-start" aria-hidden="true" />` inside `<Button>` so shadcn Base UI CSS governs icon sizing everywhere per `.agents/skills/shadcn/rules/icons.md`.
- Batched the 515 overflow `emit(EVENT_LOG, ...)` calls via `Promise.all` inside a single `act()` in `src/test/App.test.tsx` so all 516 events flow through `mockIPC` event dispatch in order without hitting jsdom's 5s default timeout from 515 sequential full-list DOM diffs.

## Deviations from Plan

None - plan executed exactly as written.

## Issues Encountered

- **Initial Task 2 overflow test timeout in jsdom:** Awaiting 515 `emit(EVENT_LOG, ...)` calls sequentially inside a `for` loop triggered 515 separate React DOM commits of up to 500 `<li>` rows (~5.5s in jsdom, exceeding Vitest's 5000ms timeout). Dispatching all 515 `emit(EVENT_LOG, ...)` promises via `Promise.all` inside `act()` preserved full `mockIPC` event delivery and FIFO eviction order while completing the test in `353ms`.

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

- **Wave 6 Plan `01-09` (`src-tauri/`):** `pnpm build` cleanly emits `dist/index.html` and hashed CSS/JS assets ready for `tauri::generate_context!()`, and the `800×560` WebView2 visual layout / 10 Hz `tabular-nums` backstop (`D5`) is ready to be spot-checked under `pnpm tauri dev -- --dry-run`.
- **Wave 4 Disjointness:** Zero Rust/Cargo files or `package.json`/`pnpm-lock.yaml` were modified (strictly disjoint from sibling Plan `01-06` `ConfigStore`).

## Self-Check: PASSED

- Verified all 9 created/modified files (`src/main.tsx`, `src/App.tsx`, `src/components/SidebarNav.tsx`, `src/components/ControlBar.tsx`, `src/components/StatusSummary.tsx`, `src/components/LogStream.tsx`, `src/components/IpcErrorAlert.tsx`, `src/components/DeferredSectionCard.tsx`, `src/test/App.test.tsx`) exist on disk and match the `01-07-PLAN.md` file list with zero extraneous source or dependency changes.
- Verified all 6 atomic TDD commits (`cb0d36e`, `19f5ad6`, `15afa45`, `d1d7f63`, `a2e700a`, `65d4d16`) exist on branch `gsd/phase-01-workspace-foundation-external-safety-boundary-offline-test-h`, with every `feat(01-07):` commit preceded by a `test(01-07):` RED commit.
- Verified `pnpm.cmd typecheck && pnpm.cmd test --run && pnpm.cmd build` exited 0 with 29/29 passing tests (`13` in `src/test/ipc.test.ts`, `6` in `src/test/smoke.test.tsx`, `10` in `src/test/App.test.tsx`) and produced `dist/index.html` (0.48 kB), `dist/assets/index-Vq0IANSU.css` (52.90 kB), and `dist/assets/index-CzOtl9sV.js` (300.28 kB).

---
*Phase: 01-workspace-foundation-external-safety-boundary-offline-test-h*
*Completed: 2026-12-30*
