# Stack Research

**Domain:** Standalone Windows Desktop Game Macro (Roblox *Bee Swarm Simulator*)
**Researched:** 2026-12-30
**Confidence:** HIGH (versions & packaging verified against live registries/official docs; MEDIUM on empirical BSS font OCR accuracy & Optimus laptop DXGI edge cases, which require Phase-level fixture/hardware validation)

## Executive Recommendation

**Recommendation: Tauri v2 (`2.13.1`) + Rust (`1.101.0`, Edition 2024) Backend + React (`19.3.1`) / TypeScript (`7.1.2`) / Tailwind CSS v4 (`4.3.5`) / shadcn/ui Frontend.**

For a public, open-source *Bee Swarm Simulator* macro rivaling Natro Macro (AutoHotkey), Revolution Macro (Python), and Fuzzy Macro (Python), **Tauri v2 + Rust + React/TS** is the clear technical winner across all five project constraints:

1. **Zero-setup, low-AV-friction Windows distribution:** Reuses Windows 10/11's built-in WebView2 to produce a **~18–22 MB NSIS `.exe` installer** (even including ~12.2 MB of bundled pure-Rust OCR neural models) and **~30–60 MB idle RAM** overnight alongside Roblox — avoiding both Python/PyInstaller's notorious Windows Defender false-positive heuristics + 150–300 MB bundles and Electron's 200–400 MB idle RAM footprint.
2. **Modern, approachable desktop UI:** React 19 + Tailwind CSS v4 + shadcn/ui delivers Discord/Linear-grade dark UI, live status dashboards, quest trackers, and log viewers with fast Vite HMR and zero XAML/Qt styling friction.
3. **100% external, deterministic Windows automation:** Microsoft's official `windows` crate (`0.101.0`) gives direct, type-safe access to Win32 `SendInput` with explicit hardware scan codes (`KEYEVENTF_SCANCODE` / `KEYEVENTF_EXTENDEDKEY`), Per-Monitor DPI v2 coordinates, `timeBeginPeriod(1)` + `spin_sleep` sub-millisecond walk-pattern timing with **zero garbage-collection pauses**, and borderless DXGI Desktop Duplication capture via `xcap` (`0.11.0`).
4. **First-class offline automated testing:** Separating pure logic into a `bss-core` Cargo crate behind traits (`ScreenCapturer`, `InputDriver`, `OcrEngine`, `WindowManager`, `Clock`) and using pure-Rust `ocrs` (`0.14.0`) + `imageproc` (`0.27.0`) allows `cargo test` to execute the **real** OCR, template-matching, 8-bear quest parser, and core-loop state machines against recorded PNG screenshots and a dry-run input simulator in milliseconds — on Windows *or* headless Linux CI without Roblox running. Frontend views test offline in milliseconds via Vitest (`5.1.2`) + `@tauri-apps/api/mocks`.
5. **Zero-bloat v2 AI extensibility:** An opt-in `VisionDetector` trait backed by `ort` (`2.0.0-rc.15`) with `features = ["load-dynamic"]` lets v2 dynamically download `onnxruntime.dll` (DirectML GPU acceleration across AMD/Intel/NVIDIA) and YOLO models only for users who enable AI token chasing — adding **0 MB** to lightweight v1.

### Candidate Stack Comparison Matrix

| Criterion | **Tauri v2 + Rust + React/TS (Recommended)** | C# / .NET 9–10 + Avalonia 12 | Python + PySide6 6.12 | Electron 45 + Native Addon |
| :--- | :--- | :--- | :--- | :--- |
| **Windows Installer Size** | **~18–22 MB** (NSIS + ~12.2 MB `ocrs` models) | ~22–30 MB (NativeAOT compressed + OCR) | 150–300+ MB (Qt + OpenCV + Python) | 150–250+ MB (Bundled Chromium) |
| **Idle RAM (Overnight w/ Roblox)** | **~30–60 MB** (shared WebView2) | ~50–90 MB | ~120–250 MB | ~200–400 MB |
| **AV / Defender False Positives** | **Low** (native MSVC binary + NSIS) | Low (native AOT binary) | **High** (PyInstaller bootloader heuristics) | Low–Medium |
| **Modern UI Quality & Velocity** | **Best** (React 19 + Tailwind v4 + shadcn/ui) | Good (AXAML; steeper styling boilerplate) | Good (Qt QSS; dated defaults) | Best (React/Tailwind) |
| **Win32 `SendInput` & DXGI Control** | **Direct** (`windows` crate, zero GC jitter) | Direct (`CsWin32`, minimal GC jitter) | Indirect (`ctypes`/C extensions, GIL jitter) | Indirect (fragile N-API / sidecar IPC) |
| **Offline Fixture & UI Testing** | **Excellent** (`cargo test` + `insta` + Vitest mocks) | Very Good (xUnit + `Avalonia.Headless`) | Good (`pytest` + `pytest-qt`) | Good (Vitest + Playwright) |
| **Built-in GitHub Auto-Updater** | **Built-in** (`tauri-plugin-updater` + `tauri-action`) | Third-party (Velopack) | Manual / custom updater | Built-in (`electron-updater`) |
| **Optional v2 Local AI (ONNX)** | **Dynamic** (`ort` `load-dynamic` + DirectML) | Good (`Microsoft.ML.OnnxRuntime`) | Easy in dev, huge packaging bloat | Requires native addon or Python sidecar |

---

## Recommended Stack

### Core Technologies

| Technology | Version | Purpose | Why Recommended | Confidence |
| :--- | :--- | :--- | :--- | :--- |
| **Rust (Edition 2024)** | `1.101.0` | Core engine, vision/OCR, Win32 automation, state machines | Compiles to a single fast native MSVC binary with zero GC pauses for precision BSS walk-pattern timing, strict type safety for 8-bear quest state machines, and fast offline `cargo test` execution. | HIGH |
| **Tauri v2 (`tauri`)** | `2.13.1` | Desktop application shell, IPC bridge, NSIS packaging | Uses Windows 10/11's built-in WebView2 instead of shipping Chromium; includes official plugins for global hotkeys, single-instance locking, structured logging, and signed GitHub Releases auto-updates. | HIGH |
| **React** | `19.3.1` | Desktop GUI component framework | Dominant ecosystem for dense, responsive dashboards (quest progress cards, live status/log stream, profile/pattern editors) with ref-as-prop simplification in React 19. | HIGH |
| **TypeScript** | `7.1.2` | Strictly typed frontend logic & IPC contracts | Catches UI/config schema mismatches at compile time when paired with Rust-generated DTO types (`ts-rs`). | HIGH |
| **Vite** | `8.4.6` | Frontend bundler & dev server | Near-instant HMR during UI iteration and clean integration with `@tailwindcss/vite` and Vitest. | HIGH |
| **Tailwind CSS v4** | `4.3.5` | Utility-first styling (`@tailwindcss/vite`) | CSS-first `@theme` configuration with OKLCH tokens; makes modern dark-mode desktop macro UI trivial to maintain consistently. | HIGH |
| **shadcn/ui** | CLI `@latest` | Accessible UI component primitives (Base UI default / optional Radix) | Copy-owned components (tabs, switches, comboboxes, number fields, dialogs, scroll areas) styled for Tailwind v4 + React 19 with zero heavyweight UI kit lock-in. | HIGH |
| **Microsoft `windows` crate** | `0.101.0` | Official Win32 & WinRT Rust bindings (`SendInput`, DPI, window mgmt, timers, BitBlt fallback) | Microsoft-maintained bindings giving direct control over `KEYEVENTF_SCANCODE`, `DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2`, `GetClientRect`/`ClientToScreen`, `timeBeginPeriod(1)`, and `roblox://` protocol launch — zero wrapper abstractions hiding flags Roblox requires. | HIGH |

### Supporting Libraries

#### Backend (Rust Crates)

| Library | Version | Purpose | When to Use | Confidence |
| :--- | :--- | :--- | :--- | :--- |
| **`xcap`** | `0.11.0` | Screen capture via **DXGI Desktop Duplication** (default on Windows) | Primary frame capture. Captures the monitor at GPU speed (~1–5 ms/frame, HDR-safe) **without** triggering Windows Graphics Capture's yellow security border; crop to Roblox's DPI-aware client rect. | HIGH |
| **`image`** | `0.25.10` | In-memory frame buffers, PNG fixture loading, cropping, resizing | Core image representation across live DXGI captures, ROI cropping, 2x–3x upscaling before OCR, and loading saved BSS screenshots in `cargo test`. | HIGH |
| **`imageproc`** | `0.27.0` | Normalized cross-correlation template matching (`match_template`), thresholding, morphological ops | Fast pure-Rust detection of bag-full bar, hive slots, field markers, disconnect modal, and bear dialog icons — zero OpenCV C++ DLL bloat. | HIGH |
| **`ocrs`** (+ **`rten`**) | `0.14.0` (`rten` `0.28`) | Pure-Rust local neural OCR (~12.2 MB bundled `.rten` models) | Primary OCR for 8-bear quest text, honey/pollen counters, and disconnect prompts. 100% deterministic across all Windows languages (no OS OCR language-pack requirement) and runs identically in headless CI fixture tests. | MEDIUM *(validate accuracy on stylized BSS UI fonts with ROI upscale/thresholding in Phase 1/2)* |
| **`spin_sleep`** | `1.3.3` | Hybrid sleep + spin-wait high-precision timer | Movement/gathering walk patterns (50 ms–500 ms holds). Paired with Win32 `timeBeginPeriod(1)` RAII guard to eliminate Windows' default 15.6 ms sleep jitter. | HIGH |
| **`tokio`** | `1.55.0` | Async runtime for Tauri commands, telemetry streams, reconnect watchers | Powers non-blocking UI event streaming, auto-reconnect timers, and background supervision while keeping tight input/capture loops on a dedicated OS thread. | HIGH |
| **`tauri-plugin-global-shortcut`** | `2.4.1` | Global Windows hotkeys (`F1` Start / `F2` Pause / `F3` Stop, user-rebindable) | Uses `global-hotkey` (`0.11.0`) / Win32 `RegisterHotKey` — no `WH_KEYBOARD_LL` keyboard hook, minimizing anti-cheat friction. Includes deadlock & high-CPU fixes from 2.4.1. | HIGH *(note: document borderless-windowed Roblox requirement for bare `F1`–`F3`)* |
| **`tauri-plugin-updater`** | `2.14.1` | Signed one-click auto-updates from GitHub Releases (`latest.json`) | Critical for public BSS adoption so Roblox/BSS patches can be fixed and delivered automatically via NSIS silent/restart updates. | HIGH |
| **`tauri-plugin-single-instance`** | `2.5.5` | Enforce one running macro instance | Prevents accidental double-launch from issuing conflicting `SendInput` streams to Roblox; focuses the existing window instead. | HIGH |
| **`tauri-plugin-log`** | `2.10.2` | Bridge Rust logs to Tauri frontend & rotating log files | Surfaces live structured macro/quest logs directly in the desktop UI and saves diagnostic logs for GitHub issue reports. | HIGH |
| **`tracing`** / **`tracing-subscriber`** / **`tracing-appender`** | `0.1.45` / `0.3.24` / `0.2.5` | Structured logging, span diagnostics, rolling daily log files | Overnight reliability debugging — records state transitions, stuck recovery triggers, OCR parses, and reconnect events without blocking the loop. | HIGH |
| **`serde`** / **`serde_json`** / **`toml`** | `1.0.230` / `1.0.157` / `1.2.3` | Serialization & human-readable profile config files | Stores user settings and field/quest profiles as clean `.toml` files in `%APPDATA%` that players can easily back up or share on Discord. | HIGH |
| **`thiserror`** | `2.0.27` | Typed domain errors across crates | Clean error propagation between `bss-win32`, `bss-vision`, `bss-core`, and Tauri IPC commands. | HIGH |
| **`ts-rs`** | `12.0.1` | Rust → TypeScript DTO type generator | Exports all `bss-core` config, telemetry, and quest structs/enums to `.ts` files during `cargo test`, keeping frontend types strictly synchronized without RC macro churn. | HIGH |
| **`ort`** *(v2 opt-in feature only)* | `2.0.0-rc.15` (`load-dynamic`) | ONNX Runtime bindings for optional local YOLO / AI CV | **Deferred to v2+**, but architected now via a `VisionDetector` trait. Using `load-dynamic` + DirectML keeps v1 binary size at 0 MB overhead while enabling GPU-accelerated token chasing later. | MEDIUM *(RC track; pin exact version when v2 AI starts)* |

#### Frontend (npm Packages)

| Library | Version | Purpose | When to Use | Confidence |
| :--- | :--- | :--- | :--- | :--- |
| **`@tauri-apps/api`** | `2.13.0` | Typed frontend IPC (`invoke`, `listen`) and test mocks (`@tauri-apps/api/mocks`) | Always — wrap in a thin `src/lib/ipc.ts` module typed with `ts-rs` exports. | HIGH |
| **`zustand`** | `5.1.1` | Lightweight client state store | Holds reactive macro run state, active quest progress, settings drafts, and capped live log ring buffer pushed from Rust events. | HIGH |
| **`lucide-react`** | `1.97.0` | Clean vector icon set | Consistent modern iconography for sidebar navigation, bear quest badges, status pills, and Start/Pause/Stop controls. | HIGH |

### Development & Testing Tools

| Tool | Version | Purpose | Configuration Notes | Confidence |
| :--- | :--- | :--- | :--- | :--- |
| **`cargo test` + `insta`** | Built-in / `1.49.0` | Unit, state-machine, recorded PNG screenshot fixture, and dry-run input-trace snapshot testing | Keep `bss-core` & `bss-vision` 100% OS-agnostic so `cargo test` runs on Windows and Linux CI in seconds. Use `insta` JSON snapshots to verify dry-run movement traces and 8-bear OCR quest parses. | HIGH |
| **Vitest** | `5.1.2` | Fast frontend unit & component test runner | Pair with `jsdom` (`31.3.0`), `@testing-library/react` (`16.3.3`), `@testing-library/user-event` (`14.6.15`), `@testing-library/jest-dom` (`8.0.0`), and `@tauri-apps/api/mocks` (`mockIPC(..., { shouldMockEvents: true })`). | HIGH |
| **`tauri-driver` + WebdriverIO** | Latest via `cargo install` | Full desktop E2E smoke testing against real WebView2 + Rust backend | Run in Windows CI at milestone checkpoints launching the compiled binary in `--dry-run` mode (since standard Playwright cannot drive native Tauri WebView2 without manual CDP flags). | HIGH |
| **`@tauri-apps/cli`** | `2.13.1` | Dev runner, capability validation, NSIS/MSI bundling, updater key signing | Drives `tauri dev` and `tauri build --bundles nsis`. | HIGH |
| **`tauri-apps/tauri-action`** | `@v1` | Automated GitHub Actions Windows builds, NSIS installer publishing, and `latest.json` manifest generation | Use `@v1` on `windows-latest` runners for atomic `latest.json` generation and tag-triggered GitHub Releases. | HIGH |
| **Cargo Clippy + Rustfmt + ESLint** | Built-in | Static analysis and formatting gate | Enforce `#![deny(clippy::unwrap_used)]` in `bss-core` / `bss-win32` so unexpected OS/OCR edge cases trigger recovery rather than panicking overnight. | HIGH |

---

## Installation

### Recommended Cargo Workspace Layout

```text
bss-macro/
├── Cargo.toml                  # Workspace root
├── crates/
│   ├── bss-core/               # OS-agnostic state machines, 8-bear quest engine, patterns, traits
│   ├── bss-vision/             # Pure-Rust image/imageproc/ocrs pipeline + v2 ai-onnx feature seam
│   └── bss-win32/              # Windows-only SendInput (scancodes), xcap DXGI + BitBlt, DPI, rejoin
├── src-tauri/                  # Thin Tauri v2 desktop shell, hotkeys, tray, updater, IPC commands
├── src/                        # React 19 + TypeScript + Tailwind v4 + shadcn/ui frontend
└── tests/fixtures/             # Recorded BSS PNG screenshots & expected OCR/action snapshots
```

### Rust Dependencies (`Cargo.toml` excerpts)

```toml
# crates/bss-core/Cargo.toml (OS-agnostic — tests run anywhere)
[dependencies]
serde = { version = "1.0.230", features = ["derive"] }
serde_json = "1.0.157"
toml = "1.2.3"
thiserror = "2.0.27"
tracing = "0.1.45"
ts-rs = { version = "12.0.1", features = ["serde-compat"] }

[dev-dependencies]
insta = { version = "1.49.0", features = ["json"] }
```

```toml
# crates/bss-vision/Cargo.toml (Pure Rust — deterministic offline fixture tests)
[dependencies]
image = "0.25.10"
imageproc = "0.27.0"
ocrs = "0.14.0"
rten = "0.28"
thiserror = "2.0.27"
# Optional v2 seam (not compiled in default v1 builds):
ort = { version = "2.0.0-rc.15", features = ["load-dynamic"], optional = true }

[features]
default = []
ai-onnx = ["dep:ort"]
```

```toml
# crates/bss-win32/Cargo.toml (Windows 10/11 target)
[target.'cfg(windows)'.dependencies]
xcap = "0.11.0"
spin_sleep = "1.3.3"
thiserror = "2.0.27"
tracing = "0.1.45"
windows = { version = "0.101.0", features = [
    "Win32_Foundation",
    "Win32_Graphics_Gdi",
    "Win32_Media",
    "Win32_System_Threading",
    "Win32_UI_HiDpi",
    "Win32_UI_Input_KeyboardAndMouse",
    "Win32_UI_Shell",
    "Win32_UI_WindowsAndMessaging",
] }
```

```toml
# src-tauri/Cargo.toml
[build-dependencies]
tauri-build = { version = "2.8.1", features = [] }

[dependencies]
tauri = { version = "2.13.1", features = ["tray-icon"] }
tauri-plugin-global-shortcut = "2.4.1"
tauri-plugin-updater = "2.14.1"
tauri-plugin-single-instance = "2.5.5"
tauri-plugin-log = "2.10.2"
tokio = { version = "1.55.0", features = ["rt-multi-thread", "macros", "sync", "time"] }
tracing = "0.1.45"
tracing-subscriber = { version = "0.3.24", features = ["env-filter"] }
tracing-appender = "0.2.5"
```

### Frontend & Tooling Installation

```bash
# Core frontend
npm install react@19.3.1 react-dom@19.3.1 zustand@5.1.1 lucide-react@1.97.0 @tauri-apps/api@2.13.0

# Build, styling, Tauri CLI & offline testing
npm install -D vite@8.4.6 @vitejs/plugin-react typescript@7.1.2 \
  tailwindcss@4.3.5 @tailwindcss/vite@4.3.5 @tauri-apps/cli@2.13.1 \
  vitest@5.1.2 jsdom@31.3.0 @testing-library/react@16.3.3 \
  @testing-library/user-event@14.6.15 @testing-library/jest-dom@8.0.0

# Initialize shadcn/ui (Tailwind v4 + React 19; Base UI default or add `-b radix`)
npx shadcn@latest init
```

---

## Alternatives Considered

| Recommended | Alternative | When to Use Alternative |
| :--- | :--- | :--- |
| **Tauri v2 + Rust + React/TS** | **C# / .NET 9–10 + Avalonia UI (`12.2.2`)** | Best runner-up if the maintainers strongly prefer C#/.NET over Rust+TypeScript. Avalonia 12 supports NativeAOT (~20–35 MB uncompressed / ~10–15 MB compressed), `Avalonia.Headless` UI tests, `Microsoft.Windows.CsWin32`, and official `Microsoft.ML.OnnxRuntime`. Rejected as primary because React + Tailwind v4 + shadcn/ui provides dramatically faster modern UI iteration, smaller final footprint with WebView2, built-in GitHub Releases updater, and zero-GC movement timing. |
| **Tauri v2 + Rust + React/TS** | **Python + PySide6 (`6.12.1`) / CustomTkinter** *(used by Revolution Macro & Fuzzy Macro)* | Only preferable for rapid personal prototyping or ML-research-first teams who accept distributing via Python installers or 150–300+ MB PyInstaller/Nuitka bundles. Rejected for wide public Windows adoption due to Windows Defender false positives on PyInstaller bootloaders, bloated binaries, GIL/GC timing jitter, and slower startup. |
| **Tauri v2 + Rust + React/TS** | **Electron (`45.8.3`) + Rust N-API / Sidecar** | Only if you need identical Chromium rendering across obscure Linux distros or Playwright-direct E2E without WebDriver. Rejected because bundling Chromium wastes 150–250 MB disk and 200–400 MB idle RAM while running alongside Roblox, and still forces native Rust/C++ bindings for Win32 input and DXGI capture. |
| **`ocrs` (`0.14.0`) pure-Rust OCR** | **`Windows.Media.Ocr` (WinRT built-in via `windows`)** | Use `Windows.Media.Ocr` as a 0-MB fallback toggle if empirical testing on BSS quest screenshots shows `ocrs` struggling on specific stylized fonts even after 2x–3x upscaling/thresholding. Rejected as sole primary OCR because WinRT OCR fails on non-English Windows machines lacking the `en-US` OCR language pack and cannot run deterministically in Linux CI fixture tests. |
| **`xcap` (`0.11.0`) DXGI Desktop Duplication** | **`windows-capture` (`2.0.1`) WGC** | Use WGC only as an optional user-selectable fallback (e.g., if a user wants occluded-window capture on Windows 11 MSIX builds). Rejected as default because unpackaged Win32/NSIS apps using WGC cannot reliably suppress Windows' **yellow capture border** (`IsBorderRequired = false` requires MSIX/trusted packaged consent and fails on Windows 10). |
| **`ts-rs` (`12.0.1`) + thin `src/lib/ipc.ts`** | **`tauri-specta` (`2.0.0-rc.30`)** | Choose `tauri-specta` if you want auto-generated command/event wrapper functions directly from `#[tauri::command]`. Rejected for v1 because `specta` v2 remains on RC pinning (`=2.0.0-rc.x`), whereas stable `ts-rs` v12 exports pure DTOs cleanly from `bss-core` and keeps Vitest IPC mocking simple. |

---

## What NOT to Use

| Avoid | Why | Use Instead |
| :--- | :--- | :--- |
| **AutoHotkey v1 / v2** *(Natro Macro's stack)* | Dated Win32 UI primitives, weak type safety, no real offline unit/UI/screenshot-fixture test runner, poor maintainability for 8+ modular bear quest engines, and no clean local ONNX/AI module path. | **Tauri v2 + Rust + React/TS** |
| **`enigo` crate for Roblox inputs** | Abstracts Win32 `SendInput` around virtual keys (`wVk`) without granular control over hardware scan codes (`KEYEVENTF_SCANCODE`) and extended-key flags (`KEYEVENTF_EXTENDEDKEY`). Roblox's input pipeline frequently drops virtual-key-only events. | **Raw Win32 `SendInput` via `windows` (`0.101.0`)** with explicit hardware scan codes |
| **PyInstaller `--onefile` / UPX packers** | Self-extracting temp-folder bootloaders (`_MEIxxxxxx`) and UPX packers trigger aggressive Windows Defender / SmartScreen malware heuristics — devastating trust for a public Roblox utility. | **Tauri v2 NSIS installer** (unsigned + clear OSS builds; add code-signing cert before major public launch) |
| **OpenCV (`opencv-rust` / `opencv-python`) in v1** | Pulls 50–100+ MB of native C++ DLLs and painful LLVM/Clang/vcpkg build setup on Windows just to do basic template matching and color thresholding. | **`image` (`0.25.10`) + `imageproc` (`0.27.0`)** (pure Rust, zero C++ DLLs) |
| **Windows Graphics Capture (WGC) as sole/default capture** | Forces an unremovable bright yellow border around Roblox on Windows 10 and unpackaged Windows 11 apps. | **`xcap` (`0.11.0`) DXGI Desktop Duplication** default + Win32 `BitBlt` fallback |
| **`WH_KEYBOARD_LL` global hooks, memory reading, DLL injection, or kernel drivers** | Violates Roblox TOS / anti-cheat (Hyperion) safety boundary or looks suspicious to security scanners. | **`tauri-plugin-global-shortcut` (`RegisterHotKey`)** + 100% external screen capture & user-mode `SendInput` |
| **Running the macro elevated ("Run as Administrator") by default** | Windows UIPI (User Interface Privilege Isolation) blocks `SendInput` across mismatched integrity levels, and elevating a game macro is an unnecessary security red flag for users. | **Standard user integrity level** matching Roblox (`asInvoker` manifest) |

---

## Stack Patterns by Variant

**If building v1 lightweight mode (default shipping build):**
- Compile `bss-vision` without `ai-onnx` feature.
- Bundle only `ocrs` models (`text-detection.rten` ~2.52 MB + `text-recognition.rten` ~9.71 MB) as Tauri resources.
- Use `xcap` DXGI capture → DPI-aware Roblox client crop → `imageproc` template/color matching + ROI-preprocessed `ocrs`.
- Because total NSIS installer stays ~18–22 MB and runs smoothly on integrated graphics / budget laptops.

**If enabling v2 optional AI / CV token chasing (opt-in module):**
- Enable `ai-onnx` feature backed by `ort` (`2.0.0-rc.15`, `features = ["load-dynamic"]`).
- Download `onnxruntime.dll` (DirectML build) + quantized YOLO `.onnx` weights on demand into `%LOCALAPPDATA%/BSSMacro/models/` when the user toggles AI mode on.
- Because DirectML accelerates inference across NVIDIA, AMD, and Intel GPUs on Windows without requiring users to install CUDA, while keeping lightweight v1 zero-bloat.

**If DXGI Desktop Duplication fails on a user's machine (Optimus dual-GPU laptop, RDP, or VM):**
- Automatically fall back inside `bss-win32`'s `ScreenCapturer` implementation from `xcap` DXGI to Win32 `BitBlt` (via `windows` crate `Win32_Graphics_Gdi`).
- Because hybrid-GPU laptops can return `DXGI_ERROR_UNSUPPORTED` when the macro runs on the wrong GPU adapter; automatic fallback prevents overnight capture crashes.

**If running automated tests offline (developer loop & GitHub Actions CI):**
- Run `cargo test --workspace --exclude bss-win32` (or full `cargo test` on Windows) using `FixtureCapturer` (PNG screenshots in `tests/fixtures/`) + `DryRunInputDriver` (records timestamped key/mouse actions for `insta` snapshot assertions).
- Run `npm test` (`vitest`) with `@tauri-apps/api/mocks` for all React UI flows.
- Reserve `tauri-driver` + WebdriverIO and live Roblox checks for milestone checkpoints.

---

## Version Compatibility

| Package A | Compatible With | Notes |
| :--- | :--- | :--- |
| `tauri@2.13.1` | `tauri-build@2.8.1`, `@tauri-apps/api@2.13.0`, `@tauri-apps/cli@2.13.1` | Keep Tauri Rust crate and JS `@tauri-apps/*` packages aligned on the `2.13.x` minor track; Tauri v3 is alpha-only and should be avoided for v1. |
| `ocrs@0.14.0` | `rten@0.28`, `image@0.25.10` | `ocrs 0.14.0` explicitly depends on `rten 0.28`; always run OCR tests/benchmarks in `--release` (or `opt-level = 2` for `rten`/`ocrs` in `[profile.dev.package.*]`) so debug fixture tests stay fast! |
| `windows@0.101.0` | Rust `1.101.0` (Edition 2024) | Microsoft jumped `windows-rs` versioning from `0.62.x` to `0.100+` in late 2026; do not mix `0.58`/`0.62` and `0.101` types in the same crate. |
| `tailwindcss@4.3.5` | `@tailwindcss/vite@4.3.5`, `vite@8.4.6`, `react@19.3.1`, `shadcn@latest` | Tailwind v4 uses CSS-first `@import "tailwindcss";` + `@theme` instead of `tailwind.config.js`. `shadcn@latest` targets React 19 (no `forwardRef`) and defaults to Base UI primitives (pass `-b radix` if Radix is preferred). |
| `tauri-plugin-global-shortcut@2.4.1` | `tauri@2.13.1`, `global-hotkey@0.11.0` | Requires explicit `global-shortcut:allow-register` / `allow-unregister` permissions in `src-tauri/capabilities/default.json`. Includes deadlock & Windows high-CPU fixes. |
| `ort@2.0.0-rc.15` *(v2)* | ONNX Runtime `1.17`–`1.24+` | Pin exact RC version (`=2.0.0-rc.15` or latest stable `2.0.x` when v2 begins); `load-dynamic` resolves `onnxruntime.dll` via `ORT_DYLIB_PATH` or app-managed path. |

---

## Sources

- `crates.io` & `github.com/tauri-apps/tauri` — Verified `tauri` `2.13.1`, `tauri-build` `2.8.1`, `tauri-plugin-global-shortcut` `2.4.1`, `tauri-plugin-updater` `2.14.1`, `tauri-plugin-single-instance` `2.5.5`, `tauri-plugin-log` `2.10.2`, `tauri-apps/tauri-action@v1` (HIGH)
- `github.com/rust-lang/rust` & `releases.rs` — Verified Rust `1.101.0` stable release (2026-12-24) (HIGH)
- `github.com/microsoft/windows-rs` & `crates.io` — Verified Microsoft `windows` crate `0.101.0` (release tag 101) and `SendInput` / `KEYEVENTF_SCANCODE` / `Windows.Media.Ocr` APIs (HIGH)
- `crates.io` & `docs.rs` — Verified `xcap` `0.11.0` (DXGI default + optional WGC), `windows-capture` `2.0.1`, `image` `0.25.10`, `imageproc` `0.27.0`, `ocrs` `0.14.0`, `rten` `0.28`, `spin_sleep` `1.3.3`, `global-hotkey` `0.11.0`, `tokio` `1.55.0`, `serde` `1.0.230`, `serde_json` `1.0.157`, `toml` `1.2.3`, `tracing` `0.1.45`, `tracing-subscriber` `0.3.24`, `tracing-appender` `0.2.5`, `thiserror` `2.0.27`, `insta` `1.49.0`, `ts-rs` `12.0.1`, `ort` `2.0.0-rc.15` (HIGH)
- `huggingface.co` / `github.com/robertknight/ocrs` — Verified `text-detection.rten` (~2.52 MB) and `text-recognition.rten` (~9.71 MB) model sizes (HIGH)
- `npmjs.com` — Verified `react` `19.3.1`, `vite` `8.4.6`, `typescript` `7.1.2`, `tailwindcss` `4.3.5`, `vitest` `5.1.2`, `zustand` `5.1.1`, `@tauri-apps/api` `2.13.0`, `@tauri-apps/cli` `2.13.1`, `lucide-react` `1.97.0`, `@testing-library/react` `16.3.3`, `@testing-library/user-event` `14.6.15`, `@testing-library/jest-dom` `8.0.0`, `jsdom` `31.3.0`, `electron` `45.8.3` (HIGH)
- `nuget.org` & `pypistats.org` — Verified `Avalonia` `12.2.2` and `PySide6` `6.12.1` for comparison matrix (HIGH)
- `tauri.app` official docs — Verified `@tauri-apps/api/mocks` (`mockIPC`, `shouldMockEvents`), `tauri-driver` WebDriver E2E workflow, NSIS updater `restartAfterInstall`, and global-shortcut capabilities (HIGH)
- Microsoft Learn / OBS / GitHub ecosystem docs — Verified WGC `GraphicsCaptureSession.IsBorderRequired` packaged-app restriction vs borderless DXGI Desktop Duplication, UIPI `SendInput` integrity-level constraint, and PyInstaller `--onefile` Windows Defender false-positive behavior (HIGH)
- `github.com/nosyliam/revolution-macro` & `github.com/Fuzzy-Team/Fuzzy-Macro` — Verified competitor Bee Swarm Simulator macros use Python stacks (HIGH)

---
*Stack research for: Standalone Windows Desktop Bee Swarm Simulator Macro*
*Researched: 2026-12-30*
