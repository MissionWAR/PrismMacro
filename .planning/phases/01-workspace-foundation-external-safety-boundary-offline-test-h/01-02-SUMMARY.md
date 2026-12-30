---
phase: 01-workspace-foundation-external-safety-boundary-offline-test-h
plan: "02"
subsystem: ui
tags: [pnpm, vite, react, typescript, tailwind-v4, shadcn-ui, base-ui, vitest, jsdom, tauri-mocks]

# Dependency graph
requires: []
provides:
  - Root pnpm frontend workspace (packageManager pnpm@10.26.1) with deterministic pnpm-lock.yaml
  - Vite 8 + React 19 + TypeScript 7.1.2 + Tailwind CSS v4 (@tailwindcss/vite) bundler and strict project-reference configs
  - shadcn/ui Base UI (base-nova) setup with 7 reviewed UI primitives (alert, badge, button, card, empty, scroll-area, separator) and cn() utility
  - Offline-safe dark-mode OKLCH theme contract in index.html and src/index.css with zero external CDN requests
  - Headless Vitest 5 jsdom test harness with Node CSPRNG WebCrypto shim and @tauri-apps/api/mocks (mockIPC + clearMocks) isolation
affects:
  - 01-05-PLAN.md
  - 01-07-PLAN.md
  - 01-09-PLAN.md
  - phase-07-ui-polish

# Actuals (#2632) & Plan Commit Ledger (#3968)
actuals:
  tokens: 45500
  basis: touched
  tasks: 3
  commits: 3
plan_head_before: e58ad19a501238603e6345f77b49896077d08d8d
plan_head_after: 98024dd9e32212e32e3a18871d27a92b59df4d63

# Tech tracking
tech-stack:
  added:
    - react@19.3.1
    - react-dom@19.3.1
    - zustand@5.1.1
    - lucide-react@1.97.0
    - "@tauri-apps/api@2.13.0"
    - "@base-ui/react@1.10.0"
    - clsx@2.1.1
    - tailwind-merge@3.7.3
    - class-variance-authority@0.7.1
    - vite@8.4.6
    - "@vitejs/plugin-react@6.4.0"
    - typescript@7.1.2
    - tailwindcss@4.3.5
    - "@tailwindcss/vite@4.3.5"
    - tw-animate-css@1.4.0
    - shadcn@4.24.1
    - "@tauri-apps/cli@2.13.1"
    - vitest@5.1.2
    - jsdom@31.3.0
    - "@testing-library/react@16.3.3"
    - "@testing-library/user-event@14.6.15"
    - "@testing-library/jest-dom@8.0.0"
  patterns:
    - Standard Tauri v2 root frontend layout with pnpm@10.26.1 and committed pnpm-lock.yaml (D-02, D-03)
    - Strict TypeScript 7.1.2 split project references (tsconfig.app.json + tsconfig.node.json) with @/* alias and explicit types field
    - shadcn/ui Base UI (base-nova) primitives using @base-ui/react render prop (zero Radix / asChild) and local @/lib/utils cn()
    - Offline-safe dark OKLCH semantic token system (#111318 canvas, #181B22 card/sidebar, #E5A93B honey-amber primary, #F05D5E destructive) with zero external HTTP/HTTPS assets
    - Headless Vitest jsdom setup with node:crypto randomFillSync WebCrypto shim and per-test cleanup() + clearMocks() isolation

key-files:
  created:
    - package.json
    - pnpm-lock.yaml
    - vite.config.ts
    - vitest.config.ts
    - tsconfig.json
    - tsconfig.app.json
    - tsconfig.node.json
    - components.json
    - index.html
    - src/index.css
    - src/lib/utils.ts
    - src/components/ui/alert.tsx
    - src/components/ui/badge.tsx
    - src/components/ui/button.tsx
    - src/components/ui/card.tsx
    - src/components/ui/empty.tsx
    - src/components/ui/scroll-area.tsx
    - src/components/ui/separator.tsx
    - src/test/setup.ts
    - src/test/smoke.test.tsx
  modified: []

key-decisions:
  - "Confirmed typescript@7.1.2 works cleanly with Vite 8.4.6 and Vitest 5.1.2; added explicit types: [\"vite/client\", \"node\"] to tsconfig.app.json for TS 7 ambient type resolution in src/test/*"
  - "Backed window.crypto.getRandomValues via randomFillSync(new Uint8Array(buffer.buffer, buffer.byteOffset, buffer.byteLength)) for zero-cast strict TypeScript 7 + @types/node 26 compatibility"
  - "Retained shadcn@4.24.1 pinned in devDependencies for @import \"shadcn/tailwind.css\" (provides Base UI data-horizontal/data-vertical custom variants used by Separator and ScrollArea) while removing unused @fontsource-variable/geist and cn packages introduced by shadcn init"
  - "Standardized all 7 UI primitives on local @/lib/utils cn() (clsx + tailwind-merge) and transition-colors (replacing transition-all in button.tsx and badge.tsx to honor 01-UI-SPEC.md)"

patterns-established:
  - "Frontend Verification Gate: pnpm.cmd typecheck && pnpm.cmd test --run validates TypeScript 7 + headless Vitest jsdom/mockIPC in < 5s"
  - "Base UI Polymorphic Composition: <Button render={<a href=\"...\" />} nativeButton={false}> renders an anchor with role=\"button\" (never Radix asChild)"
  - "IPC Mock Isolation: src/test/setup.ts runs cleanup() and clearMocks() in afterEach, resetting window.__TAURI_INTERNALS__ so invoke() handlers never leak across tests"

requirements-completed:
  - FOUND-04

coverage:
  - id: D1
    description: "Root pnpm frontend workspace (pnpm@10.26.1, pnpm-lock.yaml), Vite 8 + React 19 + TypeScript 7.1.2 + Tailwind v4 configuration with @/* path alias"
    requirement: FOUND-04
    verification:
      - kind: other
        ref: "pnpm.cmd typecheck"
        status: pass
    human_judgment: false
  - id: D2
    description: "cn() utility merging conditional classes and resolving conflicting Tailwind utilities via clsx and tailwind-merge"
    requirement: FOUND-04
    verification:
      - kind: unit
        ref: "src/test/smoke.test.tsx#merges conditional classes and resolves conflicting Tailwind utilities via cn()"
        status: pass
    human_judgment: false
  - id: D3
    description: "shadcn/ui Base UI (base-nova) setup with all 7 Phase 1 primitives (alert, badge, button, card, empty, scroll-area, separator), Base UI render composition, and data-icon slots"
    requirement: FOUND-04
    verification:
      - kind: unit
        ref: "src/test/smoke.test.tsx#renders all 7 shadcn/ui Base UI primitives with Base UI render composition and data-icon"
        status: pass
      - kind: other
        ref: "pnpm.cmd typecheck"
        status: pass
    human_judgment: false
  - id: D4
    description: "Headless Vitest jsdom WebCrypto getRandomValues shim backed by node:crypto randomFillSync"
    requirement: FOUND-04
    verification:
      - kind: unit
        ref: "src/test/smoke.test.tsx#provides cryptographic bytes via the jsdom window.crypto.getRandomValues shim"
        status: pass
    human_judgment: false
  - id: D5
    description: "Headless Tauri mockIPC command responses, structured IpcError rejections, prism://snapshot & prism://log event delivery, and afterEach clearMocks() isolation"
    requirement: FOUND-04
    verification:
      - kind: integration
        ref: "src/test/smoke.test.tsx#mocks Tauri invoke responses, structured IpcError rejections, and prism:// event streams"
        status: pass
      - kind: integration
        ref: "src/test/smoke.test.tsx#clears Tauri IPC mocks between tests via afterEach clearMocks()"
        status: pass
    human_judgment: false
  - id: D6
    description: "Offline-safe dark-mode OKLCH theme contract in index.html and src/index.css plus Base UI primitive inventory check on disk with zero external CDN requests or @radix-ui imports"
    requirement: FOUND-04
    verification:
      - kind: unit
        ref: "src/test/smoke.test.tsx#enforces offline-safe dark theme, OKLCH tokens, and Base UI primitive inventory on disk"
        status: pass
    human_judgment: false

# Metrics
duration: 8min
completed: 2026-12-30
status: complete
---

# Phase 01 Plan 02: Frontend Toolchain, shadcn/ui Base UI Primitives & Headless Vitest Harness Summary

**Bootstrapped the root pnpm + Vite 8 + React 19 + TypeScript 7.1.2 + Tailwind CSS v4 workspace, installed 7 reviewed shadcn/ui Base UI (`base-nova`) primitives on Prism Macro's dark OKLCH token palette, and verified headless Vitest `jsdom` + `@tauri-apps/api/mocks` IPC/event isolation.**

## Performance

- **Duration:** 8 min
- **Started:** 2026-12-30T19:43:55Z
- **Completed:** 2026-12-30T19:51:51Z
- **Tasks:** 3
- **Files modified:** 20

## Accomplishments

- Initialized the root frontend workspace per D-02/D-03 with `packageManager: "pnpm@10.26.1"`, locked `pnpm-lock.yaml`, `vite.config.ts` (Tauri v2 port `1420`, Rust watch exclusions), `vitest.config.ts` (`jsdom` + `./src/test/setup.ts`), and strict TypeScript 7.1.2 project references (`tsconfig.json`, `tsconfig.app.json`, `tsconfig.node.json`).
- Initialized `shadcn/ui` on the Base UI `base-nova` preset (`components.json`), installed and reviewed all 7 Phase 1 UI primitives under `src/components/ui/`, implemented `cn()` with `clsx` + `tailwind-merge`, and applied the `01-UI-SPEC.md` dark OKLCH semantic token system in `index.html` and `src/index.css` with zero external CDN assets.
- Proved headless frontend verification (`FOUND-04`) via 6 passing Vitest specs covering `cn()`, all 7 Base UI primitives (including Base UI `render` composition and `data-icon="inline-start"`), Node CSPRNG WebCrypto shimming, `mockIPC(..., { shouldMockEvents: true })` command/error/`prism://snapshot`/`prism://log` flows, `afterEach` `clearMocks()` isolation, and disk-level offline dark-mode/Base-UI invariants.

## Installed UI Primitive Inventory (Closes `01-UI-SPEC.md` Checker Dimension 7)

Re-enumerated directly from `src/components/ui/*.tsx` after `shadcn` initialization and review:

| File | Exported Primitives | Backing Library |
|------|---------------------|-----------------|
| `src/components/ui/alert.tsx` | `Alert`, `AlertTitle`, `AlertDescription`, `AlertAction` | Semantic HTML + `cva` + `@/lib/utils` |
| `src/components/ui/badge.tsx` | `Badge`, `badgeVariants` | `@base-ui/react/use-render`, `@base-ui/react/merge-props`, `cva`, `@/lib/utils` |
| `src/components/ui/button.tsx` | `Button`, `buttonVariants` | `@base-ui/react/button`, `cva`, `@/lib/utils` |
| `src/components/ui/card.tsx` | `Card`, `CardHeader`, `CardFooter`, `CardTitle`, `CardAction`, `CardDescription`, `CardContent` | Semantic HTML + `@/lib/utils` |
| `src/components/ui/empty.tsx` | `Empty`, `EmptyHeader`, `EmptyTitle`, `EmptyDescription`, `EmptyContent`, `EmptyMedia` | Semantic HTML + `cva` + `@/lib/utils` |
| `src/components/ui/scroll-area.tsx` | `ScrollArea`, `ScrollBar` | `@base-ui/react/scroll-area`, `@/lib/utils` |
| `src/components/ui/separator.tsx` | `Separator` | `@base-ui/react/separator`, `@/lib/utils` |

Zero `@radix-ui/*` packages or `asChild` props exist in `package.json` or `src/components/ui/*.tsx`.

## Task Commits

Each task was committed atomically:

1. **Task 1: Bootstrap pnpm + Vite 8 + React 19 + TypeScript + Vitest jsdom/mockIPC vertical tracer slice** - `10ddc0c` (`feat(01-02): bootstrap pnpm, Vite 8, React 19, TS 7, and Vitest mockIPC tracer`)
2. **Task 2: Initialize shadcn/ui Base UI (base-nova) preset, install 7 UI primitives, and apply the dark OKLCH theme contract** - `89d9cab` (`feat(01-02): initialize shadcn base-nova UI primitives and dark OKLCH theme`)
3. **Task 3: Verify shadcn Base UI primitives, dark-mode offline contract, and mockIPC isolation in headless Vitest** - `98024dd` (`test(01-02): verify Base UI primitives, dark theme contract, and mockIPC isolation`)

## Files Created/Modified

- `package.json` — Root `pnpm@10.26.1` manifest, pinned React 19 / Vite 8 / TypeScript 7.1.2 / Tailwind v4 / Base UI / Tauri v2 / Vitest 5 dependencies, and scripts (`dev`, `build`, `preview`, `typecheck`, `test`, `tauri`).
- `pnpm-lock.yaml` — Deterministic frontend lockfile.
- `vite.config.ts` — Vite 8 config with `@vitejs/plugin-react`, `@tailwindcss/vite`, `@` -> `./src` alias, Tauri port `1420`, and `src-tauri`/`crates` watch exclusions.
- `vitest.config.ts` — Vitest 5 `jsdom` config wired to `./src/test/setup.ts` and `@` alias.
- `tsconfig.json`, `tsconfig.app.json`, `tsconfig.node.json` — Strict TypeScript 7.1.2 project references and `@/*` path resolution.
- `components.json` — `shadcn/ui` Base UI (`base-nova`) Vite + Tailwind v4 configuration (`lucide` icon library).
- `index.html` — Offline-safe dark-mode root HTML shell (`class="dark"`, `color-scheme: dark`, `#111318`, `#root`).
- `src/index.css` — Tailwind CSS v4 + `tw-animate-css` + `shadcn/tailwind.css`, Prism Macro dark OKLCH semantic tokens, `@theme inline` font/color/radius mappings, and `prefers-reduced-motion` rules.
- `src/lib/utils.ts` — `cn()` helper combining `clsx` and `tailwind-merge`.
- `src/components/ui/{alert,badge,button,card,empty,scroll-area,separator}.tsx` — 7 reviewed Base UI primitives using `@/lib/utils`.
- `src/test/setup.ts` — Vitest `jsdom` setup with `@testing-library/jest-dom/vitest`, Node CSPRNG `randomFillSync` WebCrypto shim, and `afterEach` `cleanup()` + `clearMocks()`.
- `src/test/smoke.test.tsx` — 6 headless Vitest specs verifying `cn()`, all 7 Base UI primitives, WebCrypto shim, `mockIPC` commands/errors/`prism://` events, `clearMocks()` isolation, and disk-level dark-mode/offline invariants.

## Decisions Made

- **TypeScript 7.1.2 Verified Live (Assumption A3):** `typescript@7.1.2` installed cleanly and passes `pnpm.cmd typecheck` with Vite 8.4.6 and Vitest 5.1.2 without needing a 5.x fallback.
- **Keep `shadcn@4.24.1` in `devDependencies`:** `@import "shadcn/tailwind.css";` provides the `@custom-variant data-horizontal` and `data-vertical` variants consumed by Base UI `Separator` and `ScrollArea`; moving it from `dependencies` to pinned `devDependencies` keeps runtime dependencies clean.
- **Local `cn()` over `cn` npm package:** Replaced `shadcn@4.24.1`'s auto-added `cn` package re-export with local `clsx` + `tailwind-merge` in `src/lib/utils.ts` and updated all 7 UI primitives to import `cn` from `@/lib/utils`.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] Added explicit `"types": ["vite/client", "node"]` to `tsconfig.app.json` and zero-cast `Uint8Array` view in `src/test/setup.ts`**
- **Found during:** Task 1 (`pnpm.cmd typecheck`)
- **Issue:** TypeScript 7.1.2 defaults `types` to empty when omitted, so `node:crypto` and `NodeJS.ArrayBufferView` in `src/test/setup.ts` failed `tsc --noEmit`; `@types/node@26.6.12` also tightened `NodeJS.ArrayBufferView` casting.
- **Fix:** Added `"types": ["vite/client", "node"]` to `tsconfig.app.json` and wrapped `buffer` via `new Uint8Array(buffer.buffer, buffer.byteOffset, buffer.byteLength)` for `randomFillSync`.
- **Files modified:** `tsconfig.app.json`, `src/test/setup.ts`
- **Verification:** `pnpm.cmd typecheck && pnpm.cmd test --run src/test/smoke.test.tsx` exited 0.
- **Committed in:** `10ddc0c` (Task 1 commit)

**2. [Rule 3 - Blocking] Used `--base base --preset nova` for `shadcn@4.24.1` CLI and normalized generated primitives**
- **Found during:** Task 2 (`shadcn@latest init` & post-install component review)
- **Issue:** Latest `shadcn@4.24.1` CLI rejects `--preset base-nova` in favor of `--base base --preset nova` (which writes `"style": "base-nova"` to `components.json`). Additionally, `shadcn init` installed unused `@fontsource-variable/geist` and `cn`, generated `import { cn } from "cn"` across components, left an unused `import * as React` in `scroll-area.tsx`, omitted `import type * as React` in `empty.tsx`, and emitted `transition-all` in `button.tsx`/`badge.tsx`.
- **Fix:** Ran `pnpm.cmd dlx shadcn@latest init --base base --preset nova -t vite -y`, pruned `@fontsource-variable/geist` and `cn`, pinned `shadcn@4.24.1` in `devDependencies`, implemented `src/lib/utils.ts` via `clsx` + `tailwind-merge`, updated all 7 primitives to import `@/lib/utils`, fixed `React` imports in `scroll-area.tsx`/`empty.tsx`, and changed `transition-all` to `transition-colors` in `button.tsx`/`badge.tsx`.
- **Files modified:** `package.json`, `pnpm-lock.yaml`, `src/lib/utils.ts`, `src/components/ui/*.tsx`
- **Verification:** `pnpm.cmd typecheck` exited 0 with zero diagnostics.
- **Committed in:** `89d9cab` (Task 2 commit)

---

**Total deviations:** 2 auto-fixed (2 blocking toolchain/CLI mismatches)
**Impact on plan:** Both fixes strictly preserve the locked plan contract (`FOUND-04`, `D-02`, `D-03`, `D-16`, `01-UI-SPEC.md`) with zero scope creep.

## Issues Encountered

- In `src/test/smoke.test.tsx`, Base UI `<Button render={<a href="#docs" />} nativeButton={false}>` renders an `<a>` tag carrying `role="button"` (rather than `role="link"`), and `@tauri-apps/api/mocks` `clearMocks()` resets `window.__TAURI_INTERNALS__` to `{}` (removing `invoke`) rather than `undefined`. Updated Test 2 and Test 5 assertions to match the real Base UI / Tauri v2 mock semantics, after which all 6 tests passed in 2.81s.

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

- Wave 3 (`01-05` typed `src/lib/ipc.ts` + Zustand `macroStore.ts`) and Wave 4 (`01-07` 7-section desktop shell) can immediately import all 7 Base UI primitives, `cn()`, dark OKLCH theme tokens, and the headless Vitest `jsdom` + `mockIPC` test harness.
- Zero Rust or Cargo files were touched in this plan, keeping Wave 1 cleanly decoupled from Plan `01-01`.

## Self-Check: PASSED

- Verified all 20 created frontend artifacts exist on disk (`package.json`, `pnpm-lock.yaml`, `vite.config.ts`, `vitest.config.ts`, `tsconfig*.json`, `components.json`, `index.html`, `src/index.css`, `src/lib/utils.ts`, all 7 `src/components/ui/*.tsx`, `src/test/setup.ts`, `src/test/smoke.test.tsx`).
- Verified all 3 task commits exist in git history (`10ddc0c`, `89d9cab`, `98024dd`) on branch `gsd/phase-01-workspace-foundation-external-safety-boundary-offline-test-h`.
- Verified `pnpm.cmd typecheck && pnpm.cmd test --run` exited 0 with 6/6 passing tests in 2.81s.

---
*Phase: 01-workspace-foundation-external-safety-boundary-offline-test-h*
*Completed: 2026-12-30*
