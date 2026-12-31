---
phase: "2"
slug: "dpi-aware-vision-pipeline-hud-detectors-offline-quest-ocr"
status: draft
nyquist_compliant: false
wave_0_complete: false
created: "2026-12-31"
---

# Phase 2 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution.

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | Rust built-in `cargo test` (`rustc 1.101.0`) + `insta 1.49.0` (JSON snapshots) |
| **Config file** | Workspace `Cargo.toml` + `.cargo/config.toml` + `clippy.toml` + `deny.toml` |
| **Quick run command** | `cargo test -p prism-vision` |
| **Full suite command** | `cargo test -p prism-protocol -p prism-ports -p prism-plugins-api -p prism-vision -p prism-core -p prism-sim-harness` |
| **Estimated runtime** | ~15 seconds |

---

## Sampling Rate

- **After every task commit:** Run `cargo test -p prism-vision` (plus `-p prism-core` / `-p prism-sim-harness` when touching those crates)
- **After every plan wave:** Run `cargo test --workspace` + `cargo clippy --workspace --all-targets -- -D warnings` + `cargo fmt --all -- --check`
- **Before `/gsd-verify-work`:** Full suite must be green
- **Max feedback latency:** 30 seconds

---

## Per-Task Verification Map

| Task ID | Plan | Wave | Requirement | Threat Ref | Secure Behavior | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|------------|-----------------|-----------|-------------------|-------------|--------|
| 02-01-01 | 01 | 1 | FOUND-03, VISN-02 | T-02-01 | `FrameBuffer` dimension overflow & length check; `deny.toml` confines `ocrs`/`rten` to `prism-vision` | security / unit | `cargo test -p prism-sim-harness --test safety_boundaries` | ✅ | ⬜ pending |
| 02-02-01 | 02 | 1 | FOUND-03, VISN-02 | T-02-02 | Bounded TOML profile parsing (`<= 256 KiB`), path traversal rejection, accurate multi-DPI HUD classification | integration | `cargo test -p prism-vision --test hud_fixtures` | ❌ W0 | ⬜ pending |
| 02-02-02 | 02 | 1 | FOUND-03, VISN-02 | T-02-03 | Deterministic perturbation resilience and PII username scrubber redaction in fixture manifests | integration | `cargo test -p prism-vision --test perturbations` | ❌ W0 | ⬜ pending |
| 02-03-01 | 03 | 2 | FOUND-03, VISN-03 | T-02-04 | Zero-TOCTOU `sha2::Sha256` verification of bundled `.rten` model bytes (`<= 32 MiB`) prior to `rten::Model::load` | integration | `cargo test -p prism-vision --test quest_ocr_fixtures` | ❌ W0 | ⬜ pending |
| 02-04-01 | 04 | 3 | VISN-03 | T-02-05 | Bounded scroll iterations (`max_scroll_steps`) and zero stuck keys on mid-scroll Stop/Pause/FocusLost | integration | `cargo test -p prism-sim-harness --test quest_log_scan` | ❌ W0 | ⬜ pending |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

---

## Wave 0 Requirements

- [ ] `data/models/text-detection.rten` & `data/models/text-recognition.rten` — verified official weights committed with pinned SHA-256s
- [ ] `data/vision/default_profile.toml` & `data/dictionaries/bss_quests.toml` — declarative schemas & canonical BSS vocabulary
- [ ] `tests/fixtures/hud/manifest.toml` + baseline multi-DPI/day-night/modal PNG fixtures
- [ ] `tests/fixtures/quest_logs/manifest.toml` + multi-frame 8+ quest virtual-scroll PNG fixtures
- [ ] `crates/prism-vision/tests/hud_fixtures.rs` — covers `FOUND-03`, `VISN-02`
- [ ] `crates/prism-vision/tests/perturbations.rs` — covers `FOUND-03`, `VISN-02`
- [ ] `crates/prism-vision/tests/quest_ocr_fixtures.rs` — covers `FOUND-03`, `VISN-03`
- [ ] `crates/prism-sim-harness/tests/quest_log_scan.rs` — covers `VISN-03` (hexagonal scroll coordinator + zero-stuck-key interruption)

---

## Manual-Only Verifications

*All phase behaviors have automated verification.* (Live real-BSS screenshot calibration is staged for Milestone Checkpoint 1 via the drop-in `tests/fixtures/` manifest harness.)

---

## Validation Sign-Off

- [ ] All tasks have `<automated>` verify or Wave 0 dependencies
- [ ] Sampling continuity: no 3 consecutive tasks without automated verify
- [ ] Wave 0 covers all MISSING references
- [ ] No watch-mode flags
- [ ] Feedback latency < 30s
- [ ] `nyquist_compliant: true` set in frontmatter

**Approval:** pending
