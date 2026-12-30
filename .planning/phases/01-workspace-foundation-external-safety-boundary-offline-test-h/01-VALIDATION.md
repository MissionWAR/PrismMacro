---
phase: "01"
slug: "workspace-foundation-external-safety-boundary-offline-test-h"
# status lifecycle: draft (seeded by plan-phase) → validated (set by validate-phase §6)
# audit-milestone §5.5 distinguishes NOT-VALIDATED (draft) from PARTIAL (validated + nyquist_compliant: false) (#2117)
status: draft
nyquist_compliant: false
wave_0_complete: false
created: "2026-12-30"
---

# Phase 01 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution.

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | Rust `cargo test` (`rustc 1.100.1`) + `insta 1.49.0` (backend/simulator) & Vitest `5.1.2` + `jsdom 31.3.0` + `@testing-library/react 16.3.3` + `@tauri-apps/api/mocks` (frontend) |
| **Config file** | Root `Cargo.toml`, `.cargo/config.toml`, `clippy.toml`, `deny.toml`, `vitest.config.ts`, `src/test/setup.ts` (none yet — Wave 0 installs) |
| **Quick run command** | `cargo test -p prism-protocol -p prism-ports -p prism-plugins-api -p prism-vision -p prism-core -p prism-sim-harness && pnpm test --run` |
| **Full suite command** | `pnpm typecheck && pnpm test --run && pnpm build && cargo test --workspace && cargo clippy --workspace --all-targets -- -D warnings` |
| **Estimated runtime** | ~20 seconds |

---

## Sampling Rate

- **After every task commit:** Run the task's targeted Rust crate test (`cargo test -p <crate>`) or Vitest file (`pnpm test --run <file>`) — `< 5s`
- **After every plan wave:** Run pure-crate Rust tests + Clippy + `pnpm typecheck && pnpm test --run` — `< 20s`
- **Before `/gsd-verify-work`:** Full suite must be green (`pnpm typecheck && pnpm test --run && pnpm build && cargo test --workspace && cargo clippy --workspace --all-targets -- -D warnings` + `prism-sim` CLI smoke test)
- **Max feedback latency:** 20 seconds

---

## Per-Task Verification Map

| Task ID | Plan | Wave | Requirement | Threat Ref | Secure Behavior | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|------------|-----------------|-----------|-------------------|-------------|--------|
| 01-01-01 | TBD | 1 | FOUND-01 | T-01-01 | External-only crate/API boundary blocks hooks, memory reads, DLL injection, kernel drivers, and v1 ML crates | integration | `cargo test -p prism-sim-harness --test safety_boundaries` | ❌ W0 | ⬜ pending |
| 01-01-02 | TBD | 1 | FOUND-01 | T-01-01 | Workspace Clippy denies `unwrap_used` and `std::thread::sleep` in production crates | static lint | `cargo clippy -p prism-protocol -p prism-ports -p prism-plugins-api -p prism-vision -p prism-core -p prism-sim-harness --all-targets -- -D warnings` | ❌ W0 | ⬜ pending |
| 01-01-03 | TBD | 1 | FOUND-01 | T-01-01 | `deny.toml` v2 isolates `windows` to `prism-platform-win32` and bans prohibited crates/registries | CI / supply-chain | `cargo deny check` (CI: `EmbarkStudios/cargo-deny-action@v2`) | ❌ W0 | ⬜ pending |
| 01-02-01 | TBD | 1 | FOUND-02 | T-01-02 | `SafeInputController` releases all held keys in LIFO order across Stop, Pause, FocusLost, and caught panics | unit | `cargo test -p prism-core safe_input` | ❌ W0 | ⬜ pending |
| 01-02-02 | TBD | 1 | FOUND-02 | T-01-03 | Atomic TOML `ConfigStore` rejects traversal names and writes atomically via `tempfile` + `persist` | unit | `cargo test -p prism-core config_store` | ❌ W0 | ⬜ pending |
| 01-02-03 | TBD | 2 | FOUND-02 | T-01-02 | Deterministic short dry-run trace locked by `insta` JSON golden snapshot | snapshot | `cargo test -p prism-sim-harness --test trace_snapshots` | ❌ W0 | ⬜ pending |
| 01-02-04 | TBD | 2 | FOUND-02 | T-01-02 | 12-hour (`43_200_000 ms`) seeded `VirtualClock` chaos soak completes with 0 stuck keys and deterministic SHA-256 trace hash via `StubGatherStrategy` | soak / integration | `cargo test -p prism-sim-harness --test soak_12h` | ❌ W0 | ⬜ pending |
| 01-02-05 | TBD | 2 | FOUND-02 | — | `prism-sim` CLI runs named scenario and prints canonical JSON timeline | CLI smoke | `cargo run -p prism-sim-harness --bin prism-sim -- --scenario quick-gather` | ❌ W0 | ⬜ pending |
| 01-03-01 | TBD | 2 | FOUND-04 | T-01-04 | `ts-rs` bindings in `src/types/generated/` match `prism-protocol` DTOs with zero CRLF-normalized drift | contract | `cargo test -p prism-protocol ts_bindings_are_up_to_date` | ❌ W0 | ⬜ pending |
| 01-03-02 | TBD | 2 | FOUND-04 | T-01-05 | Thin `src/lib/ipc.ts` wrapper validates typed `Result<T, IpcError>` & `prism://snapshot` / `prism://log` via `mockIPC` | unit (Vitest) | `pnpm test --run src/test/ipc.test.ts` | ❌ W0 | ⬜ pending |
| 01-03-03 | TBD | 2 | FOUND-04 | T-01-05 | 7-section dark-mode desktop shell renders nav sections, dispatches Start/Pause/Stop IPC commands, and caps log ring buffer headlessly | component (Vitest) | `pnpm test --run src/test/App.test.tsx` | ❌ W0 | ⬜ pending |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

---

## Wave 0 Requirements

- [ ] Root `Cargo.toml`, `.cargo/config.toml`, `clippy.toml`, `deny.toml`, `.gitattributes`
- [ ] `crates/prism-sim-harness/tests/safety_boundaries.rs` — covers `FOUND-01` (Layer 1)
- [ ] `crates/prism-sim-harness/tests/trace_snapshots.rs` & `crates/prism-sim-harness/tests/soak_12h.rs` — covers `FOUND-02`
- [ ] `crates/prism-protocol/tests/ts_drift.rs` — covers `FOUND-04` (`ts-rs` drift check)
- [ ] `vitest.config.ts`, `src/test/setup.ts`, `src/test/ipc.test.ts`, `src/test/App.test.tsx` — covers `FOUND-04` (headless UI + `mockIPC`)
- [ ] `.github/workflows/ci.yml` — enforces all 3 safety layers, dual-OS Rust tests, and Vitest on every push/PR

---

## Manual-Only Verifications

All phase behaviors have automated verification.

---

## Validation Sign-Off

- [ ] All tasks have `<automated>` verify or Wave 0 dependencies
- [ ] Sampling continuity: no 3 consecutive tasks without automated verify
- [ ] Wave 0 covers all MISSING references
- [ ] No watch-mode flags
- [ ] Feedback latency < 20s
- [ ] `nyquist_compliant: true` set in frontmatter

**Approval:** pending
