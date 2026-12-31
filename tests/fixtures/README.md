# Versioned BSS Screenshot Fixture Corpus (`FOUND-03`, `D-01`..`D-04`)

This directory stores Prism Macro's versioned offline screenshot fixture corpus and ground-truth manifests used by `prism-vision` and `prism-sim-harness` automated tests across Windows and Linux CI (`ubuntu-latest` and `windows-latest`).

## Storage & Git Policy (`D-02`)

- **Committed Directly in Git (No Git LFS):** All fixture PNGs, typed TOML manifests, and the deterministic fixture font are stored directly in Git as compact files so `git clone` + `cargo test` executes 100% offline on both Linux and Windows without external credentials, LFS bandwidth limits, or Roblox installed.
- **Keep Fixtures Compact:** Prefer lossless PNGs cropped/rendered cleanly without unnecessary metadata bloat so repo clone size stays fast across CI runs.

## Directory Layout

```text
tests/fixtures/
├── README.md                  # This corpus specification and contributor drop-in guide
├── fonts/
│   ├── Roboto-Bold.ttf        # Apache-2.0 static TrueType font (googlefonts/roboto-2)
│   └── LICENSE.txt            # Verbatim Apache License 2.0 governing Roboto-Bold.ttf
├── hud/
│   ├── manifest.toml          # Single-frame HUD/modal ground-truth manifest (Plan 02-10)
│   └── *.png                  # Multi-DPI, day/night, balloon, overlay, death & disconnect PNGs
└── quest_logs/
    ├── manifest.toml          # Multi-frame scrolled 8+ quest log ground-truth manifest (Plan 02-11)
    └── scroll_8plus_quests/   # Overlapping scrolled Quest Panel PNG sequences
```

### Cross-OS Deterministic Font (`tests/fixtures/fonts/`)

Synthetic BSS fixtures render UI text exclusively with the committed static TrueType font `tests/fixtures/fonts/Roboto-Bold.ttf` (governed by Apache License 2.0 in `tests/fixtures/fonts/LICENSE.txt`, sourced from `googlefonts/roboto-2`). Fixture generators and tests **MUST NOT** depend on Windows or Linux OS system fonts (`C:\Windows\Fonts\...`), ensuring bit-identical glyph metrics across developer workstations and dual-OS CI.

## Phase 2 Baseline Coverage Matrix (`D-04`)

The versioned corpus covers the full Phase 2 baseline matrix:

- **Resolutions & Windows DPI Scales:**
  - `1080p@100%` (`1920x1080`, `dpi_scale = 1.0`)
  - `1080p@125%` (`1920x1080`, `dpi_scale = 1.25`)
  - `1440p@125%` (`2560x1440`, `dpi_scale = 1.25`)
  - `1440p@150%` (`2560x1440`, `dpi_scale = 1.5`)
  - `4K@150%` (`3840x2160`, `dpi_scale = 1.5`)
  - Non-16:9 / compact windowed layouts (`1280x720`, `1366x768`)
- **Lighting & Gameplay Conditions:**
  - Day lighting and night lighting (including low-luminance night-tint shifts)
  - Active hive balloons (`hive_balloon_present`) and `[E]` Claim Hive / Make Honey prompts
  - Open Roblox chat and leaderboard overlays (`chat_open`, `leaderboard_open`) and HUD anchor occlusion fallback
  - Active Haste buff stacks (`0..=10`) and character death (`is_dead`)
  - Roblox disconnect modals (`Error 267`, `Error 277`, `Error 279`, and idle kick)
- **Scrolled Quest Logs:**
  - Multi-frame overlapping scrolled 8+ active-quest logs spanning all 8 core v1 bears (`Black Bear`, `Mother Bear`, `Brown Bear`, `Panda Bear`, `Science Bear`, `Polar Bear`, `Gifted Bucko Bee`, `Gifted Riley Bee`), non-core `Other` bears (`Spirit Bear`, `Onett`), partial counts like `49,999 / 50,000` (must NOT be flagged complete), `Complete!` + green progress-bar cues, and unrecognized future update lines.

## Uniform Drop-In Real Capture Workflow (`D-01`, `D-02`)

Synthetic fixtures seed offline CI immediately, while real Roblox captures from Milestone Checkpoint 1 or community bug reports drop into the **exact same** manifests without rewriting any Rust test.

Every entry in `tests/fixtures/hud/manifest.toml` or `tests/fixtures/quest_logs/manifest.toml` records uniform metadata:

```toml
[[fixtures]]
id = "hud_1440p_125_day_real_example"
file = "hud_1440p_125_day_real_example.png"
source = "real"                # "synthetic" | "real"
width = 2560
height = 1440
dpi_scale = 1.25
lighting = "day"               # "day" | "night"
pii_scrubbed = true            # REQUIRED = true for all committed real captures

[fixtures.expected]
bag_fill_pct = 62.5
hive_prompt = "MakeHoney"
hive_balloon_present = false
haste_stacks = 5
is_dead = false
is_disconnected = false
hud_anchors_detected = true
chat_open = false
leaderboard_open = false
```

For multi-frame scrolled quest logs (`tests/fixtures/quest_logs/manifest.toml`), each sequence records `source = "synthetic" | "real"`, `width`, `height`, `dpi_scale`, `lighting`, `pii_scrubbed = true`, ordered `frames = [...]`, and the expected structured `ParsedQuestLog` bears/objectives.

## Mandatory PII Redaction Checklist (`D-03`)

Because Prism Macro is a public open-source repository, **no unredacted Roblox usernames may ever be committed** in real gameplay captures:

1. **Always scrub before staging:** Run every real contributor screenshot through the `prism-sim scrub-fixture` CLI helper (wired in Plan `02-10`) before committing:
   ```bash
   cargo run -p prism-sim-harness --bin prism-sim -- scrub-fixture --input raw_capture.png --output tests/fixtures/hud/my_capture.png --dpi-scale 1.25
   ```
2. **Verify opaque redaction:** Confirm that both the Roblox chat box (upper-left) and leaderboard/player-list region (upper-right) are completely opaque-masked and contain zero visible player usernames or display names.
3. **Tag the manifest:** Set `source = "real"` and `pii_scrubbed = true` on the new manifest entry, then run `cargo test -p prism-vision` to verify both detector/OCR assertions and perturbation checks pass cleanly before opening a PR.
