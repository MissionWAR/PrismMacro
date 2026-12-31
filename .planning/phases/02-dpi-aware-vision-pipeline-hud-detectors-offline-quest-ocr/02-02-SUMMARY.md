---
phase: 02-dpi-aware-vision-pipeline-hud-detectors-offline-quest-ocr
plan: "02"
subsystem: vision-assets
tags: [ocrs, rten, sha256, toml, bss-dictionary, fixtures, roboto, apache-2.0]

requires:
  - phase: 01-workspace-foundation-external-safety-boundary-offline-test-h
    provides: "Pre-created data/ and tests/fixtures/ repository roots and deny.toml SPDX license allowlist"
provides:
  - "Cryptographically verified official ocrs .rten neural OCR weights committed under data/models/ (text-detection.rten 2,523,564 bytes; text-recognition.rten 9,716,444 bytes) with provenance and offline verification guide in data/models/README.md"
  - "Declarative UTF-8 canonical BSS quest vocabulary dictionary at data/dictionaries/bss_quests.toml (schema_version = 1, 8 core v1_bears, 10 known_other_bears, 17 fields across all 6 bee gates, 15 mobs, 19 token families, 4 pollen colors, keywords, fuzzy thresholds, and OCR numeric substitutions)"
  - "Cross-OS Apache-2.0 static TrueType fixture font (tests/fixtures/fonts/Roboto-Bold.ttf, 514,260 bytes, sfnt 00010000 + verbatim LICENSE.txt) and versioned Git fixture corpus guide (tests/fixtures/README.md) with synthetic-vs-real drop-in workflow and mandatory pii_scrubbed redaction checklist"
affects:
  - 02-03-offline-ocr-engine
  - 02-04-tauri-bundle-input-wrappers
  - 02-07-quest-log-stitcher
  - 02-10-hud-fixture-corpus
  - 02-11-quest-ocr-fixture-corpus
  - 06-8-bear-quest-engine
  - 08-nsis-packaging

actuals:
  tokens: 18500
  tasks: 3
  commits: 3

tech-stack:
  added:
    - "robertknight/ocrs official text-detection.rten (2,523,564 bytes, MIT OR Apache-2.0)"
    - "robertknight/ocrs official text-recognition.rten (9,716,444 bytes, MIT OR Apache-2.0)"
    - "googlefonts/roboto-2 static Roboto-Bold.ttf (514,260 bytes, Apache-2.0)"
  patterns:
    - "Temp-file HTTPS download with exact byte-size and pinned SHA-256 verification prior to atomic rename (T-02-05, T-02-SC)"
    - "Declarative schema-versioned TOML quest dictionary shared between vision OCR normalization and downstream quest planning (D-16)"
    - "Committed Apache-2.0 static TTF font and versioned Git fixture corpus (no Git LFS) supporting uniform synthetic and pii_scrubbed real captures (D-01, D-02, D-03)"

key-files:
  created:
    - data/models/text-detection.rten
    - data/models/text-recognition.rten
    - data/models/README.md
    - data/dictionaries/bss_quests.toml
    - tests/fixtures/fonts/Roboto-Bold.ttf
    - tests/fixtures/fonts/LICENSE.txt
    - tests/fixtures/README.md
  modified: []

key-decisions:
  - "Committed official robertknight/ocrs .rten weights directly in Git under data/models/ (~12.2 MB combined, no Git LFS) for external Tauri v2 bundle.resources resolution rather than include_bytes! (D-05)."
  - "Authored data/dictionaries/bss_quests.toml (schema_version = 1, 14,740 bytes) with 8 core v1_bears, 10 known_other_bears, 17 fields across all 6 bee gates, 15 mobs, 19 token families, 4 pollen colors, 5 keyword groups, fuzzy thresholds, and OCR numeric confusion rules (D-16)."
  - "Sourced static Roboto-Bold.ttf from googlefonts/roboto-2 with verbatim Apache License 2.0 text so dual-OS CI remains legally clean under deny.toml and bit-deterministic without OS system fonts (D-01, D-02)."

patterns-established:
  - "External .rten model asset provenance table with pinned SHA-256 digests and zero-TOCTOU verification policy documented alongside binaries."
  - "Declarative snake_case ID canonical vocabulary with OCR lookalike aliases for bears, fields, mobs, token families, and pollen colors."
  - "Uniform tests/fixtures/ manifest contract tagging source (synthetic|real), resolution, dpi_scale, lighting, and mandatory pii_scrubbed = true for real Roblox captures."

requirements-completed:
  - FOUND-03
  - VISN-03

coverage:
  - id: D1
    description: "Bundled official ocrs neural OCR weights (data/models/text-detection.rten at 2,523,564 bytes and data/models/text-recognition.rten at 9,716,444 bytes) verified against pinned SHA-256 digests with provenance and offline verification documented in data/models/README.md"
    requirement: "VISN-03"
    verification:
      - kind: other
        ref: "node SHA-256 and non-symlink regular-file byte-size gate on data/models/text-detection.rten, data/models/text-recognition.rten, and data/models/README.md (sha256-verified)"
        status: pass
    human_judgment: false
  - id: D2
    description: "Declarative canonical BSS quest vocabulary dictionary at data/dictionaries/bss_quests.toml (schema_version = 1, 14,740 bytes) covering all 8 core v1_bears, 10 known_other_bears, 17 fields across all 6 bee gates, 15 mobs, 19 token families, 4 pollen colors, keywords, fuzzy similarity thresholds, and OCR numeric substitutions"
    requirement: "VISN-03"
    verification:
      - kind: other
        ref: "python3 -I tomllib schema, bounds, and completeness gate on data/dictionaries/bss_quests.toml (bss-quests-toml-verified bears=8 fields=17)"
        status: pass
    human_judgment: false
  - id: D3
    description: "Cross-OS Apache-2.0 static TrueType fixture font (tests/fixtures/fonts/Roboto-Bold.ttf at 514,260 bytes, sfnt 00010000, verbatim LICENSE.txt) and tests/fixtures/README.md documenting the D-04 multi-DPI/day-night/modal/quest matrix, synthetic-vs-real drop-in manifests, and mandatory pii_scrubbed redaction policy"
    requirement: "FOUND-03"
    verification:
      - kind: other
        ref: "node TrueType sfnt magic-byte, Apache-2.0 LICENSE.txt, and tests/fixtures/README.md corpus convention gate (font-and-corpus-readme-verified)"
        status: pass
    human_judgment: false

duration: 4min
completed: 2026-12-31
status: complete
---

# Phase 2 Plan 02: Bundled `.rten` Models, Canonical BSS Dictionary & Fixture Font Assets Summary

**Pinned SHA-256-verified official `ocrs` `.rten` neural OCR models, declarative canonical BSS quest dictionary (`8` v1 bears / `17` fields), and cross-OS Apache-2.0 `Roboto-Bold.ttf` fixture font with versioned corpus guide**

## Performance

- **Duration:** 4 min
- **Started:** 2026-12-31T17:41:44Z
- **Completed:** 2026-12-31T17:45:44Z
- **Tasks:** 3
- **Files modified:** 7

## Accomplishments
- Provisioned and cryptographically verified both official `robertknight/ocrs` neural OCR weights under `data/models/` (`text-detection.rten`: `2,523,564` bytes, SHA-256 `614aafabf27c94d386f7aa036c967c2e47e4b9938fa11531ca8f5698c1ca4c36`; `text-recognition.rten`: `9,716,444` bytes, SHA-256 `606d9a0414c6b73c99df75b707c11c70d1c8b12e1d4f900922e185fc37bfca65`) and documented upstream provenance, MIT/Apache-2.0 licensing, external Tauri resource packaging (`D-05`), and offline verification steps in `data/models/README.md`.
- Authored declarative `data/dictionaries/bss_quests.toml` (`schema_version = 1`, `14,740` bytes `<= 256 KiB`) containing all `8` unique core `v1_bears`, `10` `known_other_bears`, all `17` unique BSS `fields` spanning bee gates `[0, 5, 10, 15, 25, 35]`, `15` `mobs`, `19` `token_families`, `4` `pollen_colors`, `5` keyword tables (treat, goo, booster, completion markers, quarantine), bounded `fuzzy_thresholds`, and `ocr_numeric_substitutions` (`D-16`).
- Committed verified cross-OS Apache-2.0 `tests/fixtures/fonts/Roboto-Bold.ttf` (`514,260` bytes, TrueType sfnt magic `00010000`, SHA-256 `61f89f8db49261c2f6106e8dccc35df7b2f7ed909020db40a3fc905e95f99334`) with verbatim `tests/fixtures/fonts/LICENSE.txt` and `tests/fixtures/README.md` establishing the Git-versioned corpus layout (no Git LFS), `D-04` multi-DPI/day-night/modal/quest matrix, uniform `source = "synthetic" | "real"` manifest format, and mandatory `pii_scrubbed` username redaction checklist (`D-01`, `D-02`, `D-03`).

## Task Commits

Each task was committed atomically:

1. **Task 1: Download, cryptographically verify, and document pinned official ocrs .rten neural OCR models** - `afe3061` (feat)
2. **Task 2: Author declarative canonical BSS quest vocabulary dictionary (data/dictionaries/bss_quests.toml)** - `360f12a` (feat)
3. **Task 3: Commit Apache-2.0 cross-OS fixture font (Roboto-Bold.ttf + LICENSE.txt) and tests/fixtures/README.md drop-in corpus guide** - `7a1db71` (feat)

## Files Created/Modified
- `data/models/text-detection.rten` - Official `ocrs` neural text-detection weights (`2,523,564` bytes, SHA-256 `614aafabf27c94d386f7aa036c967c2e47e4b9938fa11531ca8f5698c1ca4c36`).
- `data/models/text-recognition.rten` - Official `ocrs` neural text-recognition weights (`9,716,444` bytes, SHA-256 `606d9a0414c6b73c99df75b707c11c70d1c8b12e1d4f900922e185fc37bfca65`).
- `data/models/README.md` - Upstream Hugging Face provenance table, MIT/Apache-2.0 licensing, `D-05` external resource / zero-`include_bytes!` policy, and offline SHA-256 verification commands.
- `data/dictionaries/bss_quests.toml` - Declarative canonical BSS quest vocabulary (`schema_version = 1`, `8` core `v1_bears`, `10` `known_other_bears`, `17` `fields`, `15` `mobs`, `19` `token_families`, `4` `pollen_colors`, keywords, similarity thresholds, numeric OCR substitutions).
- `tests/fixtures/fonts/Roboto-Bold.ttf` - Apache-2.0 static TrueType font (`514,260` bytes, sfnt `00010000`, SHA-256 `61f89f8db49261c2f6106e8dccc35df7b2f7ed909020db40a3fc905e95f99334`) for cross-OS deterministic synthetic fixture rendering.
- `tests/fixtures/fonts/LICENSE.txt` - Verbatim Apache License Version 2.0 text from `googlefonts/roboto-2`.
- `tests/fixtures/README.md` - Versioned Git fixture corpus guide covering `D-04` matrix, uniform `synthetic`/`real` drop-in manifests, and mandatory `pii_scrubbed` username redaction.

## Decisions Made
- None - followed plan as specified. All verified asset checksums, byte counts, and TOML schema sections match `02-02-PLAN.md` and `02-CONTEXT.md` (`D-01`, `D-02`, `D-05`, `D-16`).

## Deviations from Plan

None - plan executed exactly as written.

## Issues Encountered

None.

## User Setup Required

None - no external service configuration required. All downloaded assets are committed and verified offline.

## Next Phase Readiness
- Wave 1 asset prerequisites are complete with zero overlap against Plan `02-01`.
- Wave 2 Plan `02-03` (`prism-vision` zero-TOCTOU SHA-256 `OnceLock` model loader and `QuestDictionary`) and Plan `02-04` (`src-tauri/tauri.conf.json` `bundle.resources` compile-time resource paths) can execute immediately 100% offline.

## Self-Check: PASSED

- Verified all 7 newly created files exist on disk as regular non-symlink files:
  - `data/models/text-detection.rten` (`2,523,564` bytes, SHA-256 `614aafabf27c94d386f7aa036c967c2e47e4b9938fa11531ca8f5698c1ca4c36`)
  - `data/models/text-recognition.rten` (`9,716,444` bytes, SHA-256 `606d9a0414c6b73c99df75b707c11c70d1c8b12e1d4f900922e185fc37bfca65`)
  - `data/models/README.md`
  - `data/dictionaries/bss_quests.toml` (`14,740` bytes, `8` `v1_bears`, `17` `fields`)
  - `tests/fixtures/fonts/Roboto-Bold.ttf` (`514,260` bytes, sfnt `00010000`, SHA-256 `61f89f8db49261c2f6106e8dccc35df7b2f7ed909020db40a3fc905e95f99334`)
  - `tests/fixtures/fonts/LICENSE.txt`
  - `tests/fixtures/README.md`
- Verified all 3 atomic plan commits (`afe3061`, `360f12a`, `7a1db71`) exist in `git log` and touch zero Rust, Cargo, `deny.toml`, or `src-tauri/` files.
- Verified all 3 automated verification gates exited 0 (`sha256-verified`, `bss-quests-toml-verified bears=8 fields=17`, `font-and-corpus-readme-verified`).

---
*Phase: 02-dpi-aware-vision-pipeline-hud-detectors-offline-quest-ocr*
*Completed: 2026-12-31*
