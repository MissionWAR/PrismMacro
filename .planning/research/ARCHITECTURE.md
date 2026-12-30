# Architecture Research

**Domain:** External Windows Desktop Game Macro (*Bee Swarm Simulator* on Roblox)
**Researched:** 2026-12-30
**Confidence:** HIGH

## Standard Architecture

### Architectural Philosophy

Traditional *Bee Swarm Simulator* (BSS) macros (such as AutoHotkey-based Natro Macro) tightly couple game decisions, pixel checks, fixed-delay sleeps, and OS input calls inside monolithic procedural scripts. That design causes four chronic failures: (1) stopping or pausing mid-sleep leaves movement keys stuck held down, (2) DPI scaling or UI layout shifts break brittle hardcoded coordinates, (3) adding new bears duplicates navigation and farming loops, and (4) verifying any change requires babysitting a live Roblox client.

**BSS Macro** should adopt a **Hexagonal (Ports-and-Adapters) Event-Driven Desktop Architecture** with strict unidirectional control flow and a pure, OS-free core:

- **100% External Compliance Boundary:** Only standard Windows screen capture, window queries, and synthetic user-mode input (`SendInput`) cross into the OS — zero memory reads, process hooks, or DLL injection.
- **Single-Writer Input Ownership:** Only the Core Engine Worker owns the `InputDriver`, wrapped in an RAII/guarded `SafeInputController` that guarantees every held key is released on `Pause`, `Stop`, focus loss, or panic.
- **Pure Core & Pure Vision:** Neither the Core State Machine / Quest Engine nor the Vision / OCR pipeline imports Win32 or UI APIs. Both operate exclusively on normalized `FrameBuffer` structs, virtual `Clock` ticks, and abstract port traits.
- **Data-Driven Quests & Patterns:** Bears, fields, paths, and gathering patterns live in validated declarative data assets interpreted by reusable executors.
- **Opt-In Plugin Seam:** Heavier v2+ capabilities (e.g., local AI/CV token-chasing) plug in behind a `GatherStrategy` / `VisionPlugin` trait and are never loaded or allocated in lightweight v1 mode.

### System Overview

```
┌──────────────────────────────────────────────────────────────────────────────┐
│                           1. DESKTOP UI LAYER                                │
│  ┌──────────────┐ ┌──────────────┐ ┌───────────────┐ ┌────────────────────┐  │
│  │ Dashboard &  │ │ Bear Quests  │ │ Config /      │ │ Live Logs, HUD &   │  │
│  │ Status Bar   │ │ Manager      │ │ Profiles View │ │ Diagnostics Viewer │  │
│  └──────┬───────┘ └──────┬───────┘ └───────┬───────┘ └─────────▲──────────┘  │
│         └────────────────┴─────────────────┘                   │             │
│                  Typed IPC Commands (Invoke)           Throttled Snapshots   │
│                               │                        & Log Events (10Hz)   │
├───────────────────────────────▼────────────────────────────────┴─────────────┤
│                     2. APPLICATION & LIFECYCLE HOST                          │
│  ┌──────────────────────┐  ┌─────────────────────┐  ┌─────────────────────┐  │
│  │  MacroSupervisor     │  │ Config & Profile    │  │ Telemetry &         │  │
│  │  (Start/Pause/Stop   │  │ Store (JSON/TOML +  │  │ Ring-Buffer Log Bus │  │
│  │   & Cancel Tokens)   │  │ Schema Migration)   │  │                     │  │
│  └──────────┬───────────┘  └──────────┬──────────┘  └──────────▲──────────┘  │
│             │                         │                        │             │
│  ┌──────────▼─────────────────────────▼────────────────────────┴──────────┐  │
│  │                   Global Hotkey & Window Focus Guard                   │  │
│  └────────────────────────────────────┬───────────────────────────────────┘  │
├───────────────────────────────────────▼──────────────────────────────────────┤
│              3. CORE AUTOMATION DOMAIN (Pure / OS-Independent)               │
│  ┌────────────────────────────────────────────────────────────────────────┐  │
│  │               Core State Machine & Priority Scheduler                  │  │
│  │  (Idle | ClaimHive | Farm | Convert | QuestTurnIn | Recover | Rejoin)  │  │
│  └───────┬──────────────────────────┬─────────────────────────┬───────────┘  │
│          │                          │                         │              │
│  ┌───────▼───────────┐  ┌───────────▼───────────┐  ┌──────────▼───────────┐  │
│  │ Data-Driven Quest │  │ Navigation & Pattern  │  │ Recovery & Auto-     │  │
│  │ Engine (8 Bears + │  │ Engine (Paths, Walk-  │  │ Reconnect Controller │  │
│  │ Synergy Planner)  │  │ speed, Drift Correct) │  │ (Stuck/Death/DC)     │  │
│  └───────┬───────────┘  └───────────┬───────────┘  └──────────┬───────────┘  │
│          └──────────────────────────┼─────────────────────────┘              │
│                                     │                                        │
│  ┌──────────────────────────────────▼─────────────────────────────────────┐  │
│  │   SafeInputController (Held-Key Ledger + Interruptible Wait + RAII)    │  │
│  └──────────────────────────────────┬─────────────────────────────────────┘  │
├─────────────────────────────────────┼────────────────────────────────────────┤
│             4. PERCEPTION & OPTIONAL PLUGIN LAYER (Pure / Pluggable)         │
│  ┌──────────────────────────────────┴─────────────────────────────────────┐  │
│  │  Screen Vision & OCR Pipeline (Normalized ROIs -> Detectors -> Facts)  │  │
│  │  • Hive/Bag/Convert Detectors  • Disconnect/Death  • Quest Log OCR     │  │
│  └──────────────────────────┬─────────────────────────────────────────────┘  │
│                             │  Optional Seam (Disabled in v1 Light Mode)     │
│                             ▼                                                │
│  ┌────────────────────────────────────────────────────────────────────────┐  │
│  │  Plugin / AI Module Boundary (`GatherStrategy` + `VisionExtension`)    │  │
│  │  • v1 Default: `PatternGatherStrategy` (zero ML overhead)              │  │
│  │  • v2+ Opt-In: `AiTokenGatherPlugin` (lazy-loaded ONNX/sidecar worker) │  │
│  └────────────────────────────────────────────────────────────────────────┘  │
├──────────────────────────────────────────────────────────────────────────────┤
│                 5. HEXAGONAL OS PORTS (Trait / Interface Seam)               │
│  [ScreenCapture] [InputDriver] [WindowManager] [Clock] [Hotkey] [Launcher]   │
├──────────────────────────────────┬───────────────────────────────────────────┤
│   LIVE ADAPTER (platform-win32)  │     OFFLINE TEST ADAPTER (sim-harness)    │
│  • WGC / BitBlt (DPI-aware)      │  • FixtureFrameProvider (PNG/Raw Corpus)  │
│  • Win32 SendInput (Scan Codes)  │  • RecordingInputDriver (Timeline Log)    │
│  • HWND / GetDpiForWindow        │  • VirtualClock (Instant Deterministic)   │
│  • RegisterHotKey / LL Hook      │  • ScriptedWorldSim (Mock Roblox State)   │
│  • roblox:// URI & Process Watch │  • Headless IPC Transport (UI Tests)      │
└──────────────────────────────────┴───────────────────────────────────────────┘
```

### Component Responsibilities

| Component | Responsibility | Must NOT Own | Typical Implementation |
|-----------|----------------|--------------|------------------------|
| **Desktop UI** | Render settings, bear toggles, live state, quest progress, diagnostics/logs; dispatch user intents (`Start`, `Pause`, `Stop`, `SaveConfig`). | Game decision logic, timers, Win32 calls, OCR, or direct input synthesis. | React + TypeScript (inside Tauri v2 WebView2) or native desktop UI consuming typed IPC. |
| **MacroSupervisor & Host** | Own lifecycle state (`Idle/Running/Paused/Stopping`), cancellation tokens, global hotkey routing, config persistence, and throttled UI event broadcasting. | BSS gameplay rules, field path coordinates, or pixel parsing. | Async supervisor actor in app host (`tokio` / dedicated controller thread). |
| **Core State Machine & Priority Scheduler** | Decide *what to do next* from typed `GameFacts` (e.g., disconnect > stuck > bag full > active quest turn-in > quest objective > default farm). | Raw bitmaps, Win32 HWNDs, OCR strings, or UI rendering. | Explicit finite-state machine (FSM) with deterministic transition table and priority queue. |
| **Data-Driven Quest Engine** | Parse structured quest snapshots for all enabled bears, track completion/cooldowns, merge overlapping objectives across bears, and emit `TaskGoal` intents. | Hardcoded per-bear navigation loops or raw Win32 inputs. | Declarative bear/objective registry + synergy planner + reusable objective executors. |
| **Navigation & Pattern Engine** | Execute movement paths (Hive ↔ Field ↔ Bear NPC) and field gathering patterns scaled by player walkspeed/haste, with drift correction and wall-align recovery. | Direct OS sleeps or untracked key-downs. | Pure step interpreter compiling declarative path/pattern graphs into `MoveAction`s over `SafeInputController`. |
| **Recovery & Auto-Reconnect Controller** | Detect stuck character, unexpected death, hive loss, or Roblox disconnect; execute deterministic reset, re-claim hive, or private-server URI rejoin with backoff. | Gathering strategies or quest planning. | Watchdog observer subscribing to progress heartbeats and `GameFacts`. |
| **Screen Vision & OCR Pipeline** | Convert a `FrameBuffer` + `ViewportMetrics` into typed, confidence-scored `GameFacts` (bag %, converting, hive slot, disconnect dialog, parsed quest entries). | Scheduling decisions, key presses, or OS capture APIs. | Resolution-normalized ROI cropper + fast pixel/template matchers + local OCR engine + fuzzy dictionary normalizer. |
| **SafeInputController** | Maintain exact ledger of currently held keys/mouse buttons; execute interruptible holds/sleeps; guarantee `release_all_held()` on Stop, Pause, focus loss, or error. | Game state knowledge or Win32 struct marshaling. | Decorator around `InputDriver` + `Clock` + `CancellationToken`. |
| **Plugin / AI Module Boundary** | Provide versioned traits (`GatherStrategy`, `VisionExtension`) so optional v2+ AI token-chasing runs in isolation without bloating v1 light mode. | Core loop lifecycle or exclusive input ownership (returns `MoveIntent`, never bypasses `SafeInputController`). | Trait registry with lazy initialization / optional sidecar IPC worker. |
| **Win32 Platform Adapter** | Thin OS glue: DPI-aware window capture (WGC with `BitBlt` fallback), hardware scan-code `SendInput`, window focus/rect queries, global hotkeys, `roblox://` launch. | Any BSS gameplay logic, retries, or state transitions. | Minimal platform crate/module (`windows-rs` / Win32 P/Invoke) kept < 1,000 LOC. |

## Hexagonal Port Contracts (Exact Mocking Seams)

To guarantee that **90%+ of the codebase is testable offline without Roblox**, all OS interaction flows through six narrow, mockable interfaces. (Shown below in Rust-style traits — the preferred compiled desktop backend for a lightweight standalone `.exe` via Tauri v2 — though the exact same 6 interfaces map 1:1 to C# interfaces or Python `Protocol`s if `STACK.md` selects another runtime.)

```rust
/// 1. OS Screen Capture Port — produces DPI-normalized frame buffers
pub trait ScreenCapture: Send + Sync {
    fn capture_client_frame(&self, window: WindowId) -> Result<FrameBuffer, CaptureError>;
}

pub struct FrameBuffer {
    pub width: u32,           // Physical pixel width of Roblox client area
    pub height: u32,          // Physical pixel height of Roblox client area
    pub dpi_scale: f32,       // e.g., 1.0 (100%), 1.25 (125%), 1.5 (150%)
    pub captured_at_ms: u64,  // Timestamp from Clock port
    pub bgra_pixels: Vec<u8>, // Tightly packed BGRA8 buffer
}

/// 2. OS Input Synthesis Port — thin scan-code wrapper (NEVER called directly by domain logic)
pub trait InputDriver: Send {
    fn key_down(&mut self, key: LogicalKey) -> Result<(), InputError>;
    fn key_up(&mut self, key: LogicalKey) -> Result<(), InputError>;
    fn mouse_move_normalized(&mut self, x_norm: f32, y_norm: f32) -> Result<(), InputError>;
    fn mouse_move_relative(&mut self, dx: i32, dy: i32) -> Result<(), InputError>;
    fn mouse_down(&mut self, button: MouseButton) -> Result<(), InputError>;
    fn mouse_up(&mut self, button: MouseButton) -> Result<(), InputError>;
    fn mouse_scroll(&mut self, delta_notches: i32) -> Result<(), InputError>;
}

/// 3. Window Management Port — locates & validates the Roblox client window
pub trait WindowManager: Send + Sync {
    fn find_game_window(&self) -> Result<Option<WindowInfo>, WindowError>;
    fn focus_window(&self, id: WindowId) -> Result<(), WindowError>;
    fn is_foreground(&self, id: WindowId) -> Result<bool, WindowError>;
}

/// 4. Virtualizable Clock Port — enables instant deterministic offline tests
pub trait Clock: Send + Sync {
    fn now_ms(&self) -> u64;
    /// Sleeps until `duration` elapses OR `cancel`/`pause` triggers immediately.
    fn sleep_interruptible(
        &self,
        duration: Duration,
        signal: &RunSignal,
    ) -> WaitOutcome; // Completed | Paused | Stopped
}

/// 5. Global Hotkey Port — OS-wide Start / Pause / Stop triggers
pub trait HotkeyProvider: Send {
    fn register(&mut self, bindings: HotkeyConfig) -> Result<HotkeyReceiver, HotkeyError>;
}

/// 6. Game Process & Reconnect Launcher Port
pub trait GameLauncher: Send + Sync {
    fn launch_roblox_uri(&self, uri: &str) -> Result<(), LaunchError>;
    fn is_roblox_running(&self) -> bool;
    fn close_roblox_gracefully(&self) -> Result<(), LaunchError>;
}
```

### Resolution & DPI Normalization Rule

Every coordinate inside `vision`, `navigation`, and `data/` MUST be stored in **normalized client-viewport space (`0.0..=1.0`) or virtual 1080p reference coordinates with explicit anchor rules** (e.g., `TopCenter` for the BSS pollen/honey bar, `LeftCenter` for the Quest Log panel, `BottomCenter` for the hotbar). The `ViewportMapper` translates reference ROIs into physical pixel rects using `FrameBuffer.width`, `FrameBuffer.height`, and `FrameBuffer.dpi_scale` — preventing Windows 125%/150% DPI scaling from silently breaking OCR or clicks.

## Recommended Project Structure

Enforce architectural boundaries at **compile time** using workspace packages/crates so `core` and `vision` literally cannot import Win32 or UI code:

```
bss-macro/
├── Cargo.toml (or workspace root)
├── crates/                          # Backend workspace (strict dependency DAG)
│   ├── bss-protocol/                # Shared DTOs: Config, EngineSnapshot, Commands, Events
│   ├── bss-ports/                   # Pure trait seams: ScreenCapture, InputDriver, Clock, etc.
│   ├── bss-core/                    # Pure domain: FSM, Scheduler, Quest Engine, Nav/Patterns, Recovery
│   │   ├── state_machine/           # Explicit FSM transitions + priority arbitrator
│   │   ├── scheduler/               # Tick loop + SafeInputController (held-key ledger)
│   │   ├── quests/                  # Bear registry, Objective AST, Synergy planner, Executors
│   │   ├── navigation/              # Path interpreter, Pattern engine, Walkspeed calibrator
│   │   └── recovery/                # Stuck/drift detector, Reset routine, Reconnect FSM
│   ├── bss-vision/                  # Pure perception: ViewportMapper, Detectors, OCR + Fuzzy Parser
│   │   ├── roi/                     # Anchor-aware resolution/DPI coordinate mapping
│   │   ├── detectors/               # BagFull, HiveSlot, Converting, Disconnect, Death, Buffs
│   │   ├── ocr/                     # Local OCR engine adapter + preprocessing (threshold/upscale)
│   │   └── quest_parser/            # Scrolling quest-log stitcher + canonical dictionary matcher
│   ├── bss-plugins-api/             # v2+ opt-in traits: GatherStrategy, VisionExtension
│   ├── bss-platform-win32/          # Thin Windows adapter (ONLY crate importing Win32 APIs)
│   │   ├── capture.rs               # Windows Graphics Capture (WGC) + BitBlt fallback
│   │   ├── input.rs                 # SendInput with KEYEVENTF_SCANCODE + mouse normalization
│   │   ├── window.rs                # HWND lookup, Per-Monitor DPI v2 awareness, focus check
│   │   ├── hotkeys.rs               # RegisterHotKey / global shortcut listener thread
│   │   └── launcher.rs              # roblox:// deep-link launcher + process lifecycle
│   ├── bss-sim-harness/             # Offline testing engine (dev/test + CLI dry-run tool)
│   │   ├── virtual_clock.rs         # Controllable zero-wait clock
│   │   ├── recording_input.rs       # Records exact (t_ms, action) timeline + stuck-key assert
│   │   ├── fixture_capture.rs       # Feeds saved BSS screenshots & transitions
│   │   └── world_sim.rs             # Scripted BSS environment (bag fill, hive convert, quests)
│   └── bss-app-host/                # Composition root: Tauri v2 backend, Supervisor, IPC bridge
├── ui/                              # Modern Desktop Frontend (React + TypeScript + Vite)
│   ├── src/
│   │   ├── ipc/                     # Typed IPC client + MockIpcClient for headless tests
│   │   ├── store/                   # Read-only mirror of EngineSnapshot + draft config store
│   │   ├── pages/                   # Dashboard, Gather, Quests, Recovery, Logs/Diagnostics
│   │   └── components/              # Reusable cards, Bear toggles, Live Status HUD
│   └── tests/                       # Headless Vitest + Testing Library UI contract tests
├── data/                            # Declarative game knowledge (validated at build/test time)
│   ├── bears/                       # 8 v1 bear manifests (black.toml, mother.toml, ..., riley.toml)
│   ├── fields/                      # 17 BSS field definitions (colors, mobs, bounds, camera yaw)
│   ├── paths/                       # Declarative hive->field, field->hive, hive->bear paths
│   ├── patterns/                    # Reusable gathering shapes (e_lol, corner_x_snake, forks, etc.)
│   ├── templates/                   # Reference UI icons/glyphs (hive slot, disconnect modal, E prompt)
│   └── dictionaries/                # Canonical BSS quest vocabulary (fields, mobs, tokens, treats)
└── tests/
    └── fixtures/                    # Versioned offline verification corpus
        ├── screenshots/             # Real BSS frames across 1080p/1440p/720p & 100%/125%/150% DPI
        ├── quest_logs/              # Captured quest-log frames + expected parsed JSON snapshots
        └── timelines/               # Golden dry-run input timelines for regression diffing
```

### Structure Rationale

- **Compile-Time Isolation (`bss-core` & `bss-vision` have zero Win32 deps):** Makes it physically impossible for a contributor to accidentally call `GetAsyncKeyState` or `Sleep` inside quest or pattern logic. Every core and vision test runs cleanly on any CI runner without a display or Roblox install.
- **Data Separated from Code (`data/`):** Adding a new gathering pattern, adjusting a field's walk path, or adding Spirit Bear in v2 touches validated TOML/JSON data files first, reducing code churn and making community contributions auditable (mirroring Natro's successful separation of `Paths-Patterns`, but schema-validated at compile/test time).
- **First-Class `bss-sim-harness`:** Treating the offline simulator as a dedicated workspace crate (not ad-hoc test helpers) lets both automated CI suites and developers run a full dry-run CLI (`bss-sim --scenario overnight-quests --assert-no-stuck-keys`) in milliseconds.

## Architectural Patterns

### Pattern 1: Interruptible SafeInputController with RAII Key-Release Guarantee

**What:** Wrap `InputDriver` in a stateful `SafeInputController` that tracks a `HashSet<LogicalKey>` and `HashSet<MouseButton>` of every currently depressed input. Every timed hold (`hold_key(Key::W, 450ms)`) sleeps via `Clock::sleep_interruptible` watching a `RunSignal` (`Running | Paused | Stopped`). The instant `Pause`, `Stop`, window-focus-loss, or a panic unwind occurs, `release_all_held()` fires `KEYUP` for every tracked key in deterministic reverse order.
**When to use:** Always — every single movement, camera turn, tool swing, and UI click MUST go through `SafeInputController`.
**Trade-offs:** Slightly more verbose than raw `key_down(); sleep(); key_up();`, but completely eliminates the #1 real-world desktop macro hazard (stuck `W`/`Shift`/Left-Click ruining the user's desktop or walking their character off the map when they press Stop).

**Example:**
```rust
pub struct SafeInputController<I: InputDriver, C: Clock> {
    driver: I,
    clock: Arc<C>,
    held_keys: Vec<LogicalKey>,
    held_buttons: Vec<MouseButton>,
}

impl<I: InputDriver, C: Clock> SafeInputController<I, C> {
    pub fn hold_key(
        &mut self,
        key: LogicalKey,
        duration: Duration,
        signal: &RunSignal,
    ) -> Result<StepOutcome, InputError> {
        if signal.is_interrupted() {
            self.release_all_held();
            return Ok(StepOutcome::Interrupted(signal.state()));
        }
        self.key_down_tracked(key)?;
        let outcome = self.clock.sleep_interruptible(duration, signal);
        // ALWAYS release key on completion, pause, OR stop
        self.key_up_tracked(key)?;
        match outcome {
            WaitOutcome::Completed => Ok(StepOutcome::Completed),
            WaitOutcome::Paused => {
                self.release_all_held();
                Ok(StepOutcome::Interrupted(SignalState::Paused))
            }
            WaitOutcome::Stopped => {
                self.release_all_held();
                Ok(StepOutcome::Interrupted(SignalState::Stopped))
            }
        }
    }

    pub fn release_all_held(&mut self) {
        while let Some(key) = self.held_keys.pop() {
            let _ = self.driver.key_up(key);
        }
        while let Some(btn) = self.held_buttons.pop() {
            let _ = self.driver.mouse_up(btn);
        }
    }
}

impl<I: InputDriver, C: Clock> Drop for SafeInputController<I, C> {
    fn drop(&mut self) {
        // Panic / early-return safety net: never leak a held key to Windows
        self.release_all_held();
    }
}
```

### Pattern 2: Data-Driven Bear Quest Engine with Shared Objective Primitives & Synergy Planner

**What:** Instead of writing 8 bespoke bear modules (`black_bear.rs`, `panda_bear.rs`, etc.), model all BSS quests as a **declarative Bear Registry + normalized Objective AST + 5 reusable Objective Executors + a Multi-Bear Synergy Planner**.
**When to use:** Any time multiple NPCs share overlapping gameplay tasks (all 8 v1 bears + future Spirit/Onett/Dapper Bear).
**Trade-offs:** Requires upfront investment in the OCR-to-Objective normalizer and dictionary, but cuts per-bear code by ~85% and automatically optimizes multi-bear progress.

#### How All 8 v1 Bears Map onto Shared Primitives

| Objective Primitive | Shared Executor | Black | Mother | Brown | Panda | Science | Polar | Bucko | Riley |
|---------------------|-----------------|-------|--------|-------|-------|---------|-------|-------|-------|
| `CollectFieldPollen { field, amount }` | `FieldGatherExecutor` | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `CollectColorPollen { color, amount }` | `FieldGatherExecutor` (picks optimal color field) | ✓ | ✓ | ✓ | — | ✓ | — | ✓ | ✓ |
| `DefeatMob { mob, count }` | `MobRouteExecutor` (rotates mob spawn fields) | ✓ | — | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `CollectTokens { token_family, count }` | `FieldGatherExecutor` / `TokenFarmExecutor` | ✓ | — | ✓ | — | ✓ | — | ✓ | ✓ |
| `FeedTreats { treat_type, count }` | `HiveTreatExecutor` (safe opt-in budget) | — | ✓ | — | — | — | — | — | — |
| `TalkToBear { bear_id }` | `NpcTurnInExecutor` (path from `bears/*.toml`) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `ManualOnly { reason }` *(e.g. Ant Challenge score, Discover N bee types, Use Translator, RNG petals)* | `UnsupportedObjectivePolicy` (flags bear in UI, skips cleanly) | — | ✓ (bee lvl) | — | ✓ (Ant) | ✓ (bee types) | ✓ (new RNG) | ✓ (extract/boost) | ✓ (extract/boost) |

#### Declarative Bear Manifest Example (`data/bears/polar.toml`)

```toml
id = "polar_bear"
display_name = "Polar Bear"
quest_mode = "repeatable"        # storyline | repeatable
requires_translator = false
npc_path_from_hive = "hive_to_polar_bear"
turn_in_cooldown_secs = 0
ocr_header_aliases = ["Polar Bear", "Polar Bear's Quest"]
default_priority = 70
# When a quest rolls an objective not supported by automated executors:
on_unmacroable = "mark_needs_manual_and_continue_others"
```

#### Synergy Planning Flow

```
[Active Parsed Quests from 8 Enabled Bears]
       │
       ▼
  Filter out: Completed (route to NpcTurnInExecutor first!)
              Blocked/Unmacroable (surface badge in UI, skip)
       │
       ▼
  Build Candidate Action Graph:
  • Strawberry Field satisfies:
      - Riley Bee: 500k Red Pollen          (+35 score)
      - Black Bear: 200k Strawberry Pollen  (+40 score)
      - Panda Bear: 3 Ladybugs (spawns here)(+30 score)
      => Total Synergy Score: 105  ◄── SELECTED!
  • Pine Tree Forest satisfies:
      - Bucko Bee: 500k Blue Pollen         (+35 score)
      => Total Synergy Score: 35
       │
       ▼
  Emit `TaskGoal::FarmField { field: Strawberry, pattern, max_duration, exit_on_bag_full }`
```

**v2+ Extensibility Proof:** Adding **Spirit Bear**, **Onett**, or **Dapper Bear** later only requires:
1. Adding `data/bears/spirit.toml` (plus `hive_to_spirit_bear` path).
2. Adding any genuinely new objective executor (e.g., `PlanterExecutor` for Dapper Bear, `WindShrineExecutor` for Spirit Bear) and registering it in the executor table.
3. Zero changes to the core FSM, scheduler, UI shell, or existing 8 bears.

### Pattern 3: Hierarchical Interruptible State Machine + Priority Arbitrator

**What:** Split macro control into two clean levels:
1. **Outer Lifecycle FSM** (owned by `MacroSupervisor`): `Idle → Starting → Running ↔ Paused → Stopping → Idle`.
2. **Inner Gameplay FSM** (owned by `EngineRunner`, active only while Lifecycle is `Running`): evaluates a strict priority ladder at every safe checkpoint (between pattern loops, on vision triggers, or on watchdog timeout):

```
Priority 1 (Highest): Window Lost / Roblox Disconnected  ──► ReconnectState
Priority 2:           Character Dead / Stuck Watchdog     ──► RecoverResetState
Priority 3:           Hive Not Claimed / Unknown Slot     ──► ClaimHiveState
Priority 4:           Backpack Full (≥ threshold %)       ──► ReturnAndConvertState
Priority 5:           Quest Ready to Turn In              ──► QuestTurnInState
Priority 6:           Quest Log Stale / Unscanned         ──► ScanQuestLogState
Priority 7:           Active Macroable Quest Objective    ──► ExecuteQuestGoalState
Priority 8 (Lowest):  Default User Gather Profile         ──► GatherFieldState
```

**When to use:** Always for long-running unattended overnight automation where unexpected events (disconnects, mob deaths, bag filling early during a quest) must preempt the current task safely.
**Trade-offs:** Requires every gameplay state to break work into short interruptible steps (typically 100ms–500ms slices) rather than 60-second opaque functions.

### Pattern 4: Optional Plugin / AI Gathering Boundary (`GatherStrategy` Seam)

**What:** Decouple *how* the character moves inside a field from *when/why* the macro is in that field. The Core Engine handles navigating to the field, verifying arrival, monitoring bag fullness, and returning to hive; inside the field loop, it calls an abstract `GatherStrategy`:

```rust
pub trait GatherStrategy: Send {
    fn id(&self) -> &'static str;
    fn on_enter_field(&mut self, field: FieldId, config: &GatherConfig);
    /// Returns a bounded movement/action batch (max ~300ms) so bag/stuck/stop checks run frequently
    fn next_step(
        &mut self,
        frame: Option<&FrameBuffer>,
        facts: &GameFacts,
    ) -> StrategyAction; // MoveVector | RunPatternSegment | RealignCorner | Yield
}
```

- **v1 Default (`PatternGatherStrategy`):** Zero frame inference required for movement (only lightweight periodic bag/drift checks); uses <1% CPU and ~30MB RAM.
- **v2+ Opt-In (`AiTokenGatherStrategy`):** Loaded dynamically ONLY if the user enables "AI Vision Gathering" in Settings. Runs inference on a dedicated bounded worker thread (or optional sidecar binary) using the latest frame from a drop-oldest 1-slot buffer, returning `MoveVector` intents to `SafeInputController`.
**Trade-offs:** Small trait indirection in v1, massive payoff in v2+ (zero core rewrite, zero bloat for modest-hardware users).

## Data Flow

### Control, Perception & Safety Flow

```
  [User Clicks UI] ──or──► [Global Hotkey (F1/F2/F3)]
                                     │
                                     ▼
                         ┌───────────────────────┐
                         │    MacroSupervisor    │
                         │ • Validates lifecycle │
                         │ • Flips RunSignal     │◄── Focus-Loss Watcher
                         └───────────┬───────────┘
                                     │ (Immediate CancellationToken / PauseGate)
                                     ▼
  ┌─────────────────────────────────────────────────────────────────────┐
  │                      EngineRunner (Single Thread)                   │
  │                                                                     │
  │  1. Capture Frame ──► [ScreenCapture Port] ──► FrameBuffer          │
  │                                                     │               │
  │  2. Perceive      ──► [Vision/OCR Pipeline] ◄───────┘               │
  │                                │                                    │
  │                                ▼ GameFacts (Bag%, Hive, DC, Quests) │
  │  3. Decide        ──► [Priority FSM + Quest Engine]                 │
  │                                │                                    │
  │                                ▼ TaskStep / MoveAction              │
  │  4. Act Safely    ──► [SafeInputController] ──► [InputDriver Port]  │
  │                         ▲ (on Pause/Stop: release_all_held() FIRST) │
  │  5. Publish       ──► [Snapshot / Log Bus] ──► (Throttled 10Hz)     │
  └─────────────────────────────────────────────────────────┬───────────┘
                                                            ▼
                                                 [Desktop UI State Store]
```

### Stop / Pause Concurrency Sequence (Zero-Stuck-Key Contract)

1. User presses global **Stop (`F3`)** or **Pause (`F2`)** hotkey (or clicks Stop in UI, or Alt-Tabs away from Roblox if "Auto-Pause on Focus Loss" is enabled).
2. `HotkeyProvider` immediately invokes `MacroSupervisor::request_stop()` / `request_pause()` on a high-priority control channel — **never blocked behind OCR or UI rendering**.
3. `MacroSupervisor` atomically transitions `RunSignal` to `Stopped` or `Paused` and cancels the active `CancellationToken`.
4. Inside `EngineRunner`, `Clock::sleep_interruptible` wakes up within **< 10 ms** (not waiting for the current 400ms key hold to finish).
5. `SafeInputController` immediately calls `release_all_held()`, issuing `KEYEVENTF_KEYUP` for every tracked key (`W`, `A`, `S`, `D`, `Space`, `Shift`, mouse buttons) before `EngineRunner` parks in `Paused` or exits to `Idle`.
6. On `Resume` from `Paused`, `EngineRunner` re-verifies Roblox window focus and re-captures a fresh `FrameBuffer` to re-evaluate state rather than blindly resuming stale assumptions.

### State Management & IPC Contract

- **Backend is Single Source of Truth:** The UI never computes macro state, quest progress, or timers. It subscribes to an immutable `EngineSnapshot` emitted on state transitions and throttled to ≤10Hz during active gathering.
- **Draft vs. Live Config Separation:** Editing settings in the UI mutates a local draft; clicking Save validates against the config schema, persists atomically (`write temp -> rename`), and sends `UpdateConfig` to the supervisor (applied safely at the next FSM checkpoint).

## Offline Testing & Simulation Architecture

To fulfill the project constraint that **manual Roblox testing is reserved for milestone checkpoints only**, the architecture builds a 4-tier offline verification pyramid directly into the workspace:

```
                    /\
                   /  \   Tier 5: Milestone Live Checkpoints (Manual in Roblox)
                  /────\  • Scan-code acceptance, WGC GPU capture, walkspeed calibration
                 /      \
                /────────\  Tier 4: Headless UI & IPC Tests (Automated CI)
               /          \ • React/TS views vs MockIpcTransport; Stop/Pause/Quest UI
              /────────────\
             /              \  Tier 3: Dry-Run World Simulator (Automated CI)
            /                \ • Full Engine + QuestEngine + Nav -> RecordingInputDriver
           /                  \  Asserts: 0 stuck keys, golden timelines, 12h virtual soak
          /────────────────────\
         /                      \  Tier 2: BSS Screenshot Fixture Suite (Automated CI)
        /                        \ • Real saved PNGs (720p/1080p/1440p, 100-150% DPI)
       /──────────────────────────\  Golden assertions for Bag%, Hive, DC, 8-Bear Quest OCR
      /                            \
     /──────────────────────────────\  Tier 1: Pure Unit & Property Tests (Automated CI)
    /                                \ • FSM transitions, Synergy planner, Pattern math
   /──────────────────────────────────\
```

### How Each Offline Tier Works

1. **Tier 1 — Pure Core Unit & Property Tests (`bss-core`):**
   - Tests every FSM transition, priority preemption rule, walkspeed duration scaling, drift recovery counters, and multi-bear quest synergy scoring.
   - Uses `VirtualClock` so a simulated **12-hour overnight run** executes in under 200ms.
2. **Tier 2 — Recorded BSS Screenshot Fixture Tests (`bss-vision` + `tests/fixtures/`):**
   - Curated library of real anonymized BSS screenshots tagged with metadata (`resolution`, `dpi_scale`, `expected_facts.json`).
   - Covers every critical visual detector: hive slot indicators (slots 1–6), bag capacity (0%, 50%, 95%, 100%), honey conversion status, Roblox "Disconnected" / "Error Code 277/279" modal, character death, E-interact prompt, and scrolled quest-log panels for all 8 bears.
   - Running `cargo test -p bss-vision` catches OCR regressions, DPI math bugs, and template threshold drift completely offline.
3. **Tier 3 — Dry-Run Simulator & Input Timeline Recorder (`bss-sim-harness`):**
   - Wires the **real** `EngineRunner`, `QuestEngine`, `NavigationEngine`, `RecoveryController`, and `SafeInputController` to:
     - `ScriptedWorldSim` (tracks simulated player position, bag fill rate, active bear quests, injected disconnect/stuck faults, and returns matching fixture frames).
     - `RecordingInputDriver` (records every `(virtual_ms, KeyDown/KeyUp/Mouse)` event into an in-memory timeline AND enforces an automatic assertion on every test: `assert!(held_keys.is_empty())` after Stop/Pause/Error!).
   - Produces deterministic JSON input timelines that can be diffed against golden baselines or replayed in a visual timeline viewer inside the app's Diagnostics tab.
4. **Tier 4 — Headless UI Contract Tests (`ui/tests/`):**
   - Mounts UI components against `MockIpcClient` streaming synthetic `EngineSnapshot` and `LogEvent` fixtures.
   - Verifies config validation, Start/Pause/Stop state transitions, bear enable/disable toggles, unmacroable-quest warning badges, and log virtual scrolling without booting Win32 or Roblox.
5. **Milestone Live Verification Protocol (Batched Human Checkpoints):**
   - Only the thin `bss-platform-win32` adapter and real-world Roblox physics require live verification — batched to milestone checkpoints via a short checklist:
     1. Confirm `SendInput` hardware scan codes move the Roblox avatar and click UI cleanly.
     2. Confirm WGC/`BitBlt` captures non-black frames at 100% and 125% Windows DPI.
     3. Confirm global hotkeys (`F1`/`F2`/`F3`) interrupt movement instantaneously with zero stuck keys.
     4. Capture fresh real BSS screenshots into `tests/fixtures/` if Roblox/BSS UI changes, immediately turning manual observations into permanent automated offline regression tests.

## Scaling & Performance Considerations

For a standalone Windows desktop macro, "scaling" means **overnight longevity (12–24h continuous runs)**, **hardware range (low-end laptops to 4K high-DPI desktops)**, and **feature growth (8 bears → 12+ bears + v2 AI/events)**:

| Dimension | Lightweight Mode (v1 Default) | Heavy / Opt-In AI Mode (v2+) |
|-----------|-------------------------------|------------------------------|
| **Frame Capture Rate** | On-demand polling (1–4 FPS during gather, 10 FPS during short UI checks). | Continuous ring-buffer (10–15 FPS) with **drop-oldest** semantics (never queue stale frames). |
| **Memory Footprint** | Reuse a single pre-allocated `FrameBuffer` (zero per-frame heap churn -> flat RAM over 24h). | Isolated worker/sidecar holds model weights; unloaded completely when toggled off. |
| **CPU Budget** | < 3% on 4-core laptop; OCR runs only on quest scan / state transitions (not every tick). | Bounded to 1–2 inference threads or GPU/DirectML execution provider if available. |
| **Log & Telemetry Growth** | Fixed-size in-memory ring buffer (e.g., 2,000 events) + rotating daily log file (max 20MB). | Same ring buffer + optional metrics export. |
| **Resolution / DPI Variety** | Anchor-relative ROI mapping (`0.0..=1.0`) + Per-Monitor DPI v2 manifest. | Model input resized cleanly from normalized client viewport. |

### Reliability Priorities (What Breaks First Overnight)

1. **First failure mode — Drift & Stuck Characters:** Fixed-time movement accumulates tiny Roblox framerate/haste jitter over hours. *Mitigation:* Periodic deterministic wall/corner alignment checkpoints + progress watchdog (if bag % and position cues stagnate for `N` seconds -> trigger character reset & re-walk).
2. **Second failure mode — Roblox Disconnects & Memory Leaks:** Roblox drops connections after hours or updates clients. *Mitigation:* Dedicated `DisconnectDetector` (template + OCR on error modal) triggering exponential-backoff `roblox://` private-server rejoin + hive re-claim; pre-allocated frame buffers so the macro itself never leaks memory overnight.
3. **Third failure mode — OCR Misreads on Scrolled Quest Logs:** Multi-quest scroll offset and semi-transparent backgrounds corrupt raw OCR text. *Mitigation:* Preprocessing (grayscale + contrast stretch + integer upscaling) + Levenshtein/fuzzy matching against the canonical BSS dictionary (`data/dictionaries/`) + confidence threshold requiring re-capture before acting on an uncertain read.

## Anti-Patterns

### Anti-Pattern 1: Direct OS Calls & Uninterruptible Sleeps Inside Gameplay Logic

**What people do:** Write field patterns and bear routines as linear functions calling `SendInput(W_DOWN); sleep(800); SendInput(W_UP);` directly (classic AHK / Python `pyautogui` pattern).
**Why it's wrong:** Pressing Stop during `sleep(800)` either ignores the user until the sleep ends or kills the thread mid-sleep leaving `W` permanently held down in Windows; makes automated unit/dry-run testing impossible without mocking OS globals.
**Do this instead:** Route all timing and input through `SafeInputController` + `Clock::sleep_interruptible` + `RunSignal`, with an RAII `Drop` guard that releases every held key.

### Anti-Pattern 2: Hardcoded 1080p Pixel Offsets Across the Codebase

**What people do:** Scatter magic coordinates like `if pixel(960, 42) == 0xFFD700` across scripts, forcing users to change Windows display scaling to 100% and play at a single locked resolution.
**Why it's wrong:** Breaks immediately on 1440p monitors, 125%/150% Windows laptop scaling, or minor Roblox top-bar chrome updates.
**Do this instead:** Mark the executable Per-Monitor DPI-Aware v2, query physical client dimensions via `WindowManager`, and centralize all screen regions inside `bss-vision/roi/` using anchor-relative coordinates verified against multi-DPI screenshot fixtures.

### Anti-Pattern 3: Per-Bear Hardcoded Spaghetti Scripts

**What people do:** Copy-paste field-gathering and hive-return code into 8 separate bear handlers (`run_black_bear()`, `run_polar_bear()`, etc.).
**Why it's wrong:** Bug fixes to bag detection, drift recovery, or field navigation must be applied 8 times; bears fight each other instead of sharing fields; adding Spirit Bear later requires duplicating the entire stack again.
**Do this instead:** Keep bear knowledge in declarative manifests (`data/bears/*.toml`), parse quests into shared Objective Primitives, merge overlapping goals in the Synergy Planner, and dispatch to the single shared Navigation & Gathering Engine.

### Anti-Pattern 4: Running OCR / Capture / Engine Loop on the UI Thread

**What people do:** Execute frame capture, template matching, or wait loops inside GUI event handlers or main desktop thread.
**Why it's wrong:** Freezes the Stop button right when the user needs it most (e.g., macro misbehaving), causing panic and Task Manager kills that leave stuck keys.
**Do this instead:** Keep the UI strictly reactive over async IPC; run `EngineRunner` on its own dedicated worker thread and listen for global hotkeys independently of UI repainting.

### Anti-Pattern 5: Bundling Heavy AI/ML Runtimes into the Core Execution Path

**What people do:** Load PyTorch/YOLO/ONNX unconditionally at app startup even when the user only wants basic pattern gathering.
**Why it's wrong:** Bloats installer size to 500MB–2GB, spikes idle RAM/CPU on modest PCs, and complicates v1 delivery.
**Do this instead:** Ship v1 with zero ML runtime dependencies behind the `GatherStrategy` trait seam; make v2+ AI gathering an opt-in, lazily loaded plugin/module.

## Integration Points

### External Boundaries (100% External — Zero Game Injection)

| Boundary | Integration Pattern | Notes & Gotchas |
|----------|---------------------|-----------------|
| **Roblox Window Capture** | Windows Graphics Capture (`Windows.Graphics.Capture`) primary, GDI `BitBlt` fallback | Requires Per-Monitor DPI Awareness v2; handles modern D3D11 compositor without black frames. |
| **Roblox Keyboard & Mouse Input** | Win32 `SendInput` with `KEYEVENTF_SCANCODE` for keys & normalized absolute/relative mouse flags | Roblox's input pump expects hardware scan codes rather than virtual key codes alone; never use `PostMessage`/`SendMessage` injection. |
| **Global Hotkeys** | Win32 `RegisterHotKey` (fallback low-level keyboard hook only if needed for non-consuming keys) | Runs on dedicated message pump so `F1`/`F2`/`F3` work reliably even when Roblox has fullscreen focus. |
| **Roblox Reconnect / Private Server** | OS URI launch (`ShellExecuteW` with `roblox://placeId=1537690962&linkCode=...` or HTTPS share link) | Requires configurable load timeout + visual verification that the game world loaded before claiming hive. |
| **Local OCR Engine** | In-process embedded lightweight OCR (e.g., Windows Runtime `Windows.Media.Ocr` API or bundled lightweight Tesseract/ocrs) | Zero external user installation; wrapped behind `OcrEngine` trait in `bss-vision` so engines can be swapped without touching `quest_parser`. |

### Internal Component Boundaries

| Boundary | Communication Pattern | Contract & Rules |
|----------|-----------------------|------------------|
| `UI ↔ App Host` | Typed IPC Commands (`invoke`) + Event Stream (`emit`) | UI sends commands (`Start`, `Pause`, `Stop`, `UpdateConfig`); Host pushes throttled `EngineSnapshot` & `LogEvent`. No raw OS handles cross IPC. |
| `App Host ↔ Core Engine` | `RunSignal` (atomic state + `CancellationToken`) + Command Channel | Stop/Pause preempts immediately via `RunSignal`; config updates apply cleanly between atomic FSM ticks. |
| `Core Engine ↔ Vision Pipeline` | Synchronous pull (`analyze_state(frame, hint) -> GameFacts`) | Engine specifies *what* it needs (`QuickHudCheck` vs `FullQuestLogScan`) so expensive OCR never runs during fast gathering ticks. |
| `Core Engine ↔ Plugin / AI Seam` | `GatherStrategy` trait (`next_step(frame, facts) -> StrategyAction`) | Plugins return movement intents only; they NEVER own `InputDriver` directly, preserving stuck-key safety guarantees. |
| `Core Engine ↔ OS Adapter` | 6 Hexagonal Ports (`bss-ports`) | Swapped at composition root (`bss-app-host` uses `bss-platform-win32`; tests/CLI use `bss-sim-harness`). |

## Suggested Build Order (Roadmap Implications)

Because the workspace enforces a strict dependency DAG, phases should be ordered bottom-up along the dependency graph so **every single phase ships with automated offline tests before touching live Roblox**:

```
Phase 1: Workspace Skeleton, Ports, Protocol & Offline Simulator Harness
   │     (bss-protocol, bss-ports, SafeInputController, bss-sim-harness, VirtualClock)
   │     Offline Gate: Stuck-key invariant tests + instant virtual-clock dry-run pass
   ▼
Phase 2: Vision & OCR Pipeline + BSS Screenshot Fixture Suite
   │     (bss-vision: ViewportMapper, Bag/Hive/Convert/Disconnect detectors, Quest OCR parser)
   │     Offline Gate: Multi-resolution/DPI screenshot fixture regression suite passes
   ▼
Phase 3: Core Gameplay Loop — State Machine, Navigation & Gathering Patterns
   │     (bss-core: FSM, Priority Scheduler, Paths/Patterns data loader, Hive Claim/Convert/Reset)
   │     Offline Gate: Dry-run simulator completes full Claim -> Gather -> Bag Full -> Convert cycles
   ▼
Phase 4: Overnight Reliability — Recovery, Watchdogs, Global Hotkeys & Win32 Adapter
   │     (bss-core/recovery + bss-platform-win32: WGC/BitBlt, SendInput scan codes, Hotkeys, Reconnect)
   │     Offline Gate: Simulated disconnect/stuck/focus-loss fault injection tests
   │     ★ MILESTONE CHECKPOINT 1 (Live Roblox): Verify live capture, scan codes, hotkeys & core loop
   ▼
Phase 5: Data-Driven Bear Quest Engine (All 8 v1 Bears)
   │     (bss-core/quests + data/bears/*.toml: Objective AST, 5 Executors, Synergy Planner, Unmacroable policy)
   │     Offline Gate: Simulated multi-bear quest progression + 8-bear OCR fixture suite
   ▼
Phase 6: Modern Desktop UI, Config/Profiles & Live Diagnostics
   │     (bss-app-host + ui/: Dashboard, Quests tab, Profiles, Logs, Hotkey HUD, Dry-Run viewer)
   │     Offline Gate: Headless UI + MockIpc contract tests + installer packaging verification
   │     ★ MILESTONE CHECKPOINT 2 (Live Roblox): End-to-end overnight soak & multi-bear verification
```

### Build-Order Rationale

1. **Simulator & `SafeInputController` First (Phase 1):** Building the ports, virtual clock, and stuck-key harness in Phase 1 means Phases 2–6 automatically gain instant offline regression testing from day one instead of retrofitting mocks onto Win32-coupled code later.
2. **Vision Before Gameplay Loops (Phase 2 → 3):** Defining `GameFacts` and verifying detectors against real BSS screenshot fixtures ensures the Core FSM consumes clean, tested signals rather than guessed heuristics.
3. **Core Loop & Win32 Checkpoint Before Quests (Phase 4 before Phase 5):** Validates that hive claiming, field navigation, walkspeed calibration, bag detection, and safe hotkeys are rock-solid in real Roblox before layering 8 bears on top of those exact navigation/gathering primitives.
4. **Quest Engine Before Final UI Polish (Phase 5 → 6):** Finalizes the exact `QuestSnapshot`, bear status, and unmacroable-warning schemas before locking down the Quest Management UI (while a thin CLI/debug runner exercises everything headlessly during Phases 1–5).

## Sources

- Natro Macro open-source architecture (`NatroTeam/NatroMacro` & `NatroTeam/Paths-Patterns`) — separation of submacros, declarative paths, field patterns, and quest overrides (verified via GitHub & community docs).
- Revolution Macro & Fuzzy Macro architectural overviews — modern desktop UI dashboards, telemetry separation, and decoupled AI/CV token-chasing vs. fixed geometric patterns.
- *Bee Swarm Simulator* Bear Quest mechanics (Black Bear, Mother Bear, Brown Bear, Panda Bear, Science Bear, Polar Bear, Bucko Bee, Riley Bee) — objective taxonomy and known OCR/scrolling/unmacroable-quest failure modes.
- Microsoft Win32 & Windows Runtime documentation patterns — `SendInput` with `KEYEVENTF_SCANCODE`, Per-Monitor DPI Awareness v2 (`SetProcessDpiAwarenessContext`), `Windows.Graphics.Capture` vs. GDI `BitBlt`, and `RegisterHotKey`.
- Tauri v2 background worker architecture patterns — async `CancellationToken` cooperative interruption, `State<T>` supervisor ownership, and command/event IPC separation.

---
*Architecture research for: BSS Macro (External Windows Desktop Game Macro)*
*Researched: 2026-12-30*
