# Feature Research

**Domain:** Windows Desktop Automation Macro for Roblox *Bee Swarm Simulator* (BSS)
**Researched:** 2026-12-30
**Confidence:** HIGH (core BSS mechanics, Natro/Revolution/Fuzzy feature sets, and 8 v1 bear task structures cross-verified against official BSS Wiki, Natro/Fuzzy documentation, and community issue logs)

---

## Feature Landscape

### Table Stakes (Users Expect These)

Features BSS macro users assume exist out of the box. Missing any of these causes users to immediately revert to Natro Macro.

| Feature | Why Expected | Complexity | Notes |
|---------|--------------|------------|-------|
| **Standalone Windows `.exe` / Installer** | Most BSS players are non-technical gamers; AutoHotkey version mismatches, `START.bat` crashes, and OneDrive path bugs are major Natro drop-off points | MEDIUM | Bundle all runtimes/OCR dependencies inside one installer or portable `.exe`; avoid external AHK/Python installs |
| **Global Hotkeys (`Start`, `Pause/Resume`, `Stop`)** | Players must instantly interrupt mouse/keyboard automation while Roblox has OS focus | LOW | Default `F1` / `F2` / `F3` (user-remappable); must use Windows low-level/global hotkey hooks so Roblox cannot swallow them |
| **Hive Detection & Auto-Claiming (Slots 1–6)** | Every macro path starts from a known hive slot (counted 1–6 right-to-left from Red Cannon toward Starter Shop) | MEDIUM | Support both manual slot selection and automatic empty-hive claiming + slot detection after reconnect |
| **Character Reset & Camera Normalization** | Timed paths depend on deterministic spawn orientation (`Esc → R → Enter`), Classic camera, fixed zoom distance, and pitch/yaw alignment | LOW | Must enforce camera zoom-out, Shift Lock state, and bounded reset-retry protection to prevent infinite reset loops |
| **Base Walkspeed & Haste Compensation** | Bee Haste tokens (`+10%` per stack up to 10x), Oil, and Bear Morph cause timed movements to wildly overshoot fields without speed scaling | HIGH | User enters unbuffed base movespeed; vision reads active Haste stack icons (or compensates dynamically) to scale key-hold durations |
| **Field Navigation Paths (All 17 Fields)** | Players farm across all 6 bee-gate zones (0, 5, 10, 15, 25, 35 bees); cannons + glider cut travel time drastically | HIGH | Include Red/Blue/Yellow Cannon + glider paths AND ground-walk fallbacks for early-game accounts without glider/cannons |
| **Sprinkler Placement** | Sprinklers regenerate flowers during gathering; missing placement tanks honey/pollen per hour | LOW | Support Basic (1), Silver (2), Golden (3), Diamond (4), and Supreme Saturator (1) placement routines upon field entry |
| **Geometric Gathering Patterns** | Deterministic patterns (`Squares`, `Snake`, `CornerXSnake`, `Stationary`, `e_lol`-style loop) maximize flower/token coverage with minimal CPU | MEDIUM | Configurable pattern size (S/M/L), width, camera rotation, Shift Lock toggle, and continuous tool swing/click |
| **Bag-Full Detection & Gather Timers** | Macro must stop gathering when backpack reaches threshold (e.g., 95–100%) or max gather duration elapses | MEDIUM | Sample top-center pollen capacity bar color/fill ratio + hard time cap fallback so macro never gathers indefinitely on a full bag |
| **Hive Return & Honey Conversion** | Must return safely (`Walk`, `Reset`, or `Whirligig`) and convert pollen (plus hive balloons for blue/mid-late hives) before leaving | MEDIUM | Press `E` at hive, monitor pollen bar + conversion prompt/balloon state until empty (with max convert timeout safety) |
| **Drift Compensation & Stuck Recovery** | Minor FPS drops, latency, and Haste cause characters to drift out of fields or snag on ledges overnight | HIGH | Support Supreme Saturator visual re-centering for endgame AND non-Saturator wall/corner realignment + stuck timeout → safe reset recovery |
| **Disconnect Detection & Auto-Reconnect** | Roblox disconnects, 20-minute idle kicks, server updates, and client crashes routinely interrupt overnight runs | HIGH | Detect disconnect modal / crashed Roblox process, relaunch via private server share link (or public game URI), wait for load, re-claim hive, resume state |
| **Basic Repeatable Quest Automation (Polar, Bucko, Riley)** | Natro already automates Polar Power and Bucko/Riley grinding (required for Tide Popper / Dark Scythe); lacking these feels like a downgrade | HIGH | Must parse Quest Log via OCR, walk to NPCs, advance dialog, fulfill pollen/mob/token/goo/booster tasks, and turn in cleanly |
| **Live Status & Activity Log** | Users running unattended macros need instant visibility into current state, active quest/field, and why an error or recovery triggered | LOW | Structured timeline log (filterable by Info/Warn/Error) + current state badge + session uptime & tasks-completed counters |

---

### Differentiators (Competitive Advantage)

Features that give users compelling reasons to switch from Natro Macro, Revolution Macro, and Fuzzy Macro—aligned directly with `PROJECT.md`.

| Feature | Value Proposition | Complexity | Notes |
|---------|-------------------|------------|-------|
| **Full 8-Bear Modular Quest Engine (Including Early/Mid Storyline Bears)** | Natro omits Brown Bear, Mother Bear, Panda Bear, Science Bear, and Black Bear's 75-quest Mythic Egg storyline—leaving early/mid-game players stranded. Automating all 8 core bears in v1 solves the #1 unmet player pain point | HIGH | Covers Black Bear (main + repeatables), Mother Bear, Brown Bear (1h cooldown tracking), Panda Bear (mobs + Ant Challenge), Science Bear (31 quests + safety gates), Polar Bear, Bucko Bee, Riley Bee |
| **Multi-Quest Shared-Field & Mob Batching Scheduler** | Instead of thrashing between fields one bear at a time (Natro's weakness), intelligently intersects active quest objectives across all enabled bears (inspired by Fuzzy's Quest V2) | MEDIUM | E.g., if Black Bear, Brown Bear, and Bucko Bee all need Bamboo or Pine Tree pollen, one gather cycle advances all three; mob runs clear overlapping Polar/Panda/Science/Bucko/Riley quotas |
| **DPI-Scaling & Multi-Resolution Resilience** | Natro's #1 user complaint is forcing Windows scaling strictly to 100% (making 1440p/4K monitors unreadable) and crashing with `"Unable to Detect In-Game GUI Offset!"` | MEDIUM | DPI-aware Windows capture + anchor-relative UI region mapping so 100%/125%/150% scaling and common resolutions (1080p, 1440p, 4K, windowed) work without breaking Windows desktop ergonomics |
| **Modern, Clean, Zero-Clutter Desktop UI** | Replaces Natro's cramped, dated AutoHotkey tabbed dialog with clean sidebar navigation, guided first-run setup wizard, visual preflight checks, and compact mini-mode | MEDIUM | Preflight checklist validates Roblox window, English UI, camera mode, and overlays *before* start—replacing cryptic error popups with plain-English fixes |
| **Non-Saturator Drift Compensation** | Natro's drift comp relies heavily on the endgame Supreme Saturator; early/mid-game players (our 8-bear audience!) suffer constant field drift | MEDIUM | Wall/corner-bump realignment + periodic field-anchor calibration works with Basic/Silver/Golden/Diamond sprinklers |
| **Safe Guardrails for Manual/Destructive Quest Steps** | Revolution and Fuzzy occasionally break on edge-case quests (e.g., failing to find bees when feeding, looping on incomplete quests, or risking scarce items) | MEDIUM | Explicit objective classifier distinguishes automatable tasks from account-gated/destructive tasks (Royal Jelly, Gifted Bees, Discover Bee Types, Badges) — finishes all automatable sub-tasks, then pauses/skips that bear cleanly with an actionable user prompt |
| **100% Open-Source, Free & Transparent (No Paywalls)** | Revolution Macro locks features behind "Revolution Pro" and draws antivirus/trust skepticism due to proprietary distribution; full open-source code + verifiable releases build community trust | LOW | Public GitHub repo, reproducible builds, zero telemetry or paywalled tiers |
| **Lightweight Core + Opt-In Plugin Seam (Future AI/CV Ready)** | Revolution's AI gather consumes heavy RAM/CPU; keeping v1 ultra-lightweight while designing a clean `GatheringStrategy` / vision plugin interface lets modest PCs run smoothly now and opt into local AI/CV in v2+ | MEDIUM | Architecture boundary established in v1; zero ML runtime bloat in v1 installer |
| **Offline Fixture Testing & Dry-Run Mode** | Enables rapid, regression-free development across Roblox/BSS UI updates using saved screenshot fixtures and simulated input logs | MEDIUM | Also doubles as a user-facing diagnostic export ("Capture UI Snapshot for Bug Report") to drastically speed up community bug fixes |

---

### Anti-Features (Commonly Requested, Often Problematic)

Features that appear attractive on paper but cause bans, data loss, bloat, or architectural collapse. Deliberately excluded.

| Anti-Feature | Why Requested | Why Problematic | Alternative |
|--------------|---------------|-----------------|-------------|
| **Roblox Memory Reading / DLL Injection / Exploit Hooks** | "Wouldn't reading exact coordinates, pollen, and quest JSON from memory be 100% accurate?" | **Direct Roblox ToS violation & Hyperion/Byfron anti-cheat ban risk.** Destroys player accounts and community trust | Strictly 100% external screen capture (OCR/template matching) + standard Windows keyboard/mouse input (`SendInput`) |
| **Unattended Spending of Scarce / Destructive Items (Royal Jelly, Star Treats, Tickets, Gumdrops without cap)** | Users want Mother Bear's "Use Royal Jelly" or Science Bear's "Discover X Bee Types" fully automated | Auto-rolling Royal Jelly can overwrite Mythic/Event/Gifted bees; blind Ticket/Gumdrop spending drains weeks of savings | Guarded automation: allow opt-in caps for basic Treats/Fruits/Gumdrops, and **pause + notify user** on any destructive or account-mutation quest step |
| **Always-On Heavy Local AI / Neural Object Detection in v1** | Marketed heavily by Revolution Macro ("AI Gather") and Fuzzy Macro ("BloomsAI") | High RAM/GPU/CPU overhead breaks laptops/modest PCs, adds massive installer bloat (hundreds of MB), and obscures core pathing/recovery bugs | Ship deterministic, rock-solid geometric patterns + drift compensation in v1; expose a clean plugin seam for opt-in AI/CV gathering in v2+ |
| **Forcing Windows-Wide 100% DPI Scaling** | Simpler for developers to hardcode 1920x1080 raw pixel offsets | Hated by users on 1440p/4K laptops and monitors; causes constant support tickets | Implement DPI-aware capture and UI-anchor-relative region resolution from day one |
| **Hardcoding All BSS Quest Text Strings Without Dynamic Parsing** | Seems easier than parsing numeric targets and progress | BSS updates (e.g., the Winter **Bloom/Petal** update) dynamically modify repeatable quest pools and break hardcoded lookup tables overnight | Parse quest headers and objective lines generically via regex/grammar (`Collect <N> <Type> from <Field> (<cur>/<max>)`) with graceful fallback for unrecognized objectives |
| **Trying to Ship Endgame Bosses, Planters, Puffshrooms, and All 13+ Bears in v1** | Feature-checklist envy against mature multi-year Natro/Fuzzy builds | Massive surface area causes brittle, half-working routines and delays v1 indefinitely | Ruthlessly scope v1 to bulletproof Core Loop + Overnight Reliability + 8 Core Bears; layer Planters, Bosses, Puffshrooms, Spirit/Onett/Dapper Bear, and Discord webhooks cleanly in v2+ |
| **Background / Minimized Window Automation (Hidden Input Injection)** | Users ask to play other games or browse while the macro runs in a minimized Roblox window | Roblox ignores synthetic `PostMessage`/`SendMessage` input when unfocused/minimized and requires foreground cursor/key events; workarounds verge on unsafe injection or break constantly | Clearly communicate foreground Windows session requirement; recommend RDP/VM or overnight AFK use (matching Natro/Revolution/Fuzzy reality) |

---

## Core Macro Loop & Overnight Reliability Breakdown

To make roadmap phasing concrete, here are the exact operational mechanics required in the core engine:

### 1. Core Gameplay Loop
1. **Preflight & Session Attachment:** Locate active Roblox window, verify foreground focus, compute client-area bounds + DPI scale factor, detect HUD anchors (top pollen/honey bar, hotbar slots 1–7, side menu buttons, buff bar).
2. **Hive Claiming & Slot Verification:**
   - If player is unspawned or just reconnected, walk along hive row (slots 1–6, right-to-left starting nearest Red Cannon), detect `"Claim Hive"` (`E`) prompt, claim hive, and record slot index (or honor user-configured slot 1–6).
   - Verify hive presence after reset by checking the hive pad / `"Make Honey"` prompt.
3. **Character Reset & Spawn Normalization:**
   - Trigger `Esc → R → Enter` (only when needed—never unnecessarily when `Walk` return preserves balloons/buffs).
   - Wait for respawn screen transition to clear, zoom camera to consistent distance, align camera pitch/yaw (top-down angled view used by BSS macros), set Classic camera & expected Shift Lock mode.
4. **Walkspeed & Haste Calibration:**
   - Base speed read from user config (measured unbuffed in BSS Settings/Character menu) or guided calibration helper.
   - During movement segments, sample buff bar for Haste icon/stack count (and optionally Oil/Bear Morph) to scale hold duration: `adjusted_ms = base_ms * (base_speed / effective_speed)`.
5. **Field Navigation (17 Fields Across 6 Bee Gates):**
   - **0-Bee Zone:** Sunflower, Dandelion, Mushroom, Blue Flower, Clover
   - **5-Bee Zone:** Spider, Bamboo, Strawberry
   - **10-Bee Zone:** Pineapple Patch, Stump
   - **15-Bee Zone:** Cactus, Pumpkin Patch, Pine Tree Forest, Rose
   - **25-Bee Zone:** Mountain Top
   - **35-Bee Zone:** Coconut, Pepper Patch
   - *Travel Modes:* Cannon + Parachute/Glider paths (fast, standard for mid/late accounts) AND ground-walk paths (essential for early-game Black/Mother/Panda Bear accounts that don't yet own a Glider or 25-bee Cannon access).
6. **Field Entry, Sprinkler & Gathering:**
   - Upon arrival, place configured Sprinkler (1x Basic/Supreme, or 2–4x pattern for Silver/Golden/Diamond).
   - Execute selected gathering pattern (`Squares`, `Snake`, `CornerXSnake`, `Stationary`, `e_lol`-style) with configurable dimensions, tool auto-click/hold, and optional field-bound Drift Compensation.
   - Monitor bag fill bar continuously (plus periodic check for unexpected character death or field ejection).
7. **Return to Hive & Conversion:**
   - Exit gather when `bag_fill >= threshold` (default 95–100%), `elapsed >= max_gather_minutes`, or quest objective completes.
   - Return via `Walk` (preserves bag pollen & hive balloon), `Whirligig` (instant teleport to hive if configured in hotbar), or `Reset` (fast, sacrifices bag pollen—used for mob runs or emergency recovery).
   - Press `E` at hive to start conversion; monitor pollen bar until `0%` AND wait for active Hive Balloon conversion (if present) up to a configurable max convert timeout.

### 2. Overnight Reliability Mechanics
- **Global Hotkey Supervisor:** Separate lightweight OS listener thread so `Pause`/`Stop` responds immediately even mid-sleep or mid-key-hold, cleanly releasing all held keys (`W/A/S/D`, `LeftClick`, `E`, `Shift`) so the user's keyboard is never left stuck down.
- **Drift & Stuck Recovery State Machine:**
  - *In-Field Drift:* Supreme Saturator template re-centering (endgame) OR periodic corner/wall bump alignment (early/mid-game).
  - *Navigation Failure / Stuck:* If expected visual landmark (e.g., hive `"Make Honey"` prompt, NPC dialog prompt, or field entry confirmation) fails to appear within timeout, escalate through: micro-jump/unstuck wiggle → character reset → full path retry → bounded retry limit before reconnect check.
  - *Death Detection:* Detect health bar depletion / respawn overlay during mob runs or field gathering → cleanly abort current segment and resume from hive.
- **Disconnect Detection & Auto-Reconnect:**
  - Continuously watch for Roblox `"Disconnected"` / `"Same account launched"` / `"Idle for 20 minutes"` error modals, frozen screen, or missing `RobloxPlayerBeta.exe` window.
  - Terminate stale client if frozen, launch configured **Private Server Share Link** (or public BSS game URI `roblox://placeId=1537690962`), wait for Roblox load screen + BSS play/spawn state, re-claim hive, and seamlessly resume the previous farming/quest state.

### 3. Modern UI & User Experience Expectations
- **Navigation Shell:** Left sidebar (`Dashboard`, `Gather`, `Quests`, `Mob Runs`, `Reconnect & Safety`, `Calibration`, `Logs`, `Settings`) — replaces Natro's tiny dense tabs.
- **Dashboard:** Big Start/Pause/Stop controls (mirrored with hotkey hints), live state pill (e.g., `Questing → Science Bear → Pine Tree (64%)`), active quest progress cards, session uptime, disconnects recovered, and recent event stream.
- **Guided First-Run Wizard & Preflight:** Walks non-technical players through Hive Slot, Base Movespeed, Sprinkler Type, Bee Count (gate unlocks), Translator unlocks (Bucko/Riley), and Private Server URL, then runs a 1-click **Preflight Check** against the live Roblox window before starting.
- **Mini / Compact Overlay Mode:** Collapsible always-on-top status strip (inspired by Fuzzy Macro) showing live state and Pause/Stop buttons without covering Roblox.

---

## 8 v1 Bears Mechanics & Task Taxonomy

This is the core differentiator of v1. All 8 bears share a common **Quest Engine** built on top of reusable action primitives, while accounting for each bear's exact BSS mechanics and safety boundaries.

### Per-Bear Mechanics Matrix

| Bear | Map Location & Gate | Structure & Cooldown | Primary Task Types Required | Special Mechanics & Edge Cases | Natro Support |
|------|---------------------|----------------------|-----------------------------|--------------------------------|---------------|
| **1. Black Bear** | Right of hives, in front of Red Cannon (**0-Bee**) | **75-quest main storyline** (→ Mythic Egg), then **infinite repeatables**. No cooldown. | 100% Pollen: general pollen, color pollen (Red/Blue/White), and specific field pollen across all zones (up to Stump, Mountain Top, Coconut, Pepper in late chain). | Requires user's **unlocked bee-gate setting** so macro doesn't attempt 25/35-bee fields before player unlocks them. | Repeatables only (NO 75-quest storyline) |
| **2. Mother Bear** | Under awning near Treat Shop / Sunflower (**0-Bee**) | **Fixed progression chain** (→ Star Egg & Star Treat) + high-tier expansion quests. No cooldown. | Raise `N` bees to Level `X` (Lv 2–10+); feed **Treats**; feed specific fruits/seeds (**Sunflower Seeds, Pineapples, Strawberries, Blueberries**); occasional Royal Jelly, Moon Charms, Baby Love tokens, or Gifted Bee count in late/expansion quests. | **Non-pollen bear!** Needs Hive-Slot UI feeding primitive (open inventory → select treat/fruit → drag/click hive bee → click Feed button). **Safety rule:** Auto-feed Treats & Fruits (with configurable budget/cap); **pause & notify user** for Royal Jelly / Moon Charm / Gifted Bee milestones. | None |
| **3. Brown Bear** | Behind Clover Field, next to Wealth Clock (**0-Bee**) | **Infinite scaling repeatables** (milestones at 25/50/75/100/200/400 → Silver/Gold/Diamond/Mythic Eggs). **1-hour cooldown** after each turn-in. | Purely field-specific pollen collection scaling with completed count & total bees. | Must persist and respect the **1-hour cooldown timer** per turn-in (and detect cooldown dialog text if started mid-cooldown) so macro skips visiting Brown Bear until ready. | None |
| **4. Panda Bear** | Behind Bamboo Field ledge (**5-Bee**) | **Fixed progression chain** (Silver/Gold Egg) → **15 Ant Quests** (Diamond Egg at 5, Star Egg at 10, Star Treat at 15). No cooldown. | Field mob defeats (**Ladybugs, Rhino Beetles, Spiders, Werewolf, Mantis, Scorpions**, early King Beetle); **Ant Challenge** (score points + defeat Regular, Fire, Army, Flying, Giant Ants). | Needs **two specialized combat modules**: (1) Respawn-timer-aware field mob-run patrol; (2) **Ant Challenge module** (claim free Ant Pass dispenser every 2h, enter Ant Gate, run survival/dodge pattern, collect tokens, read end-of-run reset). | None |
| **5. Science Bear** | Next to Yellow Cannon (**10-Bee**) | **31 main quests**: 16 initial + 15 Translator quests (Translators at #21, #26, #31; +25% Science Enhancement/quest). *(Post-31 Drive quests deferred to v2+ with RBC.)* | **Widest task variety:** General/color/field pollen; field mob kills; **Goo** (general/color/field); **Ability Tokens** (Red/Blue/White/specific); **Treats/Fruits**; **Blender crafting** (rare specific quests); **Badges** & **Discover X Bee Types**. | Automatable tasks (pollen, mobs, goo via hotbar Gumdrops, ability tokens, treat feeding) execute automatically. Account-gated tasks (*Discover X Bee Types*, *Earn X Badges*, *Use Royal Jelly*, *Blender craft*) are **detected cleanly**: macro completes all other sub-tasks first, then flags Science Bear as `Waiting for Player Action` without looping. | None |
| **6. Polar Bear** | Above Cactus Field (**15-Bee**) | **Infinite repeatables** (+1 permanent Polar Power/quest). No cooldown. | Field pollen + common field mob defeats (**Ladybugs, Rhino Beetles, Spiders, Mantis, Scorpions, Werewolf**). *(Recent BSS Bloom update can occasionally include Bloom/Petal tasks.)* | Bread-and-butter overnight quest grind. Shares mob-run & field-gather primitives seamlessly with Panda/Science/Bucko/Riley. | Supported (breaks occasionally on Bloom update) |
| **7. Gifted Bucko Bee** | 2nd floor of Blue HQ (**0-Bee** entrance; requires **Translator**) | **Infinite scaling repeatables** (150 → Hydroponic Planter, 250 → Tide Popper). No cooldown. | Blue pollen & Blue fields (Blue Flower, Bamboo, Pine Tree); **Blue Ability Tokens / Blue Bombs / Blue Boosts / Bubbles**; **Blueberries** (collect/feed); **Goo** from Blue fields; **Blue Field Booster** activation; blue-associated mob kills (Rhino Beetles, Mantis); occasional Bloom/Petal tasks. | Requires `Translator Unlocked` toggle. Needs hotbar Gumdrops (for Goo), Blue Field Booster walk+interact primitive, and ability-token gathering in blue fields. | Supported |
| **8. Gifted Riley Bee** | Roof of Red HQ (**0-Bee** entrance; requires **Translator**) | **Infinite scaling repeatables** (150 → Heat-Treated Planter, 250 → Dark Scythe). No cooldown. | Red pollen & Red fields (Mushroom, Strawberry, Rose, Pepper); **Red Ability Tokens / Red Bombs / Red Boosts / Flames**; **Strawberries** (collect/feed); **Goo** from Red fields; **Red Field Booster** activation; red-associated mob kills (Ladybugs, Scorpions, **Fire Ants** via Ant Challenge); occasional Bloom/Petal tasks. | Mirror of Bucko Bee for Red. Shares **Ant Challenge** primitive with Panda Bear specifically to handle Fire Ant quotas! | Supported |

### Unified Quest Engine Primitives (How All 8 Bears Reuse One System)

Rather than writing 8 brittle bespoke scripts, the v1 Quest Engine decomposes all 8 bears into **10 reusable primitives**:

1. **Quest Log Reader (OCR + Scroll):** Opens BSS side Quest Log, scrolls deterministically from top to bottom, captures & OCRs quest headers (`Black Bear: ...`, `Polar Bear: ...`) and objective rows (`Collect 50,000 Pollen from Bamboo Field. (12,400/50,000)`), outputs structured progress objects.
2. **NPC Navigator & Dialog Driver:** Walk/cannon paths from hive to all 8 NPCs → press `E` → click/advance dialog until closed → detect completion celebration, newly assigned quest, or cooldown message (Brown Bear 1h timer).
3. **Pollen Objective Fulfiller:** Maps field-specific pollen directly to that field; maps color pollen (Red/Blue/White) and general pollen to the user's highest-yield unlocked field matching that color (or an overlapping active quest field).
4. **Mob-Run Combat Primitive:** Respawn-timer-aware field patrol for **Ladybugs** (Mushroom/Strawberry/Clover), **Rhino Beetles** (Blue Flower/Bamboo/Pineapple), **Spiders** (Spider), **Mantis** (Pine Tree/Pineapple), **Scorpions** (Rose), and **Werewolf** (Cactus/Pumpkin/Pine Tree cave). Tracks respawn cooldowns (e.g., 5m Ladybug/Beetle, 20m Mantis/Scorpion, 30m Spider, 1h Werewolf) so the macro never wastes time patrolling empty fields.
5. **Ant Challenge Primitive (Panda Bear + Riley Bee Fire Ants):** Checks free Ant Pass dispenser (2h cooldown), walks to Ant Gate (20-bee zone), enters challenge, runs timed survival/dodge pattern across ant field until completion, and re-reads quest progress.
6. **Goo Primitive (Science, Bucko, Riley):** Triggers Gumdrops from a user-configured hotbar slot on an interval while gathering in the target field (with a user-configurable per-quest Gumdrop spend cap to prevent draining inventory!).
7. **Ability Token Primitive (Science, Bucko, Riley, Mother):** Gathers in a color-matched field using a wide token-sweeping pattern (e.g., `Squares` or `CornerXSnake`) to passively pick up Red/Blue/White/Bomb/Boost/Bubble/Flame/Focus/Baby Love tokens spawned by the player's hive.
8. **Field Booster Primitive (Bucko, Riley, Science):** Navigates to Blue HQ Booster, Red HQ Booster, or Mountain Top Booster (respecting 45-min booster cooldown) and triggers `E`.
9. **Hive Bee-Feeding Primitive (Mother, Science, Bucko, Riley):** Walks to player's hive, opens Inventory tab, locates Treats / Sunflower Seeds / Pineapples / Strawberries / Blueberries, clicks/drags onto target bee slot, and executes guarded batch feeding (respecting max-spend caps and target bee level).
10. **Multi-Quest Scheduler & Graceful Fallback:**
    - Computes an intersection score across all active enabled bears so shared fields (e.g., Pine Tree for Black + Brown + Polar + Bucko) and shared mob runs execute first.
    - Classifies any non-automatable or unrecognized task (e.g., *Discover X Bee Types*, *Earn X Badges*, *Use Royal Jelly*, *Blender Craft*, or new-update *Bloom Petal* tasks not yet supported) → finishes all other sub-tasks on that quest, marks the bear `Needs Player Action` in the UI, and continues cycling all remaining enabled bears without stalling.

---

## Feature Dependencies

```
[Standalone App Shell & Global Hotkeys]
    └──enables──> [DPI-Aware Screen Capture & HUD Anchor Detector]
                      ├──requires──> [Preflight Health Check]
                      └──enables──> [Character Reset & Camera Normalizer]
                                        └──enables──> [Hive Detection & Slot Claiming]
                                                          └──enables──> [Walkspeed & Haste Calibrator]
                                                                            └──enables──> [Field Navigation Paths (17 Fields)]
                                                                                              ├──enables──> [Sprinkler + Geometric Gather Patterns]
                                                                                              │                 ├──requires──> [Bag-Full Detection]
                                                                                              │                 ├──requires──> [Hive Return & Conversion]
                                                                                              │                 └──enhanced by──> [Drift Comp & Stuck Recovery]
                                                                                              ├──enables──> [Mob-Run Combat Primitive]
                                                                                              └──enables──> [NPC Paths (8 Bears) & Dialog Driver]

[DPI-Aware Screen Capture & HUD Anchor Detector]
    ├──enables──> [Disconnect Detector & Auto-Reconnect] ──requires──> [Hive Detection & Slot Claiming]
    └──enables──> [Quest Log OCR & Objective Parser]
                      └──enables──> [Modular Quest Engine & Multi-Quest Scheduler]
                                        ├──requires──> [NPC Paths (8 Bears) & Dialog Driver]
                                        ├──requires──> [Sprinkler + Geometric Gather Patterns]
                                        ├──requires──> [Mob-Run Combat Primitive] (Panda, Polar, Science, Bucko, Riley)
                                        ├──requires──> [Goo / Ability Token / Field Booster Primitives] (Science, Bucko, Riley)
                                        ├──requires──> [Hive Bee-Feeding Primitive] (Mother, Science, Bucko, Riley)
                                        └──requires──> [Ant Challenge Primitive] (Panda, Riley)

[Opt-In Plugin Seam (GatheringStrategy)] ──enhances (v2+)──> [Sprinkler + Geometric Gather Patterns]
[Offline Screenshot Fixture Harness] ──validates──> [DPI-Aware Screen Capture, HUD Detector, Quest Log OCR, State Machines]
```

### Dependency Notes

- **DPI-Aware Capture & HUD Anchoring must come first:** Every downstream visual detector (bag fill, hive claim, Haste stacks, disconnect modal, quest log OCR) depends on consistent, DPI-safe coordinate resolution. Building this cleanly upfront prevents the cascading resolution bugs that plague Natro.
- **Core Farming Loop must stabilize before Quest Engine:** Black Bear, Brown Bear, Polar Bear, Science Bear, Bucko Bee, and Riley Bee all delegate pollen gathering to the core loop. If navigation, Haste compensation, bag detection, or hive conversion are flaky, quest automation multiplies those failures.
- **Bear Rollout Naturally Tiers by Primitive Complexity:**
  - *Tier 1 (Pollen-only bears):* **Black Bear** + **Brown Bear** (validates Quest Log OCR, NPC dialog, cooldown tracking, bee-gate filtering, and multi-quest field selection).
  - *Tier 2 (Pollen + Mobs):* **Polar Bear** (validates respawn-timer-aware mob-run loop).
  - *Tier 3 (Mobs + Ant Challenge + Boosters + Goo + Tokens + Feeding):* **Bucko Bee**, **Riley Bee**, **Panda Bear**, **Mother Bear**, and **Science Bear** (each adds 1–2 focused primitives rather than reinventing the engine).
- **Auto-Reconnect depends on Hive Claiming:** Rejoining a private server drops the player at spawn with no hive claimed; reconnect is only overnight-viable once hive auto-claim and state resume work reliably.
- **Offline Fixture Harness decouples QA from live Roblox:** By abstracting `ScreenSource`, `InputDriver`, and `Clock` behind interfaces from Phase 1, the Quest Parser, State Machine, Scheduler, and Vision detectors can all be unit- and integration-tested offline on saved BSS screenshots.

---

## MVP Definition

### Launch With (v1)

Minimum viable product that immediately beats Natro for early/mid/late players and matches the `PROJECT.md` contract:

- [ ] **Standalone Windows App & Modern UI** — Zero-setup `.exe`/installer, sidebar navigation, guided first-run wizard, preflight check, live status/logs, global hotkeys (`F1`/`F2`/`F3`).
- [ ] **DPI-Aware Vision & Offline Test Harness** — Works across 100%/125%/150% Windows DPI and common resolutions; fixture-based offline test suite + dry-run mode.
- [ ] **Rock-Solid Core Loop** — Hive detection/claiming (slots 1–6), character reset & camera normalization, base walkspeed + Haste compensation, all 17 field paths (cannon + ground fallback), sprinkler placement, 4–5 proven geometric gather patterns, bag-full detection, Walk/Reset/Whirligig return, and honey/balloon conversion.
- [ ] **Overnight Reliability Suite** — Drift compensation (both Supreme Saturator and non-Saturator wall/corner alignment), stuck/death recovery with bounded retries, disconnect detection, and Private Server / Public auto-reconnect with seamless resume.
- [ ] **Modular 8-Bear Quest Engine** — Quest Log OCR + scroll parser, NPC dialog handler, multi-quest shared-field scheduler, safety-gated manual-task notifier, and full automation primitives covering:
  - **Black Bear** (75-quest storyline + repeatables)
  - **Mother Bear** (guarded Treat/Fruit feeding + level tracking + safe pause on Royal Jelly/Gifted gates)
  - **Brown Bear** (infinite repeatables + 1-hour cooldown tracker)
  - **Panda Bear** (field mob runs + Ant Challenge routine)
  - **Science Bear** (31 quests: pollen, mobs, goo, ability tokens, guarded treats + clean pause on Badges/Discover Bees/Blender)
  - **Polar Bear** (pollen + mob runs)
  - **Bucko Bee & Riley Bee** (color pollen, ability tokens, goo, field boosters, mob runs, Fire Ants, fruit feeding)
- [ ] **Clean Plugin / Strategy Seam** — Decoupled `GatheringStrategy` interface so v2+ optional AI/CV modules plug in cleanly without changing core architecture.

### Add After Validation (v1.x)

High-value polish features to add right after v1 core & 8-bear stability are proven in live overnight runs:

- [ ] **Natro Macro Config Importer** — Trigger: users migrating from Natro want 1-click import of hive slot, movespeed, sprinkler, and private server link (proven adoption booster used by Fuzzy Macro).
- [ ] **Multi-Profile Switching & Auto-Scheduler** — Trigger: players want easy switching between "Quest Grind Profile" and "Overnight Honey Profile".
- [ ] **Bloom / Petal Smart Field Selection** — Trigger: if BSS Bloom update quests frequently block Polar/Bucko/Riley repeatables, add optimal petal-color field routing and opt-in Bloom Shaker usage.
- [ ] **Diagnostic Snapshot Exporter** — Trigger: public GitHub launch generates user bug reports; 1-click anonymized screenshot + log bundle drastically cuts triage time.

### Future Consideration (v2+)

Explicitly deferred from v1 per `PROJECT.md` to protect scope, speed, and reliability:

- [ ] **Opt-In Local AI / CV Smart Gathering** — Token chasing (inspired by Revolution AI Gather / Fuzzy BloomsAI); deferred so v1 stays lightweight with zero heavy ML runtime dependencies.
- [ ] **Planters Management** — Nectar tracking, auto-planting, harvest timers, and Wax optimization; complex stateful subsystem best built as a dedicated v2 module.
- [ ] **Endgame Bosses & Server Hopping** — Vicious Bee (Vic Hop), Mondo Chick (Mondo Hop), Coconut Crab, Stump Snail, Tunnel Bear, Commando Chick, Stick Bug.
- [ ] **Puffshrooms & Sticker Seeker / Printer** — High visual variance / CV-heavy activities that benefit directly from the v2 vision module.
- [ ] **Remaining Permanent & Seasonal Bears** — Spirit Bear, Onett, Dapper Bear, Robo Bear (and RBC), Gummy Bear, Honey Bee, and Beesmas event NPCs — cleanly added onto the v1 modular quest engine.
- [ ] **Discord Webhooks & Remote Control Bot** — Hourly honey charts, status alerts, `/stop`, `/screenshot`, and remote management.
- [ ] **Boosting, Dispensers & Utility Suite** — Wealth Clock, Wind Shrine, Auto-Jelly / SSA Roller, Blender queue, Tad Sync / multi-account coordination.
- [ ] **macOS / Linux Support** — Requires separate OS capture/input backends; Windows Roblox client covers the vast majority of BSS players first.

---

## Feature Prioritization Matrix

| Feature | User Value | Implementation Cost | Priority |
|---------|------------|---------------------|----------|
| Standalone Windows app + Modern UI + Global Hotkeys | HIGH | MEDIUM | P1 |
| DPI-aware screen capture + HUD anchor detection + Offline test harness | HIGH | MEDIUM | P1 |
| Hive claiming/detection + Reset/Camera normalization + Haste compensation | HIGH | HIGH | P1 |
| All 17 field paths (cannon + walk fallback) + Sprinklers + Gather patterns | HIGH | HIGH | P1 |
| Bag-full detection + Hive return (`Walk`/`Reset`/`Whirligig`) + Honey/Balloon convert | HIGH | MEDIUM | P1 |
| Drift compensation (Saturator + non-Saturator) + Stuck/death recovery | HIGH | HIGH | P1 |
| Disconnect detection + Private Server auto-reconnect | HIGH | MEDIUM | P1 |
| Quest Log OCR + NPC dialog handler + Multi-quest scheduler | HIGH | HIGH | P1 |
| Tier 1 Bears: Black Bear (story + repeatables) & Brown Bear (1h cooldown) | HIGH | MEDIUM | P1 |
| Tier 2 Bear: Polar Bear + Respawn-aware Mob-Run combat primitive | HIGH | MEDIUM | P1 |
| Tier 3 Bears: Bucko Bee, Riley Bee, Panda Bear (Ant Challenge), Mother Bear (Feeding), Science Bear (Goo/Tokens/Safety gates) | HIGH | HIGH | P1 |
| Clean `GatheringStrategy` / module plugin seam for v2+ AI/CV | MEDIUM | LOW | P1 |
| Natro settings importer + Multi-profile presets + Mini overlay mode | MEDIUM | LOW | P2 |
| Bloom/Petal field routing + Diagnostic snapshot exporter | MEDIUM | MEDIUM | P2 |
| Opt-in Local AI/CV token gathering | HIGH | HIGH | P3 |
| Planters, Bosses (Vic/Mondo Hop), Puffshrooms, Spirit/Onett/Dapper Bear, Discord Webhooks | HIGH | HIGH | P3 |

**Priority key:**
- **P1:** Must have for v1 launch
- **P2:** Should have, add in v1.x after validation
- **P3:** Future consideration (v2+)

---

## Competitor Feature Analysis

| Feature | Natro Macro | Revolution Macro | Fuzzy Macro | Our Approach (v1) |
|---------|-------------|------------------|-------------|-------------------|
| **License & Pricing** | 100% Free & Open Source (AHK) | Freemium (Paid "Revolution Pro" tier; proprietary/closed) | 100% Free & Open Source (macOS origin, expanding to Windows) | **100% Free & Open Source** (Windows-native standalone app) |
| **Installation & Setup** | Manual AHK/folder setup; breaks in OneDrive; strict 100% DPI requirement | Standalone installer, but antivirus false-positive & trust complaints | Launcher/installer (macOS-first; Windows support maturing) | **Zero-setup Windows `.exe`/installer** with guided wizard + preflight checks |
| **UI & UX** | Dated, cramped AutoHotkey tabbed dialog; cryptic `"GUI Offset"` errors | Modernized UI with AI toggles | Clean modern UI, themes, mini-mode, Natro profile import | **Modern, approachable desktop UI** with plain-English preflight & live quest dashboard |
| **DPI & Resolution Support** | Strict 100% Windows scaling only (top user complaint) | Better than Natro, occasional avatar/boundary scaling bugs | Good multi-display handling on macOS; evolving on Windows | **DPI-aware capture + anchor-relative layout** (100%/125%/150% supported natively) |
| **Core Farming & Honey/Hr** | Gold standard for overnight Blue Hive honey; Supreme Saturator drift comp | Strong, smooth AI movement; higher RAM usage | Competitive patterns (`Octo`, `Pepper/Rose Sense`) + BloomsAI | **Rock-solid deterministic loop** + both Saturator & non-Saturator drift comp |
| **8 Core Bears Coverage** | Only Polar, Bucko, Riley, and Black Bear repeatables (NO Black Bear story, Brown, Mother, Panda, Science) | Broad quests, occasional feed-bee & completion-loop bugs | Broad Quest V2 with shared-field optimization (Polar, Brown, Black, Bucko/Riley, Panda, Science, Mother, Onett, Spirit) | **All 8 core progression & repeatable bears in v1** with shared-field batching & strict safety guardrails on destructive/manual steps |
| **AI / CV Token Chasing** | None (pattern-based) | Built-in AI Gather (heavy RAM footprint) | Built-in BloomsAI | **Deferred to v2+ as an opt-in plugin** so v1 stays fast, lightweight, and stable |
| **Endgame Extras (Planters, Vic Hop, Discord)** | Very mature (Planters, Boost, Discord webhooks, Beesmas) | Strong Vic Hop, Mondo Hop, Tad Sync, RBC | Planters, Bosses, Free Discord Bot, Fuzzy Remote | **Explicitly deferred to v2+** to keep v1 focused, reliable, and shippable |
| **Automated Offline Testing** | Minimal (largely live-game community testing) | Internal/closed | Community-driven | **First-class offline test architecture** (screenshot fixtures, logic/state-machine tests, dry-run input simulator) |

---

## Sources

- **Bee Swarm Simulator Wiki (Fandom)** — Verified mechanics, bee gates (0/5/10/15/25/35), field lists, cooldowns, and quest structures for Black Bear, Mother Bear, Brown Bear (1-hour cooldown, milestone eggs), Panda Bear (15 Ant Quests), Science Bear (31 quests, Translators #21/#26/#31, Science Enhancement), Polar Bear (Polar Power), Gifted Bucko Bee & Gifted Riley Bee (Translators, 150/250 milestones, Goo/Boost/Token/Mob pools), and the Winter Bloom/Petal update mechanics. *(Confidence: HIGH)*
- **Natro Macro Documentation & Community Issues** — Verified Natro tab structure (`Gather`, `Collect/Kill`, `Boost`, `Quests`, `Planters`, `Status`, `Settings`), supported quest givers (Polar, Bucko, Riley, Black Bear repeatables; Brown Bear unsupported), Supreme Saturator drift compensation, Move Speed / Haste correction, OCR quest menu scrolling, and top user complaints (strict 100% Windows DPI scaling, `"Unable to Detect In-Game GUI Offset!"`, OneDrive/AHK issues, GPU sharpening/English-only requirements). *(Confidence: HIGH)*
- **Revolution Macro & Fuzzy Macro Public Info & Community Feedback** — Verified Revolution Macro's freemium/proprietary model, AI Gather, Vic Hop/Tad Sync/RBC features, and user reports (RAM usage, reset loops, feed-bee/quest-completion glitches); verified Fuzzy Macro's open-source macOS→Windows evolution, Quest V2 shared-field optimization, BloomsAI, modern UI/mini-mode, and Natro profile import. *(Confidence: MEDIUM-HIGH)*

---
*Feature research for: Bee Swarm Simulator Windows Desktop Macro*
*Researched: 2026-12-30*
