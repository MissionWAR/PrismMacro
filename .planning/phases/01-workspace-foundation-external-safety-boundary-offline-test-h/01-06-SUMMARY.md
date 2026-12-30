---
phase: 01-workspace-foundation-external-safety-boundary-offline-test-h
plan: "06"
subsystem: core
tags: [rust, prism-core, config-store, toml, tempfile, atomic-persistence, portable-flag, path-traversal, tdd]

# Dependency graph
requires:
  - phase: 01-workspace-foundation-external-safety-boundary-offline-test-h
    provides: Pure OS-agnostic prism-core crate manifest and root exports (01-04) and prism-protocol AppConfig, CURRENT_CONFIG_SCHEMA_VERSION, IpcError, and IpcErrorCode DTOs (01-03)
provides:
  - Atomic TOML ConfigStore inside pure OS-agnostic prism-core using workspace-pinned toml (1.2.3) and tempfile (3.27.0) with zero Win32, Tauri UI, tokio, or ML/AI direct dependencies
  - Strict 3-tier ProfileRootInputs/resolve_profiles_dir storage precedence (Override > <exe_dir>/portable/profiles/ via regular portable.flag file > %APPDATA%/PrismMacro/profiles/ with XDG_CONFIG_HOME and $HOME/.config fallbacks)
  - Strict profile-name validation (^[A-Za-z0-9_-]{1,64}$ plus case-insensitive Windows reserved DOS device name rejection for CON, PRN, AUX, NUL, COM1-COM9, LPT1-LPT9) and post-join containment checks
  - Crash-atomic profile persistence via tempfile::NamedTempFile::new_in + write_all + flush + as_file().sync_all() + persist(&target) with zero leftover temp files
  - Symlink rejection (symlink_metadata), 1 MiB bounded read cap (MAX_PROFILE_FILE_BYTES + Read::take), schema_version validation with #[serde(default)] forward compatibility, and path-free ConfigError -> IpcError conversion
  - 15 offline TDD integration tests in crates/prism-core/tests/config_store.rs
affects:
  - 01-08-PLAN.md
  - 01-09-PLAN.md
  - 01-10-PLAN.md

# Actuals (#2632) & Plan Commit Ledger (#3968)
actuals:
  tokens: 26000
  basis: touched
  tasks: 3
  commits: 5
plan_head_before: 9657070f0b0d1170265b3c24e13626b869985696
plan_head_after: bb263fd6c4b9c38b0c44380ea2c1b5bb62e20f94

# Tech tracking
tech-stack:
  added:
    - toml@1.2.3
    - tempfile@3.27.0
  patterns:
    - Pure ProfileRootInputs dependency injection for resolve_profiles_dir (avoiding unsafe std::env::set_var in Edition 2024 parallel cargo test runs while preserving ConfigStore::from_environment at runtime)
    - Same-directory atomic write-sync-persist via tempfile::NamedTempFile::new_in(&self.profiles_dir) + write_all + flush + as_file().sync_all() + persist(&target) (Windows MoveFileExW replace-existing safe with automatic Drop cleanup)
    - Defense-in-depth profile path safety combining strict ASCII allowlist + DOS reserved name rejection, parent/filename containment verification, symlink_metadata rejection on load/save/delete, and bounded File::open + Read::take(MAX_PROFILE_FILE_BYTES + 1) reads
    - Path-free ConfigError variants storing only validated profile names, ErrorKind, and non-path diagnostics so From<ConfigError> for IpcError never leaks host usernames or filesystem paths (D-15)

key-files:
  created:
    - crates/prism-core/src/config.rs
    - crates/prism-core/tests/config_store.rs
  modified:
    - crates/prism-core/Cargo.toml
    - crates/prism-core/src/lib.rs
    - Cargo.lock

key-decisions:
  - "Combined symlink_metadata pre-check (reporting exact meta.len() for oversized files) with bounded File::open + Read::take(MAX_PROFILE_FILE_BYTES + 1) in load_profile to close TOCTOU memory exhaustion windows without sacrificing deterministic FileTooLarge error payloads"
  - "Mapped ConfigError::SymlinkRejected and ConfigError::InvalidProfileName to IpcErrorCode::InvalidProfileName, NotFound to ProfileNotFound, Parse/Serialize/UnsupportedSchemaVersion to ConfigParseError, and FileTooLarge/Io/Persist/UnresolvableConfigDir to ConfigIoError with zero host path strings in either message or details"
  - "Kept ConfigStore::from_environment reading APPDATA strictly under #[cfg(windows)] while always reading XDG_CONFIG_HOME and HOME so Linux CI runners resolve XDG/HOME cleanly and offline tests remain 100% isolated via TempDir overrides and ProfileRootInputs"

patterns-established:
  - "3-Tier Storage Precedence Contract (D-01, D-14): Override > <exe_dir>/portable/profiles/ (regular portable.flag file only) > %APPDATA%/PrismMacro/profiles/ (with XDG_CONFIG_HOME / $HOME/.config fallback)"
  - "Atomic Same-Directory TOML Persistence: every save_profile normalizes profile_name, validates schema_version via centralized validate_schema_version, and commits via NamedTempFile::new_in + sync_all + persist"
  - "Zero Host-Path Leakage in IPC Errors: ConfigError omits Path/PathBuf fields entirely so From<ConfigError> for IpcError is statically incapable of disclosing host filesystem paths"

requirements-completed:
  - FOUND-02

coverage:
  - id: D1
    description: "Pure OS-agnostic prism-core manifest adding only workspace-pinned toml and tempfile while inheriting [workspace.lints.clippy] (unwrap_used = deny, disallowed_methods = deny) with zero Win32, Tauri UI, tokio, or ML/AI direct dependencies"
    requirement: FOUND-02
    verification:
      - kind: other
        ref: "cargo clippy --workspace --all-targets -- -D warnings && cargo fmt --check"
        status: pass
      - kind: other
        ref: "source audit crates/prism-core/src/config.rs (zero unwrap/expect/unsafe/std::thread::sleep/fs::write/windows::/tauri::/tokio::)"
        status: pass
    human_judgment: false
  - id: D2
    description: "Strict profile-name allowlist (^[A-Za-z0-9_-]{1,64}$), Windows reserved DOS device name rejection, and 3-tier Override > portable.flag > AppData/XDG/HOME storage precedence via pure ProfileRootInputs"
    requirement: FOUND-02
    verification:
      - kind: unit
        ref: "crates/prism-core/tests/config_store.rs#config_store_accepts_valid_profile_names"
        status: pass
      - kind: unit
        ref: "crates/prism-core/tests/config_store.rs#config_store_rejects_traversal_and_malformed_profile_names"
        status: pass
      - kind: unit
        ref: "crates/prism-core/tests/config_store.rs#config_store_rejects_windows_reserved_device_names"
        status: pass
      - kind: unit
        ref: "crates/prism-core/tests/config_store.rs#config_store_precedence_override_beats_portable_and_standard"
        status: pass
      - kind: unit
        ref: "crates/prism-core/tests/config_store.rs#config_store_precedence_portable_flag_switches_to_portable_profiles"
        status: pass
      - kind: unit
        ref: "crates/prism-core/tests/config_store.rs#config_store_precedence_standard_appdata_xdg_and_home_fallbacks"
        status: pass
    human_judgment: false
  - id: D3
    description: "Atomic TOML ConfigStore CRUD via NamedTempFile::new_in + sync_all + persist, live portable.flag I/O switching, sorted filtered listing, load_or_default/delete semantics, and corrupt/oversized/schema validation with forward compatibility"
    requirement: FOUND-02
    verification:
      - kind: integration
        ref: "crates/prism-core/tests/config_store.rs#config_store_save_and_load_round_trip_creates_dir_and_normalizes_name"
        status: pass
      - kind: integration
        ref: "crates/prism-core/tests/config_store.rs#config_store_atomic_overwrite_replaces_existing_without_temp_files"
        status: pass
      - kind: integration
        ref: "crates/prism-core/tests/config_store.rs#config_store_portable_flag_routes_disk_io_away_from_appdata"
        status: pass
      - kind: integration
        ref: "crates/prism-core/tests/config_store.rs#config_store_list_profiles_sorted_and_filters_non_profile_entries"
        status: pass
      - kind: integration
        ref: "crates/prism-core/tests/config_store.rs#config_store_load_or_default_and_delete_profile_semantics"
        status: pass
      - kind: integration
        ref: "crates/prism-core/tests/config_store.rs#config_store_rejects_corrupt_oversized_and_future_schema_profiles"
        status: pass
    human_judgment: false
  - id: D4
    description: "Security hardening covering sanitized path-free ConfigError -> IpcError conversion, symlink rejection, 25-cycle rapid atomic overwrite cleanliness, and full pure-crate + workspace regression verification"
    requirement: FOUND-02
    verification:
      - kind: unit
        ref: "crates/prism-core/tests/config_store.rs#config_store_ipc_error_conversion_is_sanitized_and_never_leaks_paths"
        status: pass
      - kind: integration
        ref: "crates/prism-core/tests/config_store.rs#config_store_rejects_symlinked_profile_targets"
        status: pass
      - kind: integration
        ref: "crates/prism-core/tests/config_store.rs#config_store_repeated_atomic_overwrites_leave_zero_temp_artifacts"
        status: pass
      - kind: integration
        ref: "cargo test -p prism-ports -p prism-vision -p prism-plugins-api -p prism-protocol -p prism-core && cargo test --workspace"
        status: pass
    human_judgment: false

# Metrics
duration: 4min
completed: 2026-12-30
status: complete
---

# Phase 01 Plan 06: Atomic TOML `ConfigStore` & `portable.flag` Persistence Summary

**Implemented the pure OS-agnostic atomic TOML `ConfigStore` inside `prism-core` (`crates/prism-core/src/config.rs`) with 3-tier `Override` > `portable.flag` > `%APPDATA%/PrismMacro/profiles/` resolution, strict profile-name & Windows DOS reserved-name guards, same-directory `NamedTempFile` + `sync_all` + `persist` writes, symlink and 1 MiB read caps, and path-free `IpcError` conversion, passing all 15 offline TDD tests and strict workspace Clippy checks with zero warnings.**

## Performance

- **Duration:** 4 min
- **Started:** 2026-12-30T23:21:53Z
- **Completed:** 2026-12-30T23:26:14Z
- **Tasks:** 3
- **Files modified:** 5 (2 created, 3 modified)

## TDD Execution Audit (RED -> GREEN -> REFACTOR)

- **Task 1 RED (`6cf1855`):** Added workspace-pinned `toml = { workspace = true }` and `tempfile = { workspace = true }` to `crates/prism-core/Cargo.toml`, created compiling stub `crates/prism-core/src/config.rs`, exported `pub mod config` and all public config symbols from `crates/prism-core/src/lib.rs`, and authored 6 validation + 3-tier precedence tests in `crates/prism-core/tests/config_store.rs`. Verified `cargo test -p prism-core --test config_store` compiled cleanly and failed intentionally on all 6 assertions (`0 passed; 6 failed`, exit code `101`); captured evidence in gitignored `.gsd/tdd-evidence/01-06/task1-red.log`.
- **Task 1 GREEN (`c3423e1`):** Implemented `validate_profile_name`, `is_windows_reserved_device_name`, `resolve_profiles_dir`, and `ConfigStore::from_environment` with zero `unwrap()`, `expect()`, or `unsafe`. Verified 6/6 validation and precedence tests passed.
- **Task 2 RED (`2f43d83`):** Added 6 atomic TOML CRUD tests to `crates/prism-core/tests/config_store.rs` covering round-trip dir creation + name normalization, atomic overwrite with zero temp leakage, live `portable.flag` I/O isolation from `%APPDATA%`, sorted filtered `list_profiles`, `load_or_default`/`delete_profile` semantics, and corrupt/oversized/future-schema/forward-compat cases. Verified `cargo test -p prism-core --test config_store` compiled cleanly and failed on all 6 new CRUD assertions (`6 passed; 6 failed`, exit code `101`); captured evidence in gitignored `.gsd/tdd-evidence/01-06/task2-red.log`.
- **Task 2 GREEN (`7b41fee`):** Implemented `save_profile`, `load_profile`, `load_or_default`, `list_profiles`, `delete_profile`, `profile_path`, `reject_if_symlink`, and centralized `validate_schema_version` using `tempfile::NamedTempFile::new_in(&self.profiles_dir)` + `write_all` + `flush` + `as_file().sync_all()` + `persist(&target)` and bounded `File::open` + `Read::take(MAX_PROFILE_FILE_BYTES + 1)`. Verified 12/12 tests passed.
- **Task 3 REFACTOR (`bb263fd`):** Added 3 hardening tests (`config_store_ipc_error_conversion_is_sanitized_and_never_leaks_paths`, `config_store_rejects_symlinked_profile_targets`, `config_store_repeated_atomic_overwrites_leave_zero_temp_artifacts`), formatted via `cargo fmt`, audited `crates/prism-core/src/config.rs` (`SOURCE_AUDIT_CLEAN`), and verified `cargo test -p prism-core --test config_store` (15/15), `cargo test -p prism-core` (32/32), 5-crate pure regression suite (53/53), `cargo test --workspace` (55/55), `cargo clippy --workspace --all-targets -- -D warnings` (0 warnings), and `cargo fmt --check` (clean).

## Exported `prism-core::config` API Surface

Ready for `01-08` (`prism-sim-harness`) and `01-09` (`src-tauri` `list_profiles` / `load_profile` / `save_profile` IPC commands):

- **Constants:** `APP_DATA_DIR_NAME` (`"PrismMacro"`), `PORTABLE_DIR_NAME` (`"portable"`), `PROFILES_SUBDIR_NAME` (`"profiles"`), `PORTABLE_FLAG_FILENAME` (`"portable.flag"`), `PROFILE_EXTENSION` (`"toml"`), `MAX_PROFILE_NAME_LEN` (`64`), `MAX_PROFILE_FILE_BYTES` (`1_048_576`)
- **Structs:** `ProfileRootInputs`, `ResolvedProfilesRoot`, `ConfigStore`
- **Enums:** `StorageMode` (`Override`, `Portable`, `Standard`), `ConfigError` (implementing `From<ConfigError> for prism_protocol::IpcError`)
- **Functions:** `validate_profile_name(&str) -> Result<(), ConfigError>`, `resolve_profiles_dir(&ProfileRootInputs) -> Result<ResolvedProfilesRoot, ConfigError>`

## Task Commits

Each TDD cycle was committed atomically:

1. **Task 1 (RED): Failing validation & 3-tier precedence tests** - `6cf1855` (`test(01-06): add failing ConfigStore validation and precedence tests`)
2. **Task 1 (GREEN): Implement validation & `portable.flag` precedence** - `c3423e1` (`feat(01-06): implement ConfigStore profile-name guard and portable.flag precedence`)
3. **Task 2 (RED): Failing atomic TOML CRUD tests** - `2f43d83` (`test(01-06): add failing atomic TOML ConfigStore CRUD tests`)
4. **Task 2 (GREEN): Implement atomic TOML `ConfigStore` CRUD** - `7b41fee` (`feat(01-06): implement atomic TOML ConfigStore CRUD with NamedTempFile persist`)
5. **Task 3 (REFACTOR): Harden symlink/IpcError sanitization & verify lints** - `bb263fd` (`refactor(01-06): harden ConfigStore symlink/IpcError sanitization and verify prism-core lints`)

## Files Created/Modified

- `crates/prism-core/Cargo.toml` — Added workspace-pinned `toml = { workspace = true }` and `tempfile = { workspace = true }` while preserving pure-crate isolation and `[lints] workspace = true`.
- `crates/prism-core/src/config.rs` — Atomic TOML `ConfigStore`, 3-tier `resolve_profiles_dir` (`Override` > `portable.flag` `./portable/profiles/` > `%APPDATA%/PrismMacro/profiles/` / XDG / `$HOME/.config`), strict profile-name & DOS reserved device guards, symlink/1 MiB caps, centralized `validate_schema_version`, and path-free `From<ConfigError> for IpcError`.
- `crates/prism-core/src/lib.rs` — Exported `pub mod config;` and re-exported all public `ConfigStore` constants, types, and functions.
- `crates/prism-core/tests/config_store.rs` — 15 offline TDD integration tests running strictly inside `tempfile::TempDir` fixtures with zero mutations to `%APPDATA%` or process-global environment variables.
- `Cargo.lock` — Updated deterministic Cargo lockfile resolving `toml@1.2.3` and `tempfile@3.27.0` for `prism-core`.

## Decisions Made

- **Bounded Read Defense-in-Depth:** Paired `symlink_metadata` size pre-checking with `File::open` + `Read::take(MAX_PROFILE_FILE_BYTES + 1)` in `load_profile` so oversized profile files cannot exhaust memory even under concurrent modification, while still reporting exact `meta.len()` on the fast path.
- **Path-Free `ConfigError` Design:** Excluded `Path`/`PathBuf` fields from every `ConfigError` variant so both `Display` formatting and `From<ConfigError> for IpcError` are statically prevented from leaking host usernames or local directories (`D-15`).
- **Edition 2024 Env-Safe Testing:** Tested all Windows `%APPDATA%`, Linux `$XDG_CONFIG_HOME`, `$HOME/.config`, and `portable.flag` precedence paths through pure `ProfileRootInputs` injection (zero `unsafe` `std::env::set_var` calls), and exercised `ConfigStore::from_environment(Some(override_dir))` inside a `TempDir` sandbox.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 2 - Missing Critical] Staged updated `Cargo.lock` alongside `crates/prism-core/Cargo.toml`**
- **Found during:** Task 1 RED (`cargo test -p prism-core --test config_store`)
- **Issue:** Adding `toml` and `tempfile` to `crates/prism-core/Cargo.toml` updated tracked `Cargo.lock`.
- **Fix:** Committed `Cargo.lock` in Task 1 RED (`6cf1855`) so dual-OS CI and `cargo-deny` resolve deterministically.
- **Files modified:** `Cargo.lock`
- **Verification:** `git status --short` shows zero untracked or dirty Cargo files.
- **Committed in:** `6cf1855`

---

**Total deviations:** 1 auto-fixed (lockfile tracking consistency)
**Impact on plan:** Zero scope creep; strictly preserves locked decisions (`D-01`, `D-06`, `D-08`, `D-14`, `D-15`, `FOUND-02`).

## Issues Encountered

- Initial `cargo fmt --check` flagged 4 multi-line formatting wraps in `crates/prism-core/src/config.rs` and `crates/prism-core/tests/config_store.rs`; resolved immediately via `cargo fmt` and re-verified clean before Task 3 commit (`bb263fd`).

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

- Wave 5 (`01-08` `prism-sim-harness` + `prism-sim` CLI + 12-hour chaos soak) and Wave 6 (`01-09` `src-tauri` `list_profiles` / `load_profile` / `save_profile` commands) can directly import `prism_core::ConfigStore`, `ConfigError`, `StorageMode`, and `validate_profile_name`.
- Wave 6 (`01-10` 3-layer external safety boundary + CI) can validate `prism-core`'s pure-crate isolation with `toml` and `tempfile` in place.

## Self-Check: PASSED

- Verified all 5 created/modified files (`crates/prism-core/Cargo.toml`, `crates/prism-core/src/config.rs`, `crates/prism-core/src/lib.rs`, `crates/prism-core/tests/config_store.rs`, `Cargo.lock`) exist on disk.
- Verified all 5 atomic TDD commits exist in git history (`6cf1855`, `c3423e1`, `2f43d83`, `7b41fee`, `bb263fd`) on branch `gsd/phase-01-workspace-foundation-external-safety-boundary-offline-test-h`, with every `feat(01-06):` commit descending from a `test(01-06):` RED commit.
- Verified `cargo test -p prism-core --test config_store` (15/15 passed), `cargo test -p prism-core` (32/32 passed), `cargo test -p prism-ports -p prism-vision -p prism-plugins-api -p prism-protocol -p prism-core` (53/53 passed), `cargo test --workspace` (55/55 passed), `cargo clippy --workspace --all-targets -- -D warnings` (0 warnings), `cargo fmt --check` (clean), and static source audit on `crates/prism-core/src/config.rs` (`SOURCE_AUDIT_CLEAN`) all exited 0.

---
*Phase: 01-workspace-foundation-external-safety-boundary-offline-test-h*
*Completed: 2026-12-30*
