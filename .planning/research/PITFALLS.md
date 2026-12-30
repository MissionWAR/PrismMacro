# Pitfalls Research

**Domain:** Windows Desktop External Game Automation — *Bee Swarm Simulator* (Roblox) Macro
**Researched:** 2026-12-30
**Confidence:** HIGH

## Critical Pitfalls

### Pitfall 1: Treating Windows Virtual Keys & Absolute Mouse Coordinates as Valid Roblox Gameplay Inputs

**What goes wrong:**
Keyboard movement (`WASD`), jump (`Space`), camera rotation, and tool activation either fail intermittently, get completely ignored in-game, or spin the camera wildly. Standard desktop automation libraries (like `pyautogui` or naïve `PostMessage`/`WM_KEYDOWN` wrappers) appear to work on Windows Notepad or Roblox menus, then break inside the live 3D Roblox viewport.

**Why it happens:**
The Roblox Windows desktop client polls hardware-level input streams (DirectInput / Raw Input / `WM_INPUT`) for 3D movement and camera control rather than relying solely on translated Win32 virtual key messages (`VK_*`). Sending `SendInput` without `KEYEVENTF_SCANCODE` (hardware scan codes, e.g., `0x11` for `W`) or attempting `PostMessage` to an unfocused window is ignored by the 3D engine. Likewise, rotating the Roblox camera (via right-click drag or Shift-Lock) requires relative mouse deltas (`MOUSEEVENTF_MOVE` *without* `MOUSEEVENTF_ABSOLUTE`), which are further warped if Windows **"Enhance pointer precision"** (mouse acceleration) is enabled. Finally, non-QWERTY layouts or active CapsLock/Shift states can desync virtual-key assumptions.

**How to avoid:**
- Build the Windows input driver exclusively on Win32 `SendInput` using **hardware scan codes** (`KEYEVENTF_SCANCODE`, plus `KEYEVENTF_EXTENDEDKEY` for arrow/navigation keys) mapped via `MapVirtualKeyExW` or explicit US-layout scan codes for movement keys.
- Use relative deltas (`MOUSEEVENTF_MOVE` without `MOUSEEVENTF_ABSOLUTE`) for camera rotation, and reserve normalized absolute coordinates (`MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_VIRTUALDESK`) strictly for 2D UI clicks.
- Prefer keyboard camera rotation (`O`/`I` zoom, `,`/`.` 45° camera snap turns in Roblox Classic camera mode) over pixel-delta mouse dragging wherever deterministic heading is required; keyboard snap turns are completely immune to Windows mouse acceleration and sensitivity settings.
- Detect and warn on startup if Windows mouse acceleration (`SPI_GETMOUSE`) is enabled or if non-standard camera settings are detected during calibration.

**Warning signs:**
- Dry-run unit tests pass, or UI button clicks work, yet the avatar refuses to walk or turn in live Roblox.
- Camera turns overshoot by inconsistent angles depending on turn speed (classic mouse acceleration symptom).
- Movement breaks for international users on AZERTY/QWERTZ keyboards.

**Phase to address:**
Phase 1 (Windows Input & Window Management Foundation).

---

### Pitfall 2: "Stuck Keys" & Focus-Loss Input Leakage on Pause, Crash, or Notification Popups

**What goes wrong:**
When the user hits the Pause/Stop hotkey, when an unhandled exception terminates the macro worker, or when a Windows toast notification / Discord popup steals foreground focus, held keys (`W`, `A`, `S`, `D`, `Shift`, `LeftMouse`) remain logically pressed down in Windows. The avatar keeps walking off the field into walls—or worse, the macro sprays `WASD`, `E`, `R`, and mouse clicks into the user's browser, code editor, or Windows desktop.

**Why it happens:**
Win32 `SendInput` injects stateful key-down events into the global OS input queue. If the macro exits, pauses, or loses window focus between a `KEY_DOWN` and its matching `KEY_UP`, Windows never synthesizes the missing release. Additionally, Windows enforces a **Foreground Lock Timeout** (`SPI_SETFOREGROUNDLOCKTIMEOUT`), causing naive `SetForegroundWindow(robloxHwnd)` calls from a background process to silently fail (flashing the taskbar icon orange instead of focusing Roblox) while the macro blindly continues sending keystrokes to whichever window actually has focus.

**How to avoid:**
- Wrap all key/mouse holds in a tracked **Input State Ledger** (RAII guard / context manager) that records every currently pressed scan code and mouse button.
- Register a guaranteed `release_all_inputs()` cleanup hook executed synchronously on: Pause hotkey, Stop hotkey, worker thread crash/exception, Roblox foreground loss, and process exit (`atexit` + OS console/termination signals).
- Before every input batch or timed movement tick, verify `GetForegroundWindow() == robloxHwnd` (and that Roblox is not minimized). If focus is lost, immediately call `release_all_inputs()`, pause execution, and either wait or attempt controlled focus restoration (never blindly send inputs to an unverified foreground window).
- Check for open Roblox chat (`/` accidentally pressed) or Escape menu before resuming movement, as both intercept `WASD`.

**Warning signs:**
- Pressing the Stop hotkey leaves the Roblox character endlessly walking forward or strafing until the user manually taps `W`/`A`/`S`/`D`.
- Alt-tabbing away from Roblox causes macro keys to type gibberish into other open apps.
- `SetForegroundWindow` returns `FALSE` when recovering from a reconnect or desktop notification.

**Phase to address:**
Phase 1 (Windows Input & Window Management Foundation) and Phase 4 (Overnight Reliability & Hotkeys).

---

### Pitfall 3: Hardcoded 100%-DPI / 1080p Coordinate Assumptions & Multi-Monitor / Capture Failures

**What goes wrong:**
Vision detectors, OCR crops, and UI clicks break completely on 125%/150% Windows display scaling (the default on almost all modern Windows 10/11 laptops), on 1440p/4K/1366×768 monitors, on multi-monitor setups with negative coordinates, or when Roblox runs windowed vs fullscreen. Worse, screen capture returns solid black frames on Direct3D/Vulkan Roblox windows or hybrid-GPU laptops. This is the single most reported bug category across Natro Macro, Revolution Macro, and Fuzzy Macro.

**Why it happens:**
1. **DPI virtualization:** Without `DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2` declared in the app manifest/startup, Windows silently scales coordinates and captured bitmaps behind the macro's back, shifting every ROI offset. Conversely, under Per-Monitor V2, `GetWindowRect` returns physical pixels (including invisible Windows 10/11 DWM drop-shadow borders!) while some UI APIs expect logical pixels.
2. **Window chrome vs client area:** Hardcoding screen coordinates breaks between windowed mode (with title bar) and borderless fullscreen, and breaks completely on the Microsoft Store UWP Roblox client.
3. **Negative multi-monitor coordinates:** A secondary monitor positioned left of or above the primary display has negative X/Y coordinates; `SendInput` absolute mouse positioning requires normalizing against the full virtual desktop (`SM_XVIRTUALSCREEN`, `SM_YVIRTUALSCREEN`, `SM_CXVIRTUALSCREEN`, `SM_CYVIRTUALSCREEN`) with `MOUSEEVENTF_VIRTUALDESK`, otherwise clicks snap to the wrong monitor.
4. **Black-screen capture:** Legacy GDI `BitBlt` / `PrintWindow` fails or returns black bitmaps on hardware-accelerated Direct3D swap chains, and DXGI Desktop Duplication fails when the macro runs on an integrated GPU while Roblox runs on a discrete GPU.

**How to avoid:**
- Declare `DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2` at process startup (manifest + runtime call).
- Anchor **every** vision ROI and click target relative to the Roblox window's **client area** (`GetClientRect` + `ClientToScreen`), never full-screen origin `(0, 0)` and never `GetWindowRect` (which includes DWM invisible borders and title bars).
- Normalize all coordinates using client-area aspect/anchor rules (e.g., Roblox's HUD uses fixed-pixel topbar/corner anchors on some elements and proportional anchors on others—anchor HUD detections to detected UI landmarks like the Roblox menu button / Pollen bar / Honey bar rather than raw screen percentages alone!).
- Use **Windows.Graphics.Capture (WGC)** as the primary window capture backend (natively captures Direct3D swap chains per-window across mixed-DPI monitors without black screens), with DXGI Desktop Duplication as a fallback.
- Normalize `SendInput` absolute clicks against the virtual desktop bounds with `MOUSEEVENTF_VIRTUALDESK`, and explicitly detect/warn if the user launches the Microsoft Store UWP Roblox app instead of the standard Win32 web-installed client.

**Warning signs:**
- "Unable to detect in-game GUI offset!" errors whenever Windows scaling is 125% or 150%.
- Saved debug captures show black images, cropped corners, or a ~30px vertical shift between windowed and fullscreen modes.
- Moving Roblox to a left-hand secondary monitor sends clicks to the primary monitor.

**Phase to address:**
Phase 1 (Screen Capture, Coordinate Normalization & DPI Foundation).

---

### Pitfall 4: Movespeed Variance & Field Drift Causing Wall-Walking and Infinite Reset Loops

**What goes wrong:**
A gather pattern or hive-to-field path that runs flawlessly in a 2-minute test drifts off the field within 5–10 minutes of real gameplay. The character falls off ledges, walks into walls, gets stuck behind fences/ramps, and enters endless character-reset loops—destroying overnight honey/quest reliability.

**Why it happens:**
In *Bee Swarm Simulator*, player walkspeed is **not constant**. Haste tokens stack 1×–10× (+10% speed per stack), Bear Morph adds +4 speed, Oil / Tropical Drink / Coconut Haste / Melody / field winds fluctuate continuously, and FPS drops or Roblox server lag introduce timing jitter. Open-loop timed key holds (`hold W for 1200ms`) accumulate positional error on every single leg. Furthermore, Natro Macro's well-known "Field Drift Compensation" relies on spotting the bright neon-blue **Supreme Saturator** sprinkler—which early-to-mid-game players (using Basic, Silver, Gold, or Diamond sprinklers) do **not** own!

**How to avoid:**
- **Never rely on uncompensated open-loop timers** for long paths or multi-minute field gathering.
- Implement **Move Speed Correction**: require unbuffed base movespeed calibration (explicitly guiding users to measure with zero buffs, or auto-reading from the BSS Stats tab), track active speed buffs (Haste stack count, Bear Morph, Oil) from the buff bar, and dynamically scale movement hold durations on every step.
- Design **tiered Field Drift Compensation** that works for *all* progression stages, not just endgame Supreme Saturator owners:
  - *Endgame tier:* Visual sprinkler anchor re-centering (Supreme Saturator).
  - *Early/mid-game tier:* Periodic deterministic **corner/wall alignment** (briefly walking into a known field corner fence to zero out accumulated X/Y error) and field-color/boundary checks.
- Enforce **bounded step watchdogs** and **inactive-progress/stuck detection** (e.g., if pollen hasn't increased for N seconds during gather, or hive conversion never triggers after walk-back, trigger a clean reset/recovery instead of looping forever).
- Warn users about oversized/tiny Roblox avatar bundles (R15/Anthro packages alter collision hitboxes and ramp climbs compared to standard blocky avatars).

**Warning signs:**
- Paths overshoot ramps (e.g., Red Cannon, Polar Bear ramp, Blue/Red HQ stairs) whenever Haste is active.
- Character slowly creeps toward one edge of a field over 3–5 pattern loops.
- Early-game testers without Supreme Saturator drift out of fields while endgame testers do not.

**Phase to address:**
Phase 2 (Core Navigation, Movespeed Scaling & Gathering Loop) and Phase 4 (Stuck Detection & Overnight Recovery).

---

### Pitfall 5: Vision & OCR Fragility Under BSS Lighting, Balloons, HUD Overlaps, and Roblox UI Updates

**What goes wrong:**
Detectors that work cleanly in bright daytime empty-server screenshots fail unpredictably during real overnight sessions:
- **Hive detection loops:** A Buoyant Bee balloon floating above the hive occludes the hive pad or tricks the detector into thinking the player is at spawn, causing infinite reset loops. Cub Buddies, bees, or other players block the `[E]` prompt.
- **Bag-full misreads:** Capacity buffs, Balloon Blessing, or minor color shifts cause the macro to either never convert (gathering at 100% bag for hours) or reset prematurely before finishing hive/balloon conversion.
- **Lighting & particle breakage:** BSS's **night cycle**, Bear Morph tint, Mondo Chick, Honeystorm, Mythic Meteor Shower, Festive Sprout, Windows Night Light, HDR, or NVIDIA/AMD GPU sharpening shift raw RGB values enough to break strict pixel/color-equality checks.
- **HUD occlusions:** Open Roblox chat, expanded Leaderboard (`Tab`), multi-row Buff bars, server-wide announcements ("A Mythic Meteor Shower has been summoned!"), trade/sticker popups, or Roblox Topbar UI redesigns cover or shift the exact regions vision reads.
- **OCR runtime failures:** Stripped Windows builds (e.g., Tiny10/Tiny11) or non-English Windows locales lack Windows built-in OCR language packs, crashing macros that depend on `Windows.Media.Ocr` without a bundled fallback.

**How to avoid:**
- **Eliminate fragile exact-RGB checks:** Use HSV/Lab color ranges, structural/edge-based template matching (normalized cross-correlation), or relative luminance ratios so night lighting and mild color filters do not break detection.
- **Pre-flight HUD hygiene:** At macro start and after every reconnect, actively normalize UI state (close Roblox Leaderboard via `Tab` if open, collapse chat if open, verify Roblox graphics level & zoom, close stray modal dialogs).
- **Multi-signal verification for critical states:**
  - *Hive detection:* Do not rely on a single static pixel on the hive pad. Combine hive-slot geometry/offset walking, `[E] Make Honey` prompt detection (matching both icon/border + text), and post-`E` confirmation (pollen bar actively decreasing or conversion beam/timer active). Wait for balloon conversion to finish before leaving hive.
  - *Bag-full detection:* Read the pollen bar fill ratio across a horizontal scanline inside the anchored bar frame (comparing filled vs unfilled contrast, not a single hardcoded red RGB pixel) and cross-check with OCR/debounce across 2–3 frames to avoid transient particle flashes.
- **Decouple OCR engine from OS language packs:** Bundle a lightweight, self-contained offline OCR engine (e.g., ONNX-based RapidOCR/PaddleOCR or bundled Tesseract traineddata for BSS's font) instead of assuming Windows UWP OCR packs are installed.
- **Centralize UI anchors & versioned asset profiles:** Keep all Roblox Topbar / BSS HUD templates and relative anchor definitions in data files (not scattered magic numbers in code) so Roblox UI updates require a tiny config patch, not a codebase rewrite.

**Warning signs:**
- Hive detector resets 3+ times in a row when a balloon is active at the hive.
- Bag-full detection triggers randomly at night or during Honeystorm/Meteor showers.
- Overnight runs stall immediately after a server announcement banner or a user accidentally leaves Leaderboard open.
- Fresh Windows VM testers hit "No supported OCR languages installed" errors.

**Phase to address:**
Phase 1 (Capture & Anchored Vision Layer), Phase 2 (Core Gameplay Vision), and Phase 4 (Overnight Robustness).

---

### Pitfall 6: Bear Quest Automation Deadlocks & Destructive Resource Traps (The 8-Bear v1 Matrix)

**What goes wrong:**
Automating the 8 v1 bears (Black, Mother, Brown, Panda, Science, Polar, Bucko, Riley) naïvely causes two catastrophic failure modes:
1. **Silent infinite deadlocks:** The macro tries to complete an objective it cannot perform (e.g., Science Bear's "Discover 15 Bee Types", Panda Bear's "Ant Challenge score 250 / defeat Tunnel Bear", Bucko/Riley Bee locked behind an unassigned Science Bear **Translator**, a mob on respawn cooldown, or a quest requiring a field behind a 15/25/35-bee gate the player hasn't unlocked). It loops forever doing nothing.
2. **Destructive account damage:** Automating Mother Bear's "Feed X treats/fruits to bees" or Science Bear/Black Bear's "Use Royal Jelly / Star Jelly / Ant Pass" without strict user safeguards could feed away rare crafting fruits (Strawberries, Blueberries, Pineapples, Sunflower Seeds), accidentally use a **Star Treat**, or Royal-Jelly over a player's **Gifted / Mythic / Event bee**!

**Why it happens:**
Unlike Natro Macro (which only automates simple repeatable quests for Polar, Bucko, Riley, and post-storyline Black Bear), v1 targets **8 bears including full progression storylines** (Mother, Science, Panda, Black, Brown). Their quest pools mix easily automatable objectives (field pollen, common field mobs, ability tokens) with **non-automatable, gated, or high-risk objectives**:
- **Mother Bear:** Heavily centered on feeding treats/fruits and raising bee levels (high risk of wasting inventory or misclicking hive slots).
- **Science Bear:** Requires discovering unique bee types (Royal Jelly), earning Badges, collecting Goo (requires Gummy Bee/Gumdrops), Field Boosters, Ant Challenge, and gates **Bucko Bee & Riley Bee** behind Translators (quests #21, #26, #31).
- **Panda Bear:** Progresses from common mobs (Ladybugs, Rhino Beetles, Spiders, Scorpions, Mantises, Werewolves) into Ant Challenge waves, King Beetle, Tunnel Bear, and Stick Bug.
- **Black Bear:** 75 finite storyline quests spanning early-to-late bee-gate fields before transitioning to infinitely repeatable quests.
- **Brown Bear:** Enforces a strict **1-hour cooldown** after turn-in and scales dynamically into fields that may contain Stump Snail or exceed the player's bee gate.
- **Polar / Bucko / Riley:** Repeatable pools include mob kills with respawn timers, specific colored pollen, nectar/ability tokens, and occasional game-update objectives (e.g., petals/blooms/stickers) that break hardcoded parsers.

**How to avoid:**
- **Classify every quest objective into an explicit capability taxonomy:**
  1. `AUTOMATABLE_SAFE`: Field pollen collection, standard field mob kills (with respawn-aware scheduling so the macro farms pollen instead of idling on a dead mob), basic ability/pollen tokens, hive conversion.
  2. `AUTOMATABLE_GATED_OPT_IN`: Consumable actions (e.g., feeding *plain Treats only*—never fruits/Star Treats/Royal Jellies—to a user-designated safe slot, or clicking free Field Boosters). **Disabled by default** behind explicit opt-in toggles and hard inventory safeguards.
  3. `MANUAL_REQUIRED` (Never auto-execute): Using Royal Jelly / Star Jelly / Star Treats / Eggs, Ant Challenge, Bosses (King Beetle, Tunnel Bear, Stump Snail, Stick Bug — deferred to v2+), discovering bee types, assigning Translators, earning gated Badges, or farming fields locked behind an unreached bee gate.
- **Graceful Quest Quarantine & Notification:** When a bear's active quest contains *any* `MANUAL_REQUIRED` or unrecognized objective (e.g., after a BSS update), **never deadlock or loop**. Complete all automatable sub-objectives on that quest, then mark that bear as `BLOCKED_MANUAL_ACTION_NEEDED` with a clear UI badge/log explaining the exact blocking objective, and smoothly continue cycling the remaining active bears + fallback farming loop.
- **Enforce bear-specific lifecycle rules in the Quest Engine:**
  - Track Brown Bear's 1-hour turn-in cooldown timer so the macro doesn't repeatedly walk to Brown Bear early.
  - Detect Bucko/Riley Translator missing dialog ("..." / gibberish) and automatically disable that bear with a clear UI explanation instead of retrying every loop.
  - Distinguish finite storyline completion vs repeatable mode (Black, Mother, Panda, Science).

**Warning signs:**
- Macro repeatedly walks to the same bear, fails to complete or claim, resets, and repeats forever.
- Quest parser silently ignores unknown lines from a BSS update and declares an incomplete quest "done" (or never finishes it).
- Any automation path clicks inside the Hive UI or Inventory/Items tab without an explicit, allow-listed item check.

**Phase to address:**
Phase 3 (Modular Bear Quest Engine & Objective Safety Classification).

---

### Pitfall 7: Quest Log Scrolling, Multi-Objective Clipping & NPC Interaction Failures

**What goes wrong:**
Even for 100% automatable quests, the macro misses active quests, misreads progress percentages, or fails to talk to the bear NPC to claim/accept quests.

**Why it happens:**
1. **Quest log scrolling:** Players commonly have 6–12 active quests open at once (8 bears + Event/Spirit/Onett/Dapper/Sticker quests). The BSS Quest Panel only displays ~2–3 quests at a time; target bear quests sit below the scroll fold, and multi-objective quests (4–8 sub-lines) can be partially clipped at the top or bottom of the scroll viewport. Reading only the top visible frame misses quests or truncates half an objective.
2. **Quest completion detection ambiguity:** Reading raw text without checking progress bar fill or `Complete!` / `Ready to turn in` badges leads to misreads (e.g., `49,999 / 50,000` OCR'd as complete, or a completed sub-objective misread as whole-quest completion).
3. **NPC navigation & `[E]` prompt failures:** Bears sit on elevated ramps/platforms (Mother Bear, Polar Bear, Science Bear, Bucko Bee on Blue HQ 2nd floor, Riley Bee on Red HQ roof). Minor speed drift makes the avatar fall off ramps. Once at the NPC, bees/Cub Buddy/other players can shift or obscure the `[E]` prompt, and multi-page bear dialogs require repeated click/advance steps until the dialog box actually disappears—if the macro sends a fixed number of clicks (e.g., 3 clicks) for a 5-page storyline dialog, the dialog stays open and swallows subsequent inputs.

**How to avoid:**
- Implement a **Deterministic Scroll-and-Stitch Quest Scanner**: open the Quest tab, scroll cleanly to top, capture overlapping scroll steps using mouse wheel/scrollbar increments until bottom is detected (frame-diff stops changing), deduplicate overlapping quest headers, and parse each bear's full unclipped objective block.
- Parse both **progress text** (`X / Y`) and **visual completion state** (green progress bar / `Complete!` marker) for every sub-objective; only trigger NPC turn-in when *every* sub-objective on the bear's card is verified complete.
- Implement **closed-loop NPC dialog handling**: walk to NPC → verify `[E]` prompt (with small micro-reposition wiggle if not seen) → press `E` → loop clicking/advancing dialog **until the dialog UI frame disappears** (bounded by a max-page safety timeout of ~25 pages), never a hardcoded click count.
- After turn-in, re-scan the quest log to confirm the old quest disappeared and/or the new quest appeared (verifying claim succeeded).

**Warning signs:**
- Quest engine works in dev when only 1–2 quests are active, then fails on real player accounts with 8+ quests.
- Bear dialog stays open on screen after visiting Black Bear or Science Bear (whose storyline dialogs have 6–15+ pages!).
- Macro claims a quest is finished while one sub-objective at the bottom of the card is still at 0%.

**Phase to address:**
Phase 3 (Quest Scanner, OCR Parser & NPC Dialog State Machine).

---

### Pitfall 8: Auto-Reconnect Loops, Protocol Hijacking & Silent Roblox Client Updates

**What goes wrong:**
Overnight runs die 2 hours in after a routine Roblox server disconnect (Error 277/279/267 or 20-minute idle kick) or Roblox Wednesday client update. Instead of rejoining cleanly, the macro either launches the broken Microsoft Store Roblox app, opens 40 browser tabs, gets stuck on a "Configuring Roblox..." update dialog, joins a public server instead of the user's private server, or loops infinitely on a dead/kicked private server link.

**Why it happens:**
- Windows often associates `roblox://` deep links with the Microsoft Store UWP app if it was ever installed, causing deep-link reconnects to spawn the wrong client with incompatible window handles and scaling.
- Users paste share links (`roblox.com/share?code=...`) instead of resolved `?privateServerLinkCode=...` URLs, which fail in direct `roblox://placeId=1537690962&linkCode=...` protocol launches.
- Roblox auto-updates on launch with a progress splash window (`Configuring Roblox...`) that takes 15–90 seconds; macros with tight launch timeouts kill the updater mid-patch and corrupt the client!
- Error 267 (kicked from private server) or Error 279 (expired private server) causes infinite tight reconnect loops if there is no exponential backoff or fallback policy.

**How to avoid:**
- Detect whether the standard Win32 Roblox player (`RobloxPlayerBeta.exe`) is installed vs the Microsoft Store UWP app, and validate protocol association up front in diagnostics.
- Parse and normalize all common Roblox private server URL formats (including resolving or warning on `/share?code=` links vs `?privateServerLinkCode=`) during settings validation—not at 3 AM during a disconnect.
- Build reconnect as an explicit **state machine** with generous update tolerance:
  `DETECT_DISCONNECT` (Error modal OCR/template OR missing `RobloxPlayerBeta.exe` process OR frozen frame watchdog) → `CLEAN_TERMINATE` → `LAUNCH_WITH_BACKOFF` (wait up to 120s if `RobloxPlayerLauncher.exe` / updater is active!) → `WAIT_BSS_LOADED` (detect in-game HUD/loading screen cleared) → `CLAIM_HIVE` → `RESUME_LOOP`.
- Track consecutive reconnect failures with exponential backoff and optional fallback (e.g., after 3 consecutive Error 267/279 on a private server, pause or fall back to public server per user preference rather than hammering Roblox).

**Warning signs:**
- Reconnect test works when killing Roblox manually, but fails when testing an actual disconnect popup (Error 277 modal stays open while process is still alive!).
- Reconnect opens a browser tab that shows a "Launch Roblox?" browser confirmation prompt that never gets clicked.
- Macro kills Roblox mid-update every Wednesday afternoon.

**Phase to address:**
Phase 4 (Overnight Reliability & Auto-Reconnect State Machine).

---

### Pitfall 9: Windows Defender / SmartScreen False Positives & Anti-Cheat Boundary Violations

**What goes wrong:**
1. **Distribution blocker:** Non-technical BSS players download the `.exe` from GitHub Releases and Windows Defender immediately quarantines it as `Trojan:Win32/Wacatac.H!ml`, or SmartScreen blocks execution with a scary blue warning—killing public adoption.
2. **Account ban disaster:** Attempting to "improve" input reliability by bundling the **Interception kernel driver (`interception.sys`)**, reading Roblox process memory (`ReadProcessMemory`), injecting DLLs, or hooking Roblox APIs triggers Roblox's **Hyperion (Byfron)** anti-tamper system, causing client crashes or account/HWID bans.

**Why it happens:**
- **Defender heuristics:** Combining a `--onefile` PyInstaller packer (which unpacks binaries into `%TEMP%\_MEI*` using a widely abused bootloader hash) with unsigned executables importing `SendInput` and `SetWindowsHookEx` (used by keyloggers) maximizes antivirus heuristic scores.
- **Anti-cheat boundary:** Hyperion inspects loaded kernel drivers (blacklisting unsigned/known filter drivers like Interception), process handle access (`OpenProcess` with `PROCESS_VM_READ`), and code integrity. Pure external screen capture + standard Windows `SendInput` is the established community boundary used by Natro/Revolution/Fuzzy—crossing into kernel input drivers or memory reading permanently destroys user trust and safety.

**How to avoid:**
- **Strict external-only compliance invariant:** Zero `OpenProcess` memory access, zero DLL injection, zero kernel drivers (`interception.sys`, custom `.sys` drivers), and zero Roblox client file modification. Enforce this as an architectural rule and CI check (no forbidden Win32 imports).
- **Avoid `SetWindowsHookEx` for global hotkeys:** Use standard Win32 **`RegisterHotKey`** instead of low-level keyboard hooks (`WH_KEYBOARD_LL`)! `RegisterHotKey` does not intercept keystrokes globally (doesn't look like a keylogger to Defender) and cleanly reports hotkey collisions.
- **Package smartly for Defender reputation:**
  - Never ship a PyInstaller `--onefile` bundle. Use either a compiled native binary (e.g., Rust/Tauri, C#/.NET, Go) or a `--onedir` app packaged inside a standard installer (NSIS / Inno Setup / WiX MSI).
  - Submit every public release binary to Microsoft's **WDSI False Positive Submission portal** (or pursue free open-source code signing via **SignPath.io** once the repo is public).
  - Publish SHA-256 checksums and reproducible GitHub Actions builds so community members can verify binaries.

**Warning signs:**
- VirusTotal lights up with 5–15/70 heuristic detections on early release builds (especially `Wacatac` or `Gen:Variant`).
- Any PR or dependency pulls in `pynput` (uses `SetWindowsHookEx`!), `keyboard` (uses `SetWindowsHookEx`!), `interception`, or `pymem`.

**Phase to address:**
Phase 1 (Architecture & Hotkey Choice — use `RegisterHotKey`, ban hooks/memory libs) and Phase 5 (Standalone Packaging, Installer & Release Pipeline).

---

### Pitfall 10: The Over-Testing vs. Under-Testing Trap in Offline Macro Verification

**What goes wrong:**
Because live Roblox testing is batched to milestone checkpoints, teams fall into one of two opposite traps:
- **Over-testing (brittle pixel assertions):** Unit tests assert exact RGB values at hardcoded `(x, y)` coordinates on a single 1080p daytime screenshot, or mock every vision call to return canned booleans. CI is 100% green while minor lighting, DPI, or UI changes shatter the real macro—and every tiny tuning tweak breaks dozens of brittle tests.
- **Under-testing (mocking away real Windows/physics boundaries):** Everything above `IInputDriver` and `IScreenCapture` is tested, leaving Win32 `SendInput` scan-code flags, `ClientToScreen` DPI scaling math, `WGC` frame capture, `RegisterHotKey` collisions, and real movespeed drift completely untested until late milestone UAT—where 5 interacting bugs explode simultaneously.

**Why it happens:**
External game automation has two distinct failure planes: (1) **deterministic software logic** (state machines, quest objective parsers, cooldown timers, recovery escalation, UI bindings), and (2) **noisy physical/OS interfaces** (Win32 APIs, Direct3D capture, OCR variance, Roblox 3D physics drift). Treating both planes with the same testing style fails.

**How to avoid:**
- **Fixture library with real environmental diversity:** Collect a versioned offline BSS screenshot fixture suite spanning:
  - Multiple resolutions & DPI scales (1080p@100%, 1080p@125%, 1440p@150%, 1366×768@100%, windowed vs borderless fullscreen).
  - Day vs night lighting, Bear Morph tint, balloon-at-hive, open chat/leaderboard, and full scrolled quest logs (8+ quests).
  - Run automated **synthetic perturbation tests** (brightness/contrast shifts ±20%, minor Gaussian noise, 2–4px jitter, simulated notification banner overlays) against vision/OCR detectors to prove resilience rather than overfitting to one pristine PNG.
- **Dry-run 2D/timing physics simulator:** Build a headless dry-run simulator that consumes the macro's real input stream (`key_down`/`key_up`/`sleep`) and simulates avatar `(x, y)` position under randomized **Haste (1×–10×), FPS jitter, and focus-loss fault injection**, asserting that:
  - Every `KEY_DOWN` has a matching `KEY_UP` on Stop/Pause/Crash (zero stuck keys).
  - Movespeed correction keeps simulated field paths within bounds across Haste spikes.
  - Recovery state machines exit infinite loops within bounded retries.
- **Dedicated Windows OS smoke tests (no Roblox needed):** Run automated Win32 integration tests against a lightweight local test window (mock HWND) to verify real `GetClientRect`/`ClientToScreen` math, `RegisterHotKey` registration/collision handling, WGC frame capture, and `GetForegroundWindow` focus guards on Windows.
- **Structured Milestone Live-Roblox Checkpoints:** Maintain a short, repeatable live-Roblox verification checklist (scan-code WASD/camera check, hive claim with balloon, 15-min drift check, Error 277 reconnect check, 1 bear quest turn-in) executed at milestone gates.

**Warning signs:**
- Vision tests fail whenever a template threshold is adjusted by 0.02, yet miss a 125% DPI offset bug.
- Zero tests inject focus-loss, crash-mid-keypress, or unknown-quest-text faults.
- Live milestone tests uncover basic Win32 API bugs (wrong struct padding in `INPUT`, missing `KEYEVENTF_SCANCODE`) that should have been caught in Phase 1.

**Phase to address:**
Phase 1 (Test Harness, Dry-Run Simulator & Fixture Architecture) and continuous enforcement across Phases 2–5.

---

## Technical Debt Patterns

Shortcuts that seem reasonable early on but create crippling maintenance burdens in BSS macros.

| Shortcut | Immediate Benefit | Long-term Cost | When Acceptable |
|----------|-------------------|----------------|-----------------|
| Hardcoding 1920×1080 @ 100% DPI pixel coordinates | Gets first prototype working in an hour | Breaks for >60% of laptop users (125%/150% scaling) and requires rewriting every detector later | **Never** — anchor to client area & UI landmarks from Day 1 |
| Using `pynput` / `keyboard` / `SetWindowsHookEx` for hotkeys & input | 3 lines of Python vs Win32 APIs | Triggers Windows Defender keylogger heuristics (`Wacatac`) and misses scan-code flags in Roblox | **Never** — use `RegisterHotKey` + scan-code `SendInput` |
| Bundling `--onefile` PyInstaller `.exe` | Single file to upload to GitHub Releases | Guaranteed Windows Defender false positives + slow cold startup (`_MEI*` temp unpack) | **Never** for public releases — use native build or `--onedir` + installer |
| Writing hardcoded per-bear imperative scripts (`do_black_bear()`, `do_polar_bear()`) | Fast to get Bear #1 working | 8× duplicated path/OCR/dialog code; impossible to maintain or add v2 bears (Spirit/Onett/Dapper) | **Never** — build a data-driven Quest Engine with declarative bear/objective definitions |
| Hardcoding fixed sleep/click counts for NPC dialogs (`click 4 times`) | Avoids writing a dialog-box detector | Leaves dialogs open on 10-page storyline quests (Black/Science Bear), breaking all subsequent movement | **Never** — always loop until dialog frame closes with a max-step cap |
| Relying on `time.sleep()` for long uninterruptible movements | Trivial implementation | Pause/Stop hotkeys feel laggy (wait 2–5 seconds to stop) and leave keys stuck during shutdown | **Never** — slice holds into interruptible ticks (e.g., 10–25ms) checking stop/focus state |
| Using exact RGB color matching for pollen bar / hive / mobs | Fast to code on one machine | Breaks at BSS night, under Bear Morph, Windows Night Light, HDR, or GPU sharpening | **Only** for temporary debug spikes; replace with HSV/structural matching before merge |
| Requiring Supreme Saturator for Field Drift Compensation | Copies Natro's easiest drift trick | Early/mid-game players (a huge portion of Black/Mother/Science/Panda Bear users!) drift endlessly | Only as an *optional* endgame enhancer alongside wall/corner alignment |

---

## Integration Gotchas

Common mistakes when integrating with Roblox, Windows Win32 APIs, and BSS game mechanics.

| Integration | Common Mistake | Correct Approach |
|-------------|----------------|------------------|
| **Roblox Win32 Input (`SendInput`)** | Sending Virtual Key (`wVk`) only, or using `MOUSEEVENTF_ABSOLUTE` for camera rotation | Send hardware scan codes (`KEYEVENTF_SCANCODE`) for keys; use `,`/`.` camera snap keys or relative `MOUSEEVENTF_MOVE` for camera; verify `sizeof(INPUT)` struct alignment on 64-bit Windows |
| **Windows Global Hotkeys** | Using `SetWindowsHookEx(WH_KEYBOARD_LL)` or ignoring `RegisterHotKey` failure | Use `RegisterHotKey`, handle `ERROR_HOTKEY_ALREADY_REGISTERED` gracefully (Discord/GeForce/OBS conflicts), and let users rebind Start/Pause/Stop in UI |
| **Windows Focus (`SetForegroundWindow`)** | Calling `SetForegroundWindow` blindly and assuming Roblox is now active | Always check `GetForegroundWindow() == robloxHwnd` before sending input; never send blind keys when focus fails; guide users on Focus Assist / disabling overlays |
| **Windows Screen Capture** | Using GDI `BitBlt` or `PrintWindow` on Direct3D Roblox, or running capture on iGPU while Roblox uses dGPU | Use **Windows.Graphics.Capture (WGC)** per-HWND capture; handle minimized/occluded window states cleanly instead of feeding black frames into vision |
| **Windows DPI & Multi-Monitor** | Mixing logical & physical pixels or forgetting `MOUSEEVENTF_VIRTUALDESK` | Set `DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2`; convert all coordinates through Roblox `GetClientRect` + `ClientToScreen`; normalize clicks over `SM_X/Y/CX/CYVIRTUALSCREEN` |
| **Roblox Protocol & Private Servers** | Assuming `roblox://` launches the Win32 web client and accepting unparsed share URLs | Detect Microsoft Store UWP vs Win32 web client; validate/normalize `?privateServerLinkCode=` URLs; wait patiently if `RobloxPlayerLauncher.exe` is updating Roblox |
| **Windows Built-in OCR (`Windows.Media.Ocr`)** | Assuming English OCR pack is installed on every Windows PC | Bundle an offline self-contained OCR engine (e.g., RapidOCR/ONNX or bundled Tesseract) so Tiny10/Tiny11 and non-English Windows users work out of the box |
| **Roblox Topbar & BSS Updates** | Scattering raw screen coordinates across 30 source files | Anchor detections to detected HUD landmarks and store templates/offsets in versioned external data/asset definitions |

---

## Performance Traps

Patterns that look fine during 2-minute dev tests but degrade or crash during 8–12 hour unattended overnight runs.

| Trap | Symptoms | Prevention | When It Breaks |
|------|----------|------------|----------------|
| **Unthrottled full-frame screen capture + OCR loop** | CPU pegs at 60–100%, Roblox FPS drops below 20, causing severe movement timing drift | Capture on-demand or at capped cadence (e.g., 5–10 FPS for active state checks, 1–2 FPS for HUD monitors); run OCR **only** on cropped ROIs when explicitly needed (quest scan, disconnect check) | Immediately on mid/low-spec laptops (target user base!) |
| **Leaking GDI/DXGI/WGC handles (`HDC`, `HBITMAP`, D3D textures)** | RAM/GDI object count climbs steadily until capture fails or app crashes with `OutOfMemory` / GDI handle limit (10,000) | Enforce RAII wrappers around all Win32/COM/D3D capture handles; run a 10,000-capture soak test in CI asserting flat memory and handle counts | 2–6 hours into an overnight session |
| **Running full-frame multi-scale template matching every tick** | 200–500ms frame latency makes gather patterns overshoot field boundaries and miss `[E]` prompts | Restrict every matcher to a tight client-relative ROI; cache static UI anchor positions per window-resize event rather than re-searching the whole screen every tick | Any 1440p or 4K display |
| **Unbounded in-memory log / screenshot ring buffers in UI** | Desktop UI freezes, slows to a crawl, or crashes overnight after tens of thousands of log lines | Cap live UI log view (e.g., ring buffer of 500–1,000 lines), stream full logs to rotating disk files (max size + count), and auto-prune debug screenshots | 4–8 hours of continuous overnight farming |
| **Heavy optional AI/CV models loaded eagerly at startup** | High RAM/VRAM usage and slow launch even when users only want lightweight core farming | Enforce strict lazy-loading behind the module/plugin seam so v1 lightweight mode never imports or allocates heavy ML runtimes | Modest PCs (8GB RAM / integrated GPU) |

---

## Security Mistakes

Domain-specific safety, anti-cheat, and user-trust mistakes specific to Roblox macros.

| Mistake | Risk | Prevention |
|---------|------|------------|
| **Reading Roblox memory, injecting DLLs, or bundling Interception driver (`interception.sys`)** | **CRITICAL:** Triggers Roblox Hyperion (Byfron) anti-cheat → client crashes, account bans, or HWID bans | Enforce 100% external boundary (screen capture + standard user-mode `SendInput` only). Ban kernel drivers, `ReadProcessMemory`, and hooking libraries at architecture & CI review |
| **Automating destructive inventory/hive actions (Royal Jelly, Star Treat, crafting fruits) without ironclad guards** | **HIGH:** Destroys months of player progress (overwriting a Mythic/Gifted bee or burning Star Treats/Extracts) | Never automate Royal Jelly/Egg/Star Treat usage. Classify Mother Bear/Science Bear item-use quests as `MANUAL_REQUIRED` (or strictly gated opt-in for plain basic Treats only with explicit confirmation) |
| **Unvalidated private server links / URL execution via shell (`shell=True`)** | **HIGH:** Command injection if a user pastes a malicious "private server link" copied from Discord/YouTube | Strictly parse and allow-list URLs (`https://www.roblox.com/...` or `roblox://placeId=...` with regex-validated numeric `placeId` and alphanumeric `linkCode`); invoke via safe `ShellExecuteW` without shell string interpolation |
| **Running the entire macro elevated (`requireAdministrator`) unnecessarily** | **MEDIUM:** Increases attack surface, triggers UAC annoyance, and breaks drag-and-drop / non-elevated IPC | Run at standard user privilege (`asInvoker`) by default; only advise elevation if the user explicitly runs Roblox elevated (UIPI mismatch) |
| **Shipping opaque unsigned binaries without checksums or reproducible builds** | **MEDIUM:** Community distrust ("is this a Roblox cookie logger / stealer?") — huge concern in BSS macro communities | Build via transparent public GitHub Actions, publish SHA-256 hashes, keep telemetry/network calls strictly zero (except user-configured Roblox launch), and submit builds to Microsoft WDSI / SignPath.io |

---

## UX Pitfalls

Common user-experience failures that drive non-technical BSS players away from existing macros.

| Pitfall | User Impact | Better Approach |
|---------|-------------|-----------------|
| **Forcing users to change Windows Display Scaling to 100%** | Makes everything on a 1080p/1440p/4K laptop tiny and unreadable; #1 setup complaint with Natro/Revolution/Fuzzy | Support 100%, 125%, 150%, 175% DPI natively via Per-Monitor V2 + client-area anchoring so users never touch Windows Display Settings |
| **Silent infinite reset loops with cryptic logs** | User wakes up to 0 honey gained and 400 character resets with no idea why | Surface clear human-readable diagnostics + last-failure reason/thumbnail ("Hive slot 3 occluded by balloon — switched to fallback", "Roblox camera not in Classic mode") |
| **Unexplained base movespeed calibration** | Users enter buffed speed (with Haste/Oil active) and suffer constant wall-walking | Provide an inline guided calibration helper (explaining "stand at hive with zero buffs") or auto-read movespeed, and warn immediately if drift anomalies occur |
| **Silent quest deadlocks on non-automatable objectives** | User enables Mother Bear or Science Bear and macro sits idle all night on "Discover 15 Bee Types" | Clearly badge each active bear's status (`Active`, `Cooldown 42m`, `Paused — Manual Step Needed: Feed 50 Treats`) and automatically keep farming/doing other bears |
| **No instant, unmistakable Emergency Stop** | User panics while macro grabs their mouse and struggles to regain control of PC | Bind an always-active `RegisterHotKey` Stop hotkey (e.g., `F3` / customizable) that releases all keys within <50ms, plus a tray/overlay status pill showing active state & hotkey |
| **Exposing 80 raw timing/pattern knobs on the main screen** | Overwhelms non-technical players (Natro's dated tab-maze problem) | Provide sensible safe defaults + simple high-level toggles (Field, 8 Bear toggles, Reconnect link) with advanced pattern/timing controls tucked cleanly under an Advanced panel |

---

## "Looks Done But Isn't" Checklist

Verification gates that separate a fragile demo from an overnight-reliable public BSS macro.

- [ ] **Windows Input Driver:** Often only tested with Notepad or Roblox menus — verify hardware scan codes (`KEYEVENTF_SCANCODE`) move the avatar in 3D Roblox, `,`/`.` snaps camera reliably, and killing/pausing mid-stride leaves **zero** stuck keys.
- [ ] **DPI & Resolution Support:** Often only tested at 1920×1080 @ 100% — verify vision & clicks work identically at **125% and 150% Windows DPI**, windowed vs borderless fullscreen, and on a secondary monitor with negative X coordinates.
- [ ] **Screen Capture Backend:** Often tested with `BitBlt` on one desktop GPU — verify **Windows.Graphics.Capture (WGC)** captures live Direct3D Roblox without black frames and handles minimized/occluded windows without crashing.
- [ ] **Hive Claim & Conversion:** Often tested with an empty hive and no buffs — verify hive detection succeeds when a **Buoyant Bee balloon** is hovering over the hive, when bees/Cub Buddy crowd the pad, and does not reset before conversion finishes.
- [ ] **Field Gathering & Drift:** Often tested for 60 seconds with steady speed — verify 15+ minutes of gathering under **fluctuating Haste (1×–10×) and Bear Morph**, both *with* and *without* Supreme Saturator.
- [ ] **HUD Hygiene & Night Lighting:** Often tested in bright daytime with clean HUD — verify bag-full and hive detectors work during **BSS Night**, with **open chat/leaderboard** (auto-closed or avoided), and during server announcement banners.
- [ ] **8-Bear Quest Engine:** Often tested with 1–2 active quests — verify **scrolled quest log** with 8+ quests open, multi-page storyline dialogs (6+ pages), Brown Bear 1-hour cooldown, Bucko/Riley missing-Translator detection, and safe `MANUAL_REQUIRED` quarantine for Mother/Science/Panda non-automatable steps.
- [ ] **Auto-Reconnect:** Often tested only by killing Roblox — verify recovery from in-game **Error 277/279/267 modal** (process still alive!), private server URL normalization, and slow Roblox auto-update splash screen.
- [ ] **Standalone Packaging:** Often tested only via `python main.py` / dev build — verify clean install & run on a fresh Windows VM with **no Python/dev tools**, **Windows Defender enabled**, and **non-English Windows locale** (bundled OCR works).

---

## Recovery Strategies

When pitfalls still happen in the field during overnight sessions, how the system recovers safely.

| Pitfall | Recovery Cost | Recovery Steps |
|---------|---------------|----------------|
| **Stuck key after unexpected pause/error** | LOW | Trigger `release_all_inputs()` ledger sweep on every state transition and unhandled exception; if user manually hits Stop, send explicit `KEYUP` for `W/A/S/D/Space/Shift/E` + mouse buttons |
| **Avatar drifted off field or stuck on geometry** | LOW | Detect via inactive-pollen watchdog or missed landmark → stop movement → character reset (`Esc → R → Enter`) → verify respawn at hive → re-orient and resume |
| **Balloon / player occluding hive pad** | LOW | Micro-reposition wiggle around hive slot + check `[E]` prompt; if still unreadable after 3 attempts, reset character to respawn cleanly on own hive pad |
| **Focus stolen by Windows notification / popup** | LOW | Immediately release all held keys, pause inputs, wait briefly (e.g., 3s) or attempt controlled focus restore; if foreground cannot be verified after N attempts, pause cleanly and log alert instead of leaking keys |
| **Roblox UI / BSS quest text update breaks a detector** | MEDIUM | Quarantine affected bear/module with clear user notification (don't crash core loop); ship hotfix updating externalized template/regex asset JSON without requiring full engine rewrite |
| **Private server dead / Error 267 kick loop** | LOW | Exponential backoff (15s → 30s → 60s → 5m); after 3 consecutive Error 267/279 failures on private server, either fall back to public server (if opted in) or pause cleanly to avoid account/rate-limit spam |
| **Windows Defender flags a new release `.exe`** | MEDIUM | Maintain clean reproducible GitHub Actions builds, submit build hash immediately to Microsoft WDSI false-positive portal (typically cleared in 24–48h), and enroll public repo in SignPath.io code signing |

---

## Pitfall-to-Phase Mapping

How roadmap phases should prevent and verify each critical pitfall.

| Pitfall | Prevention Phase | Verification |
|---------|------------------|--------------|
| #1 Roblox scan codes, camera & mouse acceleration | Phase 1: Windows Input & Window Abstraction | Automated Win32 struct/flag unit tests + Milestone 1 live Roblox 3D movement & `,`/`.` camera snap test |
| #2 Stuck keys & focus-loss input leakage | Phase 1: Input Driver + Phase 4: Hotkeys & Reliability | Dry-run fault-injection tests (crash/pause/focus-loss mid-stride assert 0 held keys) + mock-HWND focus-loss test |
| #3 DPI scaling (125%/150%), multi-monitor & WGC black screens | Phase 1: Capture & Coordinate Normalization | Fixture tests across 100%/125%/150% DPI & negative-X multi-monitor math + WGC live Roblox capture check |
| #4 Movespeed variance (Haste/Bear Morph) & non-Saturator drift | Phase 2: Core Loop & Movespeed/Drift Engine | Headless 2D simulator with randomized Haste 1×–10× + Milestone live 15-min gather check (with & without Saturator) |
| #5 Night lighting, balloons, HUD overlaps & OCR packs | Phase 1–2: Anchored Vision + Bundled OCR | Offline fixture suite (day/night, balloon-at-hive, chat/leaderboard open, synthetic ±20% brightness perturbation) |
| #6 8-Bear deadlocks & destructive treat/RJ/boss traps | Phase 3: Modular Quest Engine | Unit tests covering all 8 bears' objective taxonomy, Translator-missing handling, Brown Bear 1hr cooldown, and zero destructive actions |
| #7 Quest log scrolling, multi-objective clipping & multi-page dialogs | Phase 3: Quest Scanner & NPC Dialog State Machine | Fixture tests on stitched multi-scroll quest logs (8+ quests) + state-machine tests for 1-page to 15-page dialogs |
| #8 Auto-reconnect loops, UWP client & Roblox update modal | Phase 4: Overnight Reliability & Auto-Reconnect | State-machine tests for Error 277/279/267, URL parser tests, updater-wait timeout test + Milestone live disconnect test |
| #9 Defender false positives & Hyperion anti-cheat compliance | Phase 1 (`RegisterHotKey`, no hooks) + Phase 5 (Packaging) | CI import audit (zero memory/hook/driver deps) + clean Windows VM test with Defender active + VirusTotal check |
| #10 Over-testing vs under-testing trap | Phase 1 (Test Architecture) & ongoing across Phases 2–5 | Combined pyramid: perturbation-tested vision fixtures + physics dry-run simulator + Win32 mock-HWND tests + batched live Roblox checkpoints |

---

## Sources

- **Natro Macro GitHub Issues & Community Troubleshooting** (`github.com/NatroTeam/NatroMacro/issues`, `natromacro.com`, Answer Overflow Discord archives) — documented real-world failures including "Unable to detect in-game GUI offset!", 100% DPI requirement, Buoyant Bee balloon hive-detection loops, movespeed/Haste overshoot, Supreme Saturator limitation for Field Drift Compensation, Microsoft Store UWP Roblox reconnect bugs, private server `?privateServerLinkCode=` formatting, Roblox Error 267/277/279 handling, quest OCR breakage on BSS petal/bloom updates, and `RegisterHotKey` conflicts. *(Confidence: HIGH — primary community issue corpus)*
- **Revolution Macro & Fuzzy Macro Troubleshooting Guides** (`revolutionmacro.com`, community Reddit/YouTube reports) — corroborating 100% DPI scaling failure mode, unbuffed movespeed calibration errors, oversized avatar hitbox/reset loops, and inactive-honey/backpack misreads. *(Confidence: HIGH — cross-verified across 3 competing BSS macros)*
- **Microsoft Win32 & Graphics Documentation** (`SendInput` / `KEYEVENTF_SCANCODE` / `MOUSEEVENTF_VIRTUALDESK`, `DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2`, `SetForegroundWindow` Foreground Lock Timeout, `Windows.Graphics.Capture` vs GDI `BitBlt`/DXGI Desktop Duplication on hardware-accelerated swap chains, Microsoft WDSI False Positive Submission portal). *(Confidence: HIGH — authoritative OS documentation)*
- **Bee Swarm Simulator Wiki & Quest Reference** (`bee-swarm-simulator.fandom.com`, `bssmeta.org`) — exact mechanics for all 8 v1 bears: Mother Bear treat/leveling focus, Science Bear bee-type discovery/badges/goo/field boosters/Translators gating Bucko & Riley, Panda Bear combat & Ant Challenge/bosses, Black Bear finite storyline → repeatable transition, Brown Bear 1-hour cooldown & scaling fields, Polar Bear infinite Polar Power quests. *(Confidence: HIGH — official community wiki)*
- **Windows Defender & Packaging Ecosystem Reports** (PyInstaller `--onefile` `_MEI*` bootloader false positives, `SetWindowsHookEx` + `SendInput` heuristic scoring, SignPath.io open-source code signing, Roblox Hyperion/Byfron kernel driver & Interception blacklist risks). *(Confidence: HIGH — cross-verified across Windows dev & security discussions)*

---
*Pitfalls research for: Windows Desktop Bee Swarm Simulator Macro*
*Researched: 2026-12-30*
