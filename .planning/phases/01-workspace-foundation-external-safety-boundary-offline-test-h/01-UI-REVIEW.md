# Phase 01 — UI Review

**Audited:** 2026-12-31
**Baseline:** `01-UI-SPEC.md` (approved 2026-12-30)
**Screenshots:** not captured (no dev server running on localhost:3000, 5173, 8080, or 1420 — code-only audit)
**Interaction captures:** off (`workflow.ui_interaction_capture` is `false`; all interaction findings below are code-derived)

---

## Pillar Scores

| Pillar | Score | Key Finding |
|--------|-------|-------------|
| 1. Copywriting | 3/4 | All contract strings match verbatim with zero generic labels, but PascalCase `GameplayPhase` variants (`ClaimingHive`, `ReturningToHive`) render unformatted and `IpcErrorAlert` omits `translate="no"` on `Prism Macro`. |
| 2. Visuals | 2/4 | Clear focal hierarchy, but `IpcErrorAlert` overrides `Alert`'s grid (breaking destructive description tint and double-shifting the icon), `StatusSummary` truncates ≥1h `Virtual Time`/`ReturningToHive` at default `1024px`, `ControlBar` risks clipping `Stop Macro` at `800px`, and `LogStream` fixed `h-64` forces page scroll at `680px`. |
| 3. Color | 2/4 | OKLCH tokens and 4-slot honey-amber accent discipline match the contract with zero hardcoded hexes in `src/`, but `button.tsx` and `badge.tsx` keep 11 `dark:` overrides, leave `--destructive-foreground` unused, and drop `Stop Macro`/`Error` contrast to ~4.06:1 (~3.42:1 hover), failing WCAG AA 4.5:1. |
| 4. Typography | 2/4 | `tabular-nums`, `text-balance`, and `…` ellipses are consistent, but `font-medium` (500) creates a 3rd active weight, `button.tsx` `size="sm"` introduces a 5th size (`text-[0.8rem]` = 12.8px), and `Inter`/`JetBrains Mono` are unbundled offline so Windows silently falls back to system fonts. |
| 5. Spacing | 3/4 | Fixed shell dimensions (`w-56`, `h-14`, `h-9`, `1024×680`/`800×560`) and `flex`/`gap-*` rules (zero `space-x-*`/`space-y-*`) match the contract; minor off-scale `12px`/`10px`/`6px`/`2px` utilities remain in sidebar, log stream, alert, and Base UI primitives. |
| 6. Experience Design | 2/4 | Strong headless test coverage, 10 Hz atomic selector isolation, and zero-dialog emergency stop, but `LogStream` neither tail-pins nor renders newest-first (streaming new logs below the fold) and uses index-shifted keys on a 500-entry FIFO list; startup hydration failure deadlocks transport controls with no Retry action; no React `ErrorBoundary` exists. |

**Overall: 14/24**

---

## Top 3 Priority Fixes

1. **Tail-pin `LogStream` and replace index-based React keys with monotonic IDs** — New live `prism://log` events stream off-screen below the `h-64` fold once >10 rows arrive (violating `01-UI-SPEC.md`'s tail-pinned/newest stream contract), and once 500 entries are reached every FIFO eviction shifts all 500 array indexes, forcing React to remount all 500 `<li>` rows on every log tick — Attach a monotonic `seq` ID to each `LogEvent` wrapper in `src/store/macroStore.ts:69-74`, key `<li>` by `entry.seq` in `src/components/LogStream.tsx:97`, and auto-scroll the `ScrollArea` viewport to the bottom when pinned (or prepend newest-first).
2. **Fix WCAG AA destructive contrast failure and remove `dark:` overrides in `button.tsx` and `badge.tsx`** — `Stop Macro` (emergency halt) and `Error` log badges render `text-destructive` (`#F05D5E`) on `dark:bg-destructive/20` (`~#44282E`), producing ~4.06:1 contrast (~3.42:1 on hover), failing WCAG AA 4.5:1 and violating `01-UI-SPEC.md`'s no-`dark:`-overrides rule while leaving `--destructive-foreground` (`#111318`) unused — Update `destructive` variants in `src/components/ui/button.tsx:18` and `src/components/ui/badge.tsx:15` to `bg-destructive text-destructive-foreground hover:bg-destructive/90` (5.7:1 contrast) and strip all 11 `dark:` utility overrides from both primitives.
3. **Eliminate startup hydration failure deadlock and add a root React `ErrorBoundary`** — When initial `get_snapshot` fails (`BACKEND_UNAVAILABLE`), `macroStore.ts:97-102` sets `hydrated: true` with `snapshot: null`, causing `ControlBar.tsx:42-46` to display `Idle` while all transport buttons stay permanently disabled with no Retry control, and any uncaught UI render error unmounts the entire desktop shell (including `Stop Macro`) — Display a `Disconnected` badge when `hydrated && snapshot === null`, add a `Retry Connection` button in `IpcErrorAlert.tsx` calling `useMacroStore.getState().hydrate()`, and wrap `<App />` in `src/main.tsx:11-15` (and `<main>` in `src/App.tsx:26`) with a React `ErrorBoundary` fallback.

---

## Detailed Findings

### Pillar 1: Copywriting (3/4)

**Contract compliance:** Zero generic labels (`Submit`, `Click Here`, `OK`, `Cancel`, `Save`, `went wrong`, `try again`) found across `src/App.tsx` and `src/components/*.tsx`. All declared `01-UI-SPEC.md` Copywriting Contract strings match verbatim:
- Transport CTAs: `Start Macro`, `Resume Macro`, `Pause Macro`, `Stop Macro`, `Stopping…` (`src/components/ControlBar.tsx:86,97,111,127`)
- Hydration state: `Connecting…` with typographic ellipsis `…` (`src/components/ControlBar.tsx:42`, `src/components/StatusSummary.tsx:47,49`)
- Empty state: `No activity logged yet` / `Select Start Macro to begin a dry-run session and stream live engine events here.` (`src/components/LogStream.tsx:83-86`)
- Deferred sections: `{section} controls are planned for Phase 7` / `This workspace shell verifies navigation and live IPC status. Return to Dashboard or Logs to run and inspect dry-run sessions.` (`src/components/DeferredSectionCard.tsx:20-24`)
- Error banner: `{error.code}: {error.message}` + `Check that the Prism Macro backend is running, then retry the action.` (`src/components/IpcErrorAlert.tsx:24,28-29`)

**Findings:**
- **WARNING — Raw PascalCase `GameplayPhase` identifiers rendered directly (`src/components/StatusSummary.tsx:49,78`):** `src/types/generated/GameplayPhase.ts:6` defines `"ClaimingHive"` and `"ReturningToHive"`. Rendering `snapshot.phase` verbatim exposes unspaced Rust enum names to end users. Add a `formatGameplayPhase(phase)` lookup map (`ClaimingHive` -> `Claiming Hive`, `ReturningToHive` -> `Returning to Hive`).
- **WARNING — Missing `translate="no"` on `Prism Macro` brand name (`src/components/IpcErrorAlert.tsx:28`):** `01-UI-SPEC.md` requires wrapping `Prism Macro` in `translate="no"` where applicable; `SidebarNav.tsx:47` does so, but `IpcErrorAlert.tsx:28` renders plain `Prism Macro` inside the recovery guidance text.
- **WARNING — Internal engineering jargon in user-facing card descriptions (`src/components/StatusSummary.tsx:62-63`, `src/components/LogStream.tsx:61-62`):** Descriptions read `Live backend telemetry streamed over prism://snapshot` and `Capped ring buffer streamed over prism://log`. Acceptable for a Phase 1 engineering skeleton, but should be replaced with player-facing copy before Phase 7 (`PROJECT.md` targets non-technical BSS players).

### Pillar 2: Visuals (2/4)

*Note: Visual findings are code-derived (screenshots not captured because no dev server was running).*

**Strengths:** Clear Dashboard visual hierarchy (sole honey-amber `Start Macro` CTA in top bar -> 4-cell `Engine Snapshot` readout -> recessed `#111318` `Live Log Stream` well). Every decorative `lucide-react` icon carries `aria-hidden="true"`, zero icon-only buttons lack accessible labels, and no raw `<hr>` tags exist (`Separator` is used in `SidebarNav.tsx:52,90`).

**Findings:**
- **WARNING — `IpcErrorAlert` overrides shadcn `Alert`'s grid layout, breaking destructive description styling and double-shifting the icon (`src/components/IpcErrorAlert.tsx:16-26` vs `src/components/ui/alert.tsx:6-13`):**
  - `alert.tsx:6` sets a CSS grid with `*:[svg]:translate-y-0.5` and `alert.tsx:12` styles `*:data-[slot=alert-description]:text-destructive/90` using direct-child `*:` targeting.
  - `IpcErrorAlert.tsx:20` overrides `grid` with `className="flex items-start justify-between gap-4"`, wraps `<AlertTitle>` and `<AlertDescription>` inside an extra `<div>` (preventing `*:data-[slot=alert-description]` from matching so the description stays muted neutral instead of destructive-tinted), adds `mt-0.5` on `<AlertCircle>` (line 21) on top of `*:[svg]:translate-y-0.5` (double 4px downward shift), and ignores the exported `AlertAction` slot (`alert.tsx:65`).
- **WARNING — `StatusSummary` 4-column grid truncates `Virtual Time` (≥1h) and long `Phase` labels at default `1024px` window (`src/components/StatusSummary.tsx:66,78,84`, `src-tauri/tauri.conf.json:15`):**
  - At the default `1024px` window width (`224px` sidebar -> `800px` main -> `752px` card -> `720px` content minus `48px` gaps), `lg:grid-cols-4` yields `168px` per cell.
  - `24px` (`text-2xl`) `JetBrains Mono` has ~`14.4px` glyph width; `01:01:01.250` (12 chars ≈ `173px`) and `"ReturningToHive"` (~`186px`) exceed `168px` and will clip via `truncate`. Use `xl:grid-cols-4` (or `grid-cols-[minmax(0,1fr)_minmax(0,1.25fr)_minmax(0,1.25fr)_minmax(0,0.75fr)]`) so 12-hour soak timestamps never truncate at `1024px`.
- **WARNING — `ControlBar` crowding risk at minimum `800px` window width (`src/components/ControlBar.tsx:56-129`, `src/components/ui/badge.tsx:7`, `src/App.tsx:24`):**
  - At `800px` minimum width (`tauri.conf.json:17`), the header spans `576px` (`800 - 224`). Left badges (`Connecting…` + `Dry-Run`) inherit `shrink-0 whitespace-nowrap` from `badge.tsx:7` (~`163px`), right transport buttons are `shrink-0` (~`371px`), plus `px-4` (`32px`) and `gap-4` (`16px`) = `~582px > 576px`. Because `App.tsx:24` sets `overflow-hidden`, the rightmost `Stop Macro` emergency halt button risks horizontal clipping at `800px`. Allow badges to shrink (`shrink min-w-0`) or tighten header gap/padding (`gap-2`) at narrow widths, and verify live in WebView2.
- **WARNING — Fixed `h-64` on Dashboard `LogStream` forces `<main>` vertical scrolling at default `680px` height (`src/components/LogStream.tsx:49,73`, `src/App.tsx:26`):**
  - At `680px` default height, `ControlBar` (`56px`) + `main` padding (`48px`) + `h1` (`22px`) + `gap-6`×2 (`48px`) + `StatusSummary` (~`156px`) + `LogStream` card with fixed `h-64` (~`366px`) totals `~696px > 680px`. Making Dashboard `LogStream` use `flex-1 min-h-48` instead of `shrink-0` + `h-64` fills the desktop window cleanly without outer page scrollbars.

### Pillar 3: Color (2/4)

**Token & usage audit (`src/**/*.tsx`, `src/index.css`, `index.html`):**
- Semantic OKLCH variables in `src/index.css:7-37` accurately represent the contract palette (`#111318`, `#181B22`, `#E5A93B`, `#F05D5E`) with 60/30/10 surface distribution and `<html class="dark" style="color-scheme: dark">` + `<meta name="theme-color" content="#111318" />` in `index.html:2-6`.
- Hardcoded hex / `rgb()` in `src/`: **0** occurrences.
- Accent (`bg-primary` / `text-primary` / `ring-ring`) usage in app components: **strictly 4 reserved slots** (`Start Macro`/`Resume Macro` default `Button` in `ControlBar.tsx:78,89`, active sidebar 2px indicator + icon in `SidebarNav.tsx:76,83`, `Running` badge in `ControlBar.tsx:25`, and `:focus-visible` ring).

**Findings:**
- **WARNING — WCAG AA contrast failure (~4.06:1 rest, ~3.42:1 hover) on `Stop Macro` button and `Error` severity badges (`src/components/ui/button.tsx:18`, `src/components/ui/badge.tsx:15`, `src/index.css:23`):**
  - `01-UI-SPEC.md` specifies `--destructive` (`#F05D5E`) paired with `--destructive-foreground` (`#111318`) for 5.7:1 contrast on `Stop Macro` and `Error` badges.
  - Installed `base-nova` primitives render `bg-destructive/10 dark:bg-destructive/20 text-destructive` (`dark:hover:bg-destructive/30`), blending 20% `#F05D5E` over `#181B22` (`~#44282E`). `#F05D5E` on `#44282E` yields **4.06:1** (hover **3.42:1**), failing WCAG AA `4.5:1` for normal text (`12px` badge, `14px` button), and leaves `--destructive-foreground` completely unreferenced across the entire codebase.
- **WARNING — 11 manual `dark:` utility overrides retained in `button.tsx` and `badge.tsx` (`src/components/ui/button.tsx:6,12,16,18`, `src/components/ui/badge.tsx:7,15,19`):**
  - Violates `01-UI-SPEC.md` Color rule: *"Components consume semantic CSS variables ... never raw Tailwind palette classes or manual `dark:` overrides."* (`src/test/App.test.tsx`'s static check skipped `src/components/ui/*.tsx`, so these 11 `dark:` classes slipped through.)

### Pillar 4: Typography (2/4)

**Font size & weight distribution across `src/`:**
- App TSX (`src/App.tsx`, `src/components/*.tsx`):
  - Sizes (4): `text-xs` (12), `text-[18px]` (5), `text-2xl` (4), `text-sm` (2)
  - Weights: `font-semibold` (19) + implicit `400`
- Installed UI Primitives (`src/components/ui/*.tsx`):
  - Sizes (4): `text-sm` (9), `text-xs` (2), `text-base` (1), `text-[0.8rem]` (1)
  - Weights: `font-medium` (5 — `alert.tsx:39`, `badge.tsx:7`, `button.tsx:6`, `card.tsx:39`, `empty.tsx:63`)

**Findings:**
- **WARNING — 3rd rendered font weight (`font-medium` = 500) violates the 2-weight (`400`, `600`) contract (`src/components/ui/button.tsx:6`, `src/components/ui/alert.tsx:39`, `src/components/ui/empty.tsx:63`):**
  - All transport buttons (`Start Macro`, `Pause Macro`, `Stop Macro`), `AlertTitle` in `IpcErrorAlert.tsx:23`, and `EmptyTitle` in `LogStream.tsx:83` render at weight `500` instead of `400` or `600`. Update primitive defaults or component classes to `font-semibold` (600) so only weights `400` and `600` render.
- **WARNING — 5th rendered font size (`text-[0.8rem]` = 12.8px) outside the 4-size contract (`src/components/ui/button.tsx:25`, used in `src/components/IpcErrorAlert.tsx:44` and `src/components/DeferredSectionCard.tsx:30,39`):**
  - `Button` `size="sm"` sets `text-[0.8rem]` (`12.8px`), adding an undeclared size alongside `12px`, `14px`, `18px`, and `24px`. Change `sm` to `text-xs` (`12px`) or `text-sm` (`14px`).
- **WARNING — `Inter` and `JetBrains Mono` are not bundled offline (`src/index.css:40-42`, `package.json`):**
  - `01-UI-SPEC.md` specifies `Inter` and `JetBrains Mono`, and `index.html` strictly avoids external CDN links, yet neither `@fontsource` packages nor local `.woff2` `@font-face` files exist in `src/` or `public/`. Standard Windows 10/11 desktops lack both fonts, so the app silently falls back to `Segoe UI` and `Cascadia Code`/`Consolas`.
- **WARNING — Arbitrary `text-[18px]` used 5 times instead of Tailwind `text-lg` (`src/App.tsx:28`, `src/components/SidebarNav.tsx:48`, `src/components/StatusSummary.tsx:58`, `src/components/LogStream.tsx:57`, `src/components/DeferredSectionCard.tsx:19`):**
  - Standard Tailwind `text-lg` is `1.125rem` (`18px`); replace `text-[18px]` with `text-lg` to avoid arbitrary font-size utilities.

### Pillar 5: Spacing (3/4)

**Spacing class distribution in App TSX (`src/App.tsx`, `src/components/*.tsx`):**
- On-scale (multiples of 4 matching declared tokens `4, 8, 16, 24, 32, 48, 64px`): `gap-2` (8), `gap-1` (6), `gap-4` (3), `px-4` (3), `p-6` (1), `gap-6` (1), `py-12` (1), plus fixed shell dimensions `w-56` (`224px`), `h-14` (`56px`), `h-9` (`36px`) and `tauri.conf.json` `1024×680` / `800×560`.
- `space-x-*` / `space-y-*`: **0** occurrences (100% `flex`/`gap-*` compliance).
- Off-scale in App TSX: `p-3` (2), `px-3` (1), `py-3` (1), `inset-y-1.5` (1), `mt-0.5` (1).

**Findings:**
- **WARNING — Off-scale `12px`, `6px`, and `2px` spacing values in app components (`src/components/SidebarNav.tsx:55,67,76,91`, `src/components/LogStream.tsx:94`, `src/components/IpcErrorAlert.tsx:21`):**
  - `01-UI-SPEC.md` declares tokens `4, 8, 16, 24, 32, 48, 64px` (`Exceptions: none`). `SidebarNav` uses `p-3`, `px-3`, `py-3` (`12px`) and `inset-y-1.5` (`6px`); `LogStream` list uses `p-3` (`12px`); `IpcErrorAlert` uses `mt-0.5` (`2px`). Snap these to `p-2`/`p-4`, `inset-y-1` (`4px`), and remove `mt-0.5`.
- **WARNING — Non-4px spacing in Base UI primitives (`src/components/ui/button.tsx:23-25`, `src/components/ui/alert.tsx:6`, `src/components/ui/badge.tsx:7`, `src/components/LogStream.tsx:78`):**
  - `button.tsx` `default` size renders `gap-1.5` (`6px`, vs contract's `gap-1` `4px` icon-to-label gap) and `px-2.5` (`10px`); `alert.tsx:6` uses `gap-0.5` (`2px`) and `px-2.5` (`10px`); `Empty` in `LogStream.tsx:78` uses `gap-4` (`16px`) where `01-UI-SPEC.md` assigns `xl` (`32px` / `gap-8`) to empty-state inner spacing.

### Pillar 6: Experience Design (2/4)

*Note: Interaction-capture was off (`workflow.ui_interaction_capture: false`); state coverage and interaction findings are code-derived.*

**State coverage matrix:**
- Pre-hydration loading: Implemented (`ControlBar.tsx:42-53`, `StatusSummary.tsx:45-53`).
- Empty state (`logs.length === 0`): Implemented (`LogStream.tsx:77-89`).
- Structured IPC error state: Implemented (`src/lib/ipc.ts:138-183`, `IpcErrorAlert.tsx`).
- Emergency halt (zero dialog, bypasses `pendingCommand`): Implemented (`ControlBar.tsx:49-53`, `macroStore.ts:183`).
- 10 Hz re-render isolation: Verified (`SidebarNav`, `ControlBar` use atomic primitive selectors).
- React Error Boundary: **Missing**.
- Log tail-pinning / auto-scroll: **Missing**.
- Startup hydration error recovery: **Missing**.

**Findings:**
- **WARNING — `LogStream` neither tail-pins/auto-scrolls nor orders newest-first (`src/components/LogStream.tsx:90-120`, `src/store/macroStore.ts:69-74`):**
  - `01-UI-SPEC.md` explicitly specifies *"newest or tail-pinned monospace rows"* and *"a scrollable tail-pinned list with `N / 500` (capped at `500 / 500`)"*.
  - `macroStore.ts:73` appends to the end of `logs`, while `LogStream.tsx` has zero scroll refs/effects (`useRef`/`useEffect`/`scrollTop`) and does not reverse the list. Once entries exceed ~10 lines (`h-64`), live events stream invisibly below the fold unless the user manually scrolls down repeatedly.
- **WARNING — Unstable array-index React `key` on 500-entry FIFO ring buffer (`src/components/LogStream.tsx:97`):**
  - `key={`${entry.timestampMs}-${entry.level}-${entry.target}-${index}`}` shifts `index` for all 500 rows on every eviction after `logs.length === 500`, forcing React to unmount/remount all 500 `<li>` + `<Badge>` DOM nodes on every single `prism://log` event and breaking scroll position / text selection during overnight runs. Assign a stable monotonic `seq` counter in `macroStore.ts`.
- **WARNING — Unrecoverable startup hydration failure state (`src/store/macroStore.ts:97-102`, `src/components/ControlBar.tsx:42-53`, `src/components/IpcErrorAlert.tsx:16-54`):**
  - If initial `get_snapshot` fails (`BACKEND_UNAVAILABLE`), `macroStore` sets `hydrated: true` while `snapshot` stays `null`. `ControlBar.tsx:42` then falls back to `"Idle"` (`lifecycle ?? "Idle"`) while `canStart` evaluates `lifecycle === "Idle"` (`null === "Idle"` -> `false`), leaving the user staring at an `Idle` badge with all 3 transport buttons permanently disabled and no Retry button despite `IpcErrorAlert`'s instruction *"then retry the action."*
- **WARNING — No React `ErrorBoundary` wrapping the shell (`src/main.tsx:11-15`, `src/App.tsx:15-45`):**
  - An unhandled render exception in any view tears down the entire React tree (including `ControlBar` and `Stop Macro`). Add an `ErrorBoundary` around `<App />` and around `<main>` content so transport controls stay reachable even if a section panel crashes.
- **WARNING — No busy indicator (`aria-busy`) on in-flight transport buttons (`src/components/ControlBar.tsx:76-114`):**
  - While `pendingCommand` is true (awaiting `start_macro`/`pause_macro`/`resume_macro`), buttons simply dim to `disabled` without `aria-busy` or subtle pending state feedback.

---

## Registry Safety

Registry audit: 0 third-party blocks checked, no flags (`components.json` defines `"registries": {}` and `01-UI-SPEC.md` lists only `@shadcn` official primitives: `button`, `badge`, `card`, `separator`, `scroll-area`, `alert`, `empty`).

---

## Files Audited

- `index.html`
- `components.json`
- `package.json`
- `src-tauri/tauri.conf.json`
- `src/index.css`
- `src/main.tsx`
- `src/App.tsx`
- `src/components/SidebarNav.tsx`
- `src/components/ControlBar.tsx`
- `src/components/StatusSummary.tsx`
- `src/components/LogStream.tsx`
- `src/components/IpcErrorAlert.tsx`
- `src/components/DeferredSectionCard.tsx`
- `src/components/ui/alert.tsx`
- `src/components/ui/badge.tsx`
- `src/components/ui/button.tsx`
- `src/components/ui/card.tsx`
- `src/components/ui/empty.tsx`
- `src/components/ui/scroll-area.tsx`
- `src/components/ui/separator.tsx`
- `src/lib/ipc.ts`
- `src/store/macroStore.ts`
- `src/types/generated/GameplayPhase.ts`
- `src/types/generated/LifecycleState.ts`
- `src/test/App.test.tsx`
