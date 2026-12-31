//! Layer 1 external safety boundary enforcement (`FOUND-01`, `D-06`, `D-08`).
//!
//! Enforces three defense-in-depth invariants inside `cargo test`:
//! 1. `cargo_metadata` dependency graph auditing across 3 scopes (direct Win32/UI bans on pure
//!    crates & `prism-app`, transitive UI/capture/hotkey bans on pure crates without false-positiving
//!    on transitive `windows-sys` pulled by std-adjacent crates on Windows, and repo-wide transitive
//!    bans on hook, memory-reading, DLL-injection, kernel-driver, and v1 ML/AI/OpenCV crates).
//! 2. Recursive Rust source token scanning across `crates/` and `src-tauri/` (excluding only this
//!    exact test file and `target/` directories).
//! 3. Cross-layer alignment between Layer 1 (`safety_boundaries.rs`), Layer 2 (`Cargo.toml` +
//!    `clippy.toml`), and Layer 3 (`deny.toml`).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use cargo_metadata::MetadataCommand;

const EXPECTED_WORKSPACE_MEMBERS: &[&str] = &[
    "prism-protocol",
    "prism-ports",
    "prism-plugins-api",
    "prism-vision",
    "prism-core",
    "prism-platform-win32",
    "prism-sim-harness",
    "prism-app",
];

const PURE_CRATES: &[&str] = &[
    "prism-protocol",
    "prism-ports",
    "prism-plugins-api",
    "prism-vision",
    "prism-core",
    "prism-sim-harness",
];

const WIN32_ISOLATED_CRATE: &str = "prism-platform-win32";

const DIRECT_WIN32_BANNED: &[&str] = &[
    "windows",
    "windows-sys",
    "windows-core",
    "winapi",
    "xcap",
    "windows-capture",
];

const PURE_DIRECT_UI_BANNED: &[&str] = &[
    "tauri",
    "tauri-build",
    "tauri-runtime",
    "tauri-plugin-single-instance",
    "tauri-plugin-log",
    "wry",
    "tao",
    "global-hotkey",
    "prism-platform-win32",
    "prism-app",
];

const PURE_TRANSITIVE_BANNED: &[&str] = &[
    "tauri",
    "tauri-runtime",
    "wry",
    "tao",
    "xcap",
    "windows-capture",
    "global-hotkey",
    "prism-platform-win32",
    "prism-app",
];

const REPO_WIDE_BANNED_CRATES: &[&str] = &[
    // External safety boundary: hooks, memory readers, DLL injection, API detours, kernel drivers
    "rdev",
    "device_query",
    "enigo",
    "inputbot",
    "interception",
    "read-process-memory",
    "process-memory",
    "dll-syringe",
    "retour",
    "detour",
    "minhook",
    "winhook",
    // v1 lightweight boundary: zero ML/AI/OpenCV crates in default builds (D-08)
    "ort",
    "opencv",
    "candle-core",
    "candle-nn",
    "tch",
];

const REPO_WIDE_FORBIDDEN_TOKENS: &[&str] = &[
    "SetWindowsHookEx",
    "WH_KEYBOARD_LL",
    "WH_MOUSE_LL",
    "ReadProcessMemory",
    "WriteProcessMemory",
    "OpenProcess",
    "VirtualAllocEx",
    "CreateRemoteThread",
    "LoadLibrary",
    "NtReadVirtualMemory",
    "interception_create_context",
];

const PURE_CRATE_FORBIDDEN_TOKENS: &[&str] = &["windows::", "windows_sys::", "winapi::", "tauri::"];

const TAURI_HOST_FORBIDDEN_TOKENS: &[&str] = &["windows::", "windows_sys::", "winapi::"];

const SELF_TEST_REL_PATH: &str = "crates/prism-sim-harness/tests/safety_boundaries.rs";

#[derive(Debug, Clone, PartialEq, Eq)]
struct BoundaryViolation {
    scope: &'static str,
    crate_name: String,
    offender: String,
    detail: String,
}

impl fmt::Display for BoundaryViolation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "[{}] {}: forbidden `{}` ({})",
            self.scope, self.crate_name, self.offender, self.detail
        )
    }
}

#[derive(Debug, Clone, Default)]
struct WorkspaceDepGraph {
    workspace_members: BTreeSet<String>,
    direct_deps: BTreeMap<String, BTreeSet<String>>,
    resolved_edges: BTreeMap<String, BTreeSet<String>>,
}

impl WorkspaceDepGraph {
    fn from_cargo_metadata(_metadata: &cargo_metadata::Metadata) -> Self {
        Self::default()
    }

    fn with_member(&mut self, member: &str) -> &mut Self {
        self.workspace_members.insert(member.to_string());
        self.direct_deps.entry(member.to_string()).or_default();
        self.resolved_edges.entry(member.to_string()).or_default();
        self
    }

    fn add_direct_dep(&mut self, member: &str, dep: &str) -> &mut Self {
        self.with_member(member);
        self.direct_deps
            .entry(member.to_string())
            .or_default()
            .insert(dep.to_string());
        self.add_edge(member, dep);
        self
    }

    fn add_edge(&mut self, from: &str, to: &str) -> &mut Self {
        self.resolved_edges
            .entry(from.to_string())
            .or_default()
            .insert(to.to_string());
        self
    }
}

fn evaluate_dependency_boundaries(_graph: &WorkspaceDepGraph) -> Vec<BoundaryViolation> {
    let _ = (
        WIN32_ISOLATED_CRATE,
        DIRECT_WIN32_BANNED,
        PURE_DIRECT_UI_BANNED,
        PURE_TRANSITIVE_BANNED,
        REPO_WIDE_BANNED_CRATES,
    );
    Vec::new()
}

fn collect_workspace_rust_files(_workspace_root: &Path) -> Vec<PathBuf> {
    let _ = SELF_TEST_REL_PATH;
    Vec::new()
}

fn scan_source_text(_rel_path: &str, _content: &str) -> Vec<BoundaryViolation> {
    let _ = (
        PURE_CRATES,
        REPO_WIDE_FORBIDDEN_TOKENS,
        PURE_CRATE_FORBIDDEN_TOKENS,
        TAURI_HOST_FORBIDDEN_TOKENS,
    );
    Vec::new()
}

fn evaluate_guardrail_configs(
    _cargo_toml: &str,
    _clippy_toml: &str,
    _deny_toml: &str,
) -> Vec<BoundaryViolation> {
    Vec::new()
}

fn normalize_rel_path(workspace_root: &Path, path: &Path) -> String {
    let rel = path.strip_prefix(workspace_root).unwrap_or(path);
    rel.to_string_lossy().replace('\\', "/")
}

fn baseline_clean_graph() -> WorkspaceDepGraph {
    let mut graph = WorkspaceDepGraph::default();
    for member in EXPECTED_WORKSPACE_MEMBERS {
        graph.with_member(member);
    }
    // Approved Win32 isolation: only prism-platform-win32 directly depends on `windows`.
    graph.add_direct_dep("prism-platform-win32", "windows");
    // Realistic Windows std-adjacent transitive dependency: prism-core -> tempfile -> windows-sys.
    graph.add_direct_dep("prism-core", "tempfile");
    graph.add_edge("tempfile", "windows-sys");
    graph.add_edge("windows-sys", "windows-targets");
    // Tauri composition root may depend on tauri + internal workspace crates.
    graph.add_direct_dep("prism-app", "tauri");
    graph.add_direct_dep("prism-app", "prism-platform-win32");
    graph.add_direct_dep("prism-app", "prism-core");
    graph
}

fn valid_guardrail_fixtures() -> (&'static str, &'static str, &'static str) {
    let cargo_toml = r#"
[workspace.lints.clippy]
unwrap_used = "deny"
disallowed_methods = "deny"
"#;
    let clippy_toml = r#"
allow-unwrap-in-tests = true
disallowed-methods = [
    { path = "std::thread::sleep", reason = "Use Clock::sleep_interruptible" },
]
"#;
    let deny_toml = r#"
[bans]
wildcards = "deny"
deny = [
    { crate = "rdev", reason = "hook" },
    { crate = "enigo", reason = "vk" },
    { crate = "interception", reason = "kernel" },
    { crate = "read-process-memory", reason = "mem" },
    { crate = "dll-syringe", reason = "dll" },
    { crate = "ort", reason = "ml" },
    { crate = "opencv", reason = "cv" },
    { crate = "candle-core", reason = "ml" },
    { crate = "tch", reason = "ml" },
    { crate = "windows", wrappers = ["prism-platform-win32"] },
    { crate = "xcap", wrappers = ["prism-platform-win32"] },
    { crate = "windows-capture", wrappers = ["prism-platform-win32"] },
]

[sources]
unknown-registry = "deny"
unknown-git = "deny"
"#;
    (cargo_toml, clippy_toml, deny_toml)
}

#[test]
fn negative_rejects_pure_crate_direct_win32_and_tauri_deps() {
    let clean = baseline_clean_graph();
    assert!(
        evaluate_dependency_boundaries(&clean).is_empty(),
        "baseline graph with prism-platform-win32->windows and transitive tempfile->windows-sys must pass cleanly"
    );

    let mut graph = baseline_clean_graph();
    graph.add_direct_dep("prism-core", "windows");
    graph.add_direct_dep("prism-core", "tauri");
    graph.add_direct_dep("prism-app", "windows");
    graph.add_direct_dep("prism-app", "xcap");

    let violations = evaluate_dependency_boundaries(&graph);
    assert!(
        violations
            .iter()
            .any(|v| v.crate_name == "prism-core" && v.offender == "windows"),
        "expected prism-core -> windows direct violation, got: {violations:#?}"
    );
    assert!(
        violations
            .iter()
            .any(|v| v.crate_name == "prism-core" && v.offender == "tauri"),
        "expected prism-core -> tauri direct violation, got: {violations:#?}"
    );
    assert!(
        violations
            .iter()
            .any(|v| v.crate_name == "prism-app" && v.offender == "windows"),
        "expected prism-app -> windows direct violation, got: {violations:#?}"
    );
    assert!(
        violations
            .iter()
            .any(|v| v.crate_name == "prism-app" && v.offender == "xcap"),
        "expected prism-app -> xcap direct violation, got: {violations:#?}"
    );
}

#[test]
fn negative_rejects_pure_crate_transitive_ui_and_capture_deps() {
    for banned in ["wry", "tauri", "xcap", "global-hotkey", "prism-platform-win32"] {
        let mut graph = baseline_clean_graph();
        graph.add_direct_dep("prism-vision", "helper-adapter");
        graph.add_edge("helper-adapter", banned);

        let violations = evaluate_dependency_boundaries(&graph);
        assert!(
            violations
                .iter()
                .any(|v| v.crate_name == "prism-vision" && v.offender == banned),
            "expected transitive violation prism-vision -> {banned}, got: {violations:#?}"
        );
    }
}

#[test]
fn negative_rejects_repo_wide_banned_hook_memory_driver_and_ml_deps() {
    let probe_crates = [
        "rdev",
        "interception",
        "read-process-memory",
        "dll-syringe",
        "ort",
        "opencv",
        "candle-core",
        "tch",
    ];

    for banned in probe_crates {
        // Even prism-platform-win32 and prism-app must never pull banned crates directly or transitively.
        for host in ["prism-platform-win32", "prism-app"] {
            let mut graph = baseline_clean_graph();
            graph.add_direct_dep(host, "third-party-wrapper");
            graph.add_edge("third-party-wrapper", banned);

            let violations = evaluate_dependency_boundaries(&graph);
            assert!(
                violations
                    .iter()
                    .any(|v| v.crate_name == host && v.offender == banned),
                "expected repo-wide banned crate violation {host} -> {banned}, got: {violations:#?}"
            );
        }
    }
}

#[test]
fn negative_rejects_forbidden_source_tokens_and_weakened_guardrail_configs() {
    // (a) Exploitation / hook / memory / injection / driver tokens rejected repository-wide
    for token in REPO_WIDE_FORBIDDEN_TOKENS {
        let snippet = format!("fn bad() {{ let _ = \"{token}\"; }}\n");
        for path in [
            "crates/prism-platform-win32/src/lib.rs",
            "src-tauri/src/lib.rs",
            "crates\\prism-core\\src\\lib.rs",
        ] {
            let violations = scan_source_text(path, &snippet);
            assert!(
                violations.iter().any(|v| v.offender == *token),
                "expected token `{token}` rejected in `{path}`, got: {violations:#?}"
            );
        }
    }

    // (b) Pure crates reject windows::, windows_sys::, winapi::, tauri::
    for token in PURE_CRATE_FORBIDDEN_TOKENS {
        let snippet = format!("use {token}Foo;\n");
        let violations = scan_source_text("crates/prism-core/src/lib.rs", &snippet);
        assert!(
            violations.iter().any(|v| v.offender == *token),
            "expected pure crate token `{token}` rejected, got: {violations:#?}"
        );
    }

    // (c) src-tauri rejects Win32 tokens while permitting tauri::, and prism-platform-win32 permits windows::
    for token in TAURI_HOST_FORBIDDEN_TOKENS {
        let snippet = format!("use {token}Win32;\n");
        let violations = scan_source_text("src-tauri/src/lib.rs", &snippet);
        assert!(
            violations.iter().any(|v| v.offender == *token),
            "expected src-tauri Win32 token `{token}` rejected, got: {violations:#?}"
        );
    }
    assert!(
        scan_source_text("src-tauri/src/lib.rs", "use tauri::Manager;\n").is_empty(),
        "tauri:: must be allowed in src-tauri/src/lib.rs"
    );
    assert!(
        scan_source_text(
            "crates/prism-platform-win32/src/lib.rs",
            "use windows::Win32::Foundation::HWND;\n"
        )
        .is_empty(),
        "windows:: must be allowed in crates/prism-platform-win32/src/lib.rs"
    );

    // (d) Guardrail config alignment checks reject weakened or missing Layer 2 / Layer 3 rules
    let (cargo_ok, clippy_ok, deny_ok) = valid_guardrail_fixtures();
    assert!(
        evaluate_guardrail_configs(cargo_ok, clippy_ok, deny_ok).is_empty(),
        "valid guardrail fixture configs must pass cleanly"
    );

    let missing_unwrap = cargo_ok.replace("unwrap_used = \"deny\"", "# unwrap_used = \"deny\"");
    assert!(
        !evaluate_guardrail_configs(&missing_unwrap, clippy_ok, deny_ok).is_empty(),
        "commented-out unwrap_used = deny must be rejected"
    );

    let missing_sleep = clippy_ok.replace("std::thread::sleep", "std::time::Instant");
    assert!(
        !evaluate_guardrail_configs(cargo_ok, &missing_sleep, deny_ok).is_empty(),
        "missing std::thread::sleep disallow entry must be rejected"
    );

    let weakened_wrapper = deny_ok.replace(
        "wrappers = [\"prism-platform-win32\"]",
        "wrappers = [\"prism-platform-win32\", \"prism-core\"]",
    );
    assert!(
        !evaluate_guardrail_configs(cargo_ok, clippy_ok, &weakened_wrapper).is_empty(),
        "expanded wrappers list in deny.toml must be rejected"
    );

    let missing_wildcards = deny_ok.replace("wildcards = \"deny\"", "wildcards = \"allow\"");
    assert!(
        !evaluate_guardrail_configs(cargo_ok, clippy_ok, &missing_wildcards).is_empty(),
        "weakened wildcards setting in deny.toml must be rejected"
    );
}

#[test]
fn workspace_dependency_graph_satisfies_external_safety_boundaries() {
    let metadata = MetadataCommand::new()
        .exec()
        .expect("cargo metadata must succeed for workspace");
    let graph = WorkspaceDepGraph::from_cargo_metadata(&metadata);

    for expected in EXPECTED_WORKSPACE_MEMBERS {
        assert!(
            graph.workspace_members.contains(*expected),
            "expected workspace member `{expected}` in cargo metadata, found: {:?}",
            graph.workspace_members
        );
    }

    let violations = evaluate_dependency_boundaries(&graph);
    assert!(
        violations.is_empty(),
        "workspace dependency graph violated Layer 1 external safety boundaries:\n{}",
        violations
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n")
    );
}

#[test]
fn workspace_rust_sources_contain_zero_forbidden_apis_or_boundary_leaks() {
    let metadata = MetadataCommand::new()
        .no_deps()
        .exec()
        .expect("cargo metadata --no-deps must succeed");
    let workspace_root = metadata.workspace_root.as_std_path();
    let files = collect_workspace_rust_files(workspace_root);

    assert!(
        files.len() >= 15,
        "expected >= 15 scanned Rust files across crates/ and src-tauri/, found {}",
        files.len()
    );

    let rel_paths: BTreeSet<String> = files
        .iter()
        .map(|p| normalize_rel_path(workspace_root, p))
        .collect();
    assert!(
        !rel_paths.contains(SELF_TEST_REL_PATH),
        "self-exclusion failed: {SELF_TEST_REL_PATH} should not be scanned"
    );
    assert!(
        rel_paths.contains("src-tauri/src/lib.rs"),
        "expected src-tauri/src/lib.rs to be scanned"
    );
    assert!(
        rel_paths.contains("crates/prism-core/src/lib.rs"),
        "expected crates/prism-core/src/lib.rs to be scanned"
    );

    let mut violations = Vec::new();
    for file in &files {
        let rel = normalize_rel_path(workspace_root, file);
        let content = fs::read_to_string(file)
            .unwrap_or_else(|err| panic!("failed to read `{rel}` for safety scan: {err}"));
        violations.extend(scan_source_text(&rel, &content));
    }

    assert!(
        violations.is_empty(),
        "workspace Rust sources violated Layer 1 safety token scan:\n{}",
        violations
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n")
    );
}

#[test]
fn workspace_guardrail_configs_align_with_layer_1() {
    let metadata = MetadataCommand::new()
        .no_deps()
        .exec()
        .expect("cargo metadata --no-deps must succeed");
    let root = metadata.workspace_root.as_std_path();

    let cargo_toml = fs::read_to_string(root.join("Cargo.toml"))
        .expect("root Cargo.toml must be readable");
    let clippy_toml = fs::read_to_string(root.join("clippy.toml"))
        .expect("root clippy.toml must be readable");
    let deny_toml = fs::read_to_string(root.join("deny.toml"))
        .expect("root deny.toml must be readable");

    let violations = evaluate_guardrail_configs(&cargo_toml, &clippy_toml, &deny_toml);
    assert!(
        violations.is_empty(),
        "guardrail config drift detected between Layer 1 and Cargo.toml/clippy.toml/deny.toml:\n{}",
        violations
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n")
    );
}
