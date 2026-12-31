---
phase: 01
review: 01-REVIEW.md
titles: json
findings:
  - id: CR-01
    severity: critical
    disposition: fixed
    title: "`deny.toml` `windows` wrapper rule fails Layer 3 `cargo-deny check` in CI"
  - id: CR-02
    severity: critical
    disposition: fixed
    title: "Uncaught panic in `MacroSupervisor::worker_loop` leaves held keys stuck and permanently kills the worker thread"
  - id: CR-03
    severity: critical
    disposition: fixed
    title: "100% CPU busy-spin and unbounded `prism://log` IPC flood when `auto_pause_on_focus_loss == false` and game window is absent/unfocused"
  - id: WR-01
    severity: warning
    disposition: fixed
    title: "Out-of-order snapshot delivery in `MacroSupervisor` and stale response stomping in `macroStore`"
  - id: WR-02
    severity: warning
    disposition: fixed
    title: "TOCTOU race in `MacroSupervisor::pause_macro()` can overwrite `SignalState::Stopped` with `SignalState::Paused`"
  - id: WR-03
    severity: warning
    disposition: fixed
    title: "Default gather strategy ID mismatch between `prism-protocol` and `prism-plugins-api`"
  - id: WR-04
    severity: warning
    disposition: fixed
    title: "`SafeInputController::key_up_tracked` and `mouse_up_tracked` drop ledger entry before driver release succeeds"
  - id: WR-05
    severity: warning
    disposition: fixed
    title: "`ConfigStore` accepts non-finite and non-positive `base_movespeed`, breaking JSON IPC numeric contract"
  - id: WR-06
    severity: warning
    disposition: fixed
    title: "Layer 1 `safety_boundaries.rs` fails open if new workspace crates are added in later phases"
  - id: WR-07
    severity: warning
    disposition: fixed
    title: "`LogStream` `Warn` severity badge uses reserved primary accent fill (`variant=\"default\"`)"
  - id: IN-01
    severity: info
    disposition: open
    title: "`tracing::warn!` / `tracing::error!` calls are silently dropped at runtime"
  - id: IN-02
    severity: info
    disposition: open
    title: "`MacroSupervisor::new` silently falls back on corrupt `default.toml` without warning"
  - id: IN-03
    severity: info
    disposition: open
    title: "Dead intermediate assignment to `LifecycleState::Stopping` in `EngineRunner::stop()`"
  - id: IN-04
    severity: info
    disposition: open
    title: "`LogStream` uses array index in React keys and omits tail-pinning"
  - id: IN-05
    severity: info
    disposition: open
    title: "Minor hydration fallback label, CLI flag handling, and unused crate dependencies"
open: 5
total: 15
recorded: 2026-12-31T01:14:22.233Z
---

# Phase 01: Code Review Disposition

# Phase 01 Code Review Disposition

| Finding | Severity | Disposition | Source |
|---------|----------|-------------|--------|
| CR-01 | critical | fixed | 01-REVIEW-FIX.md |
| CR-02 | critical | fixed | 01-REVIEW-FIX.md |
| CR-03 | critical | fixed | 01-REVIEW-FIX.md |
| WR-01 | warning | fixed | 01-REVIEW-FIX.md |
| WR-02 | warning | fixed | 01-REVIEW-FIX.md |
| WR-03 | warning | fixed | 01-REVIEW-FIX.md |
| WR-04 | warning | fixed | 01-REVIEW-FIX.md |
| WR-05 | warning | fixed | 01-REVIEW-FIX.md |
| WR-06 | warning | fixed | 01-REVIEW-FIX.md |
| WR-07 | warning | fixed | 01-REVIEW-FIX.md |
| IN-01 | info | open | - |
| IN-02 | info | open | - |
| IN-03 | info | open | - |
| IN-04 | info | open | - |
| IN-05 | info | open | - |

Dispositions: `open` (recorded, not yet triaged), `fixed`, `skipped`, `deferred`.
Set `deferred` by hand and put the reason in the Source cell; both are preserved. A `|` in the reason is kept as prose and escaped on the next run.
Re-running the gate keeps every row it can. A row the current review no longer reports is kept and its Source cell flagged, so a finding does not leave this record silently. ONE exception: when a finding id is REUSED by a different finding, the earlier decision cannot keep a row — the id is taken — and it is dropped. A RECORDED decision (anything but `open`) is named on the console when that happens; a row still at `open` is replaced silently, because `open` records no decision to lose.
Run `/gsd-code-review 01 --fix` to resolve Critical and Warning findings before Phase 1 closeout.
