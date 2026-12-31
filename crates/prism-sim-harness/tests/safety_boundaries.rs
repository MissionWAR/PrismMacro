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

use std::collections::{BTreeMap, BTreeSet, VecDeque};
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
const OCR_ISOLATED_CRATE: &str = "prism-vision";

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

const OCR_ONLY_FORBIDDEN_TOKENS: &[&str] = &["ocrs::", "rten::"];

const SELF_TEST_REL_PATH: &str = "crates/prism-sim-harness/tests/safety_boundaries.rs";

const DENY_STRICT_WRAPPER_CRATES: &[&str] = &["xcap", "windows-capture"];

const DENY_OCRS_ALLOWED_WRAPPERS: &[&str] = &[OCR_ISOLATED_CRATE];

const DENY_RTEN_ALLOWED_WRAPPERS: &[&str] = &[OCR_ISOLATED_CRATE, "ocrs"];

const DENY_WINDOWS_ALLOWED_WRAPPERS: &[&str] = &[
    WIN32_ISOLATED_CRATE,
    "tao",
    "tauri",
    "tauri-runtime",
    "tauri-runtime-wry",
    "webview2-com",
    "webview2-com-sys",
    "wry",
];

const DENY_REQUIRED_BANNED_CRATES: &[&str] = &[
    "rdev",
    "enigo",
    "interception",
    "read-process-memory",
    "dll-syringe",
    "ort",
    "opencv",
    "candle-core",
    "tch",
];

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
    fn from_cargo_metadata(metadata: &cargo_metadata::Metadata) -> Self {
        let mut graph = Self::default();
        let id_to_name: BTreeMap<&cargo_metadata::PackageId, String> = metadata
            .packages
            .iter()
            .map(|pkg| (&pkg.id, pkg.name.to_string()))
            .collect();

        for pkg in metadata.workspace_packages() {
            let member_name = pkg.name.to_string();
            graph.workspace_members.insert(member_name.clone());
            let direct = graph.direct_deps.entry(member_name.clone()).or_default();
            for dep in &pkg.dependencies {
                direct.insert(dep.name.clone());
            }
            graph.resolved_edges.entry(member_name).or_default();
        }

        if let Some(resolve) = &metadata.resolve {
            for node in &resolve.nodes {
                let Some(from_name) = id_to_name.get(&node.id) else {
                    continue;
                };
                let edges = graph.resolved_edges.entry(from_name.clone()).or_default();
                for dep in &node.deps {
                    if let Some(to_name) = id_to_name.get(&dep.pkg) {
                        edges.insert(to_name.clone());
                    }
                }
                for dep_id in &node.dependencies {
                    if let Some(to_name) = id_to_name.get(dep_id) {
                        edges.insert(to_name.clone());
                    }
                }
            }
        }

        graph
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

    fn transitive_deps(&self, root: &str) -> BTreeSet<String> {
        let mut visited = BTreeSet::new();
        let mut queue = VecDeque::new();

        if let Some(direct) = self.direct_deps.get(root) {
            for dep in direct {
                if visited.insert(dep.clone()) {
                    queue.push_back(dep.clone());
                }
            }
        }
        if let Some(edges) = self.resolved_edges.get(root) {
            for dep in edges {
                if visited.insert(dep.clone()) {
                    queue.push_back(dep.clone());
                }
            }
        }

        while let Some(current) = queue.pop_front() {
            if let Some(next_edges) = self.resolved_edges.get(&current) {
                for dep in next_edges {
                    if visited.insert(dep.clone()) {
                        queue.push_back(dep.clone());
                    }
                }
            }
        }

        visited
    }
}

fn evaluate_dependency_boundaries(graph: &WorkspaceDepGraph) -> Vec<BoundaryViolation> {
    let mut violations = Vec::new();

    for member in &graph.workspace_members {
        let is_pure = PURE_CRATES.contains(&member.as_str());
        let is_tauri_host = member == "prism-app";
        let is_win32_isolated = member == WIN32_ISOLATED_CRATE;

        if !is_pure && !is_tauri_host && !is_win32_isolated {
            violations.push(BoundaryViolation {
                scope: "unclassified-workspace-member",
                crate_name: member.clone(),
                offender: member.clone(),
                detail: "every workspace member must be explicitly classified in safety_boundaries.rs (PURE_CRATES, WIN32_ISOLATED_CRATE, or prism-app) so new crates never fail open".to_string(),
            });
        }

        // Scope 1: direct Win32 bans (pure crates + prism-app) and direct UI bans (pure crates)
        if let Some(direct) = graph.direct_deps.get(member) {
            if is_pure || is_tauri_host {
                for dep in direct {
                    if DIRECT_WIN32_BANNED.contains(&dep.as_str()) {
                        violations.push(BoundaryViolation {
                            scope: "direct-win32-isolation",
                            crate_name: member.clone(),
                            offender: dep.clone(),
                            detail: format!(
                                "only `{WIN32_ISOLATED_CRATE}` may directly depend on approved Win32 crates (D-08)"
                            ),
                        });
                    }
                }
            }

            if is_pure {
                for dep in direct {
                    if PURE_DIRECT_UI_BANNED.contains(&dep.as_str()) {
                        violations.push(BoundaryViolation {
                            scope: "pure-direct-ui-isolation",
                            crate_name: member.clone(),
                            offender: dep.clone(),
                            detail: "pure OS-independent crates must not directly depend on Tauri UI, capture, hotkey, or Win32 adapter crates (D-08)".to_string(),
                        });
                    }
                }
            }
        }

        let reachable = graph.transitive_deps(member);

        // Scope 2: transitive UI/capture/hotkey/Win32-adapter bans on pure crates
        // Deliberately permits transitive `windows-sys`/`windows-targets` from tempfile/rand/tracing on Windows.
        if is_pure {
            for dep in &reachable {
                if PURE_TRANSITIVE_BANNED.contains(&dep.as_str()) {
                    violations.push(BoundaryViolation {
                        scope: "pure-transitive-ui-capture-isolation",
                        crate_name: member.clone(),
                        offender: dep.clone(),
                        detail: "pure OS-independent crates must not transitively depend on Tauri UI, capture, hotkey, or Win32 adapter crates (D-08)".to_string(),
                    });
                }
            }
        }

        // Scope 3: repository-wide transitive ban on hook, memory, injection, driver, and v1 ML/CV crates
        for dep in &reachable {
            if REPO_WIDE_BANNED_CRATES.contains(&dep.as_str()) {
                violations.push(BoundaryViolation {
                    scope: "repo-wide-banned-crate",
                    crate_name: member.clone(),
                    offender: dep.clone(),
                    detail: "hook, memory-reading, DLL-injection, kernel-driver, and v1 ML/AI/OpenCV crates are forbidden workspace-wide (FOUND-01, D-08)".to_string(),
                });
            }
        }
    }

    // Scope 4: strict incoming-edge isolation for pure-Rust OCR crates (`ocrs` -> prism-vision only,
    // `rten` -> prism-vision or ocrs only), matching cargo-deny `wrappers` semantics (D-08, T-02-04).
    let mut all_sources: BTreeSet<&str> = BTreeSet::new();
    for src in graph.direct_deps.keys() {
        all_sources.insert(src.as_str());
    }
    for src in graph.resolved_edges.keys() {
        all_sources.insert(src.as_str());
    }

    for from_crate in all_sources {
        let mut outgoing: BTreeSet<&str> = BTreeSet::new();
        if let Some(direct) = graph.direct_deps.get(from_crate) {
            for dep in direct {
                outgoing.insert(dep.as_str());
            }
        }
        if let Some(edges) = graph.resolved_edges.get(from_crate) {
            for dep in edges {
                outgoing.insert(dep.as_str());
            }
        }

        if outgoing.contains("ocrs") && !DENY_OCRS_ALLOWED_WRAPPERS.contains(&from_crate) {
            violations.push(BoundaryViolation {
                scope: "ocr-crate-isolation",
                crate_name: from_crate.to_string(),
                offender: "ocrs".to_string(),
                detail: format!(
                    "only `{OCR_ISOLATED_CRATE}` may depend on `ocrs` (D-08, T-02-04)"
                ),
            });
        }

        if outgoing.contains("rten") && !DENY_RTEN_ALLOWED_WRAPPERS.contains(&from_crate) {
            violations.push(BoundaryViolation {
                scope: "ocr-crate-isolation",
                crate_name: from_crate.to_string(),
                offender: "rten".to_string(),
                detail: format!(
                    "only `{OCR_ISOLATED_CRATE}` and `ocrs` may depend on `rten` (D-08, T-02-04)"
                ),
            });
        }
    }

    violations
}

fn collect_workspace_rust_files(workspace_root: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for root_dir in ["crates", "src-tauri"] {
        let dir = workspace_root.join(root_dir);
        if dir.is_dir() {
            walk_rust_files(workspace_root, &dir, &mut files);
        }
    }
    files.sort();
    files
}

fn walk_rust_files(workspace_root: &Path, dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if let Some(name) = path.file_name().and_then(|n| n.to_str())
                && matches!(name, "target" | "node_modules")
            {
                continue;
            }
            walk_rust_files(workspace_root, &path, out);
        } else if path.extension().and_then(|ext| ext.to_str()) == Some("rs") {
            let rel = normalize_rel_path(workspace_root, &path);
            if rel != SELF_TEST_REL_PATH {
                out.push(path);
            }
        }
    }
}

fn contains_crate_namespace(line: &str, token: &str) -> bool {
    let mut search_from = 0;
    while let Some(rel_idx) = line[search_from..].find(token) {
        let idx = search_from + rel_idx;
        let prefix = &line[..idx];
        let prev_char = prefix.chars().next_back();
        let is_ident_boundary =
            !matches!(prev_char, Some(ch) if ch.is_ascii_alphanumeric() || ch == '_');
        let is_std_os_windows = token == "windows::" && prefix.ends_with("std::os::");
        if is_ident_boundary && !is_std_os_windows {
            return true;
        }
        search_from = idx + token.len();
    }
    false
}

fn scan_source_text(rel_path: &str, content: &str) -> Vec<BoundaryViolation> {
    let normalized = rel_path.replace('\\', "/");
    let is_pure = PURE_CRATES
        .iter()
        .any(|crate_name| normalized.starts_with(&format!("crates/{crate_name}/")));
    let is_tauri_host = normalized.starts_with("src-tauri/");
    let is_ocr_isolated = normalized.starts_with(&format!("crates/{OCR_ISOLATED_CRATE}/"));

    let mut violations = Vec::new();

    for (index, line) in content.lines().enumerate() {
        let line_no = index + 1;

        for token in REPO_WIDE_FORBIDDEN_TOKENS {
            if line.contains(token) {
                violations.push(BoundaryViolation {
                    scope: "repo-wide-source-token",
                    crate_name: format!("{normalized}:{line_no}"),
                    offender: (*token).to_string(),
                    detail: "forbidden hook, memory-reading, DLL-injection, or kernel-driver API token (FOUND-01)".to_string(),
                });
            }
        }

        if is_pure {
            for token in PURE_CRATE_FORBIDDEN_TOKENS {
                if contains_crate_namespace(line, token) {
                    violations.push(BoundaryViolation {
                        scope: "pure-crate-source-token",
                        crate_name: format!("{normalized}:{line_no}"),
                        offender: (*token).to_string(),
                        detail: "pure OS-independent crate must not reference Win32 or Tauri namespaces (D-08)".to_string(),
                    });
                }
            }
        }

        if is_tauri_host {
            for token in TAURI_HOST_FORBIDDEN_TOKENS {
                if contains_crate_namespace(line, token) {
                    violations.push(BoundaryViolation {
                        scope: "tauri-host-source-token",
                        crate_name: format!("{normalized}:{line_no}"),
                        offender: (*token).to_string(),
                        detail: "src-tauri must delegate Win32 APIs through prism-platform-win32 rather than importing Win32 namespaces directly (D-08)".to_string(),
                    });
                }
            }
        }

        if !is_ocr_isolated {
            for token in OCR_ONLY_FORBIDDEN_TOKENS {
                if contains_crate_namespace(line, token) {
                    violations.push(BoundaryViolation {
                        scope: "ocr-source-token",
                        crate_name: format!("{normalized}:{line_no}"),
                        offender: (*token).to_string(),
                        detail: format!(
                            "only `{OCR_ISOLATED_CRATE}` may reference `ocrs::` or `rten::` namespaces (D-08, T-02-04)"
                        ),
                    });
                }
            }
        }
    }

    violations
}

fn strip_toml_comment(line: &str) -> &str {
    let mut in_quotes = false;
    let mut escaped = false;
    for (idx, ch) in line.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match ch {
            '\\' if in_quotes => escaped = true,
            '"' => in_quotes = !in_quotes,
            '#' if !in_quotes => return &line[..idx],
            _ => {}
        }
    }
    line
}

fn compact_ws(input: &str) -> String {
    input.chars().filter(|ch| !ch.is_whitespace()).collect()
}

fn parse_sections(toml_text: &str) -> BTreeMap<String, Vec<String>> {
    let mut sections: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut current = String::new();

    for raw_line in toml_text.lines() {
        let active = strip_toml_comment(raw_line).trim();
        if active.is_empty() {
            continue;
        }
        if active.starts_with('[') && active.ends_with(']') {
            current = active.to_string();
            sections.entry(current.clone()).or_default();
        } else {
            sections
                .entry(current.clone())
                .or_default()
                .push(active.to_string());
        }
    }

    sections
}

fn has_exact_kv(lines: &[String], key: &str, value: &str) -> bool {
    let expected = format!("{}={}", compact_ws(key), compact_ws(value));
    lines.iter().any(|line| compact_ws(line) == expected)
}

fn extract_deny_wrappers(bans_lines: &[String], target_crate: &str) -> Option<Vec<String>> {
    let joined = compact_ws(&bans_lines.join(""));
    let crate_needle = format!("crate=\"{target_crate}\"");
    let mut search_from = 0;

    while let Some(rel_start) = joined[search_from..].find('{') {
        let start = search_from + rel_start;
        let Some(rel_end) = joined[start..].find('}') else {
            break;
        };
        let end = start + rel_end;
        let entry = &joined[start + 1..end];
        if entry.contains(&crate_needle) {
            let wrappers_key = "wrappers=[";
            let w_start = entry.find(wrappers_key)? + wrappers_key.len();
            let w_end = w_start + entry[w_start..].find(']')?;
            let list_body = &entry[w_start..w_end];
            let mut wrappers = Vec::new();
            for item in list_body.split(',') {
                let trimmed = item.trim();
                if trimmed.is_empty() {
                    continue;
                }
                let unquoted = trimmed.strip_prefix('"')?.strip_suffix('"')?;
                wrappers.push(unquoted.to_string());
            }
            return Some(wrappers);
        }
        search_from = end + 1;
    }

    None
}

fn evaluate_guardrail_configs(
    cargo_toml: &str,
    clippy_toml: &str,
    deny_toml: &str,
) -> Vec<BoundaryViolation> {
    let mut violations = Vec::new();

    // Layer 2a: Root Cargo.toml workspace clippy lints
    let cargo_sections = parse_sections(cargo_toml);
    let clippy_lints = cargo_sections
        .get("[workspace.lints.clippy]")
        .map(Vec::as_slice)
        .unwrap_or(&[]);

    if !has_exact_kv(clippy_lints, "unwrap_used", "\"deny\"") {
        violations.push(BoundaryViolation {
            scope: "layer2-cargo-lints",
            crate_name: "Cargo.toml".to_string(),
            offender: "unwrap_used = \"deny\"".to_string(),
            detail: "missing active unwrap_used = \"deny\" under [workspace.lints.clippy] (D-06)"
                .to_string(),
        });
    }
    if !has_exact_kv(clippy_lints, "disallowed_methods", "\"deny\"") {
        violations.push(BoundaryViolation {
            scope: "layer2-cargo-lints",
            crate_name: "Cargo.toml".to_string(),
            offender: "disallowed_methods = \"deny\"".to_string(),
            detail:
                "missing active disallowed_methods = \"deny\" under [workspace.lints.clippy] (D-06)"
                    .to_string(),
        });
    }

    // Layer 2b: Root clippy.toml disallows std::thread::sleep
    let clippy_active_lines: Vec<String> = clippy_toml
        .lines()
        .map(|l| strip_toml_comment(l).trim().to_string())
        .filter(|l| !l.is_empty())
        .collect();
    let has_disallowed_sleep = clippy_active_lines
        .iter()
        .any(|line| compact_ws(line).contains("path=\"std::thread::sleep\""));
    if !has_disallowed_sleep {
        violations.push(BoundaryViolation {
            scope: "layer2-clippy-config",
            crate_name: "clippy.toml".to_string(),
            offender: "std::thread::sleep".to_string(),
            detail: "clippy.toml must actively disallow std::thread::sleep (D-06)".to_string(),
        });
    }

    // Layer 3: Root deny.toml supply-chain & crate-isolation policy
    let deny_sections = parse_sections(deny_toml);
    let bans_lines = deny_sections
        .get("[bans]")
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    let sources_lines = deny_sections
        .get("[sources]")
        .map(Vec::as_slice)
        .unwrap_or(&[]);

    if !has_exact_kv(bans_lines, "wildcards", "\"deny\"") {
        violations.push(BoundaryViolation {
            scope: "layer3-deny-config",
            crate_name: "deny.toml".to_string(),
            offender: "wildcards = \"deny\"".to_string(),
            detail: "deny.toml [bans] must enforce wildcards = \"deny\" (D-06)".to_string(),
        });
    }
    if !has_exact_kv(sources_lines, "unknown-registry", "\"deny\"") {
        violations.push(BoundaryViolation {
            scope: "layer3-deny-config",
            crate_name: "deny.toml".to_string(),
            offender: "unknown-registry = \"deny\"".to_string(),
            detail: "deny.toml [sources] must enforce unknown-registry = \"deny\" (D-06)"
                .to_string(),
        });
    }
    if !has_exact_kv(sources_lines, "unknown-git", "\"deny\"") {
        violations.push(BoundaryViolation {
            scope: "layer3-deny-config",
            crate_name: "deny.toml".to_string(),
            offender: "unknown-git = \"deny\"".to_string(),
            detail: "deny.toml [sources] must enforce unknown-git = \"deny\" (D-06)".to_string(),
        });
    }

    match extract_deny_wrappers(bans_lines, "windows") {
        Some(wrappers) => {
            let allowed: BTreeSet<&str> = DENY_WINDOWS_ALLOWED_WRAPPERS.iter().copied().collect();
            let has_win32_crate = wrappers.iter().any(|w| w == WIN32_ISOLATED_CRATE);
            let unauthorized: Vec<String> = wrappers
                .iter()
                .filter(|w| !allowed.contains(w.as_str()))
                .cloned()
                .collect();
            let forbidden_workspace_members: Vec<String> = wrappers
                .iter()
                .filter(|w| {
                    w.as_str() != WIN32_ISOLATED_CRATE
                        && EXPECTED_WORKSPACE_MEMBERS.contains(&w.as_str())
                })
                .cloned()
                .collect();

            if !has_win32_crate
                || !unauthorized.is_empty()
                || !forbidden_workspace_members.is_empty()
            {
                violations.push(BoundaryViolation {
                    scope: "layer3-deny-wrappers",
                    crate_name: "deny.toml".to_string(),
                    offender: format!("windows wrappers = {wrappers:?}"),
                    detail: format!(
                        "deny.toml must keep `{WIN32_ISOLATED_CRATE}` as the sole workspace member in `windows` wrappers and allow only Tauri v2 internal Windows crates (unauthorized: {unauthorized:?}, forbidden workspace members: {forbidden_workspace_members:?}) (D-08)"
                    ),
                });
            }
        }
        None => {
            violations.push(BoundaryViolation {
                scope: "layer3-deny-wrappers",
                crate_name: "deny.toml".to_string(),
                offender: "{ crate = \"windows\", wrappers = [...] }".to_string(),
                detail: format!(
                    "deny.toml must restrict `windows` via an explicit wrappers list containing `{WIN32_ISOLATED_CRATE}` (D-08)"
                ),
            });
        }
    }

    for wrapped_crate in DENY_STRICT_WRAPPER_CRATES {
        let matched = extract_deny_wrappers(bans_lines, wrapped_crate)
            .is_some_and(|wrappers| wrappers.len() == 1 && wrappers[0] == WIN32_ISOLATED_CRATE);
        if !matched {
            violations.push(BoundaryViolation {
                scope: "layer3-deny-wrappers",
                crate_name: "deny.toml".to_string(),
                offender: format!(
                    "{{ crate = \"{wrapped_crate}\", wrappers = [\"{WIN32_ISOLATED_CRATE}\"] }}"
                ),
                detail: format!(
                    "deny.toml must restrict `{wrapped_crate}` strictly to wrappers = [\"{WIN32_ISOLATED_CRATE}\"] (D-08)"
                ),
            });
        }
    }

    for (ocr_crate, expected_wrappers) in [
        ("ocrs", DENY_OCRS_ALLOWED_WRAPPERS),
        ("rten", DENY_RTEN_ALLOWED_WRAPPERS),
    ] {
        let expected_set: BTreeSet<&str> = expected_wrappers.iter().copied().collect();
        let matched = extract_deny_wrappers(bans_lines, ocr_crate).is_some_and(|wrappers| {
            let actual_set: BTreeSet<&str> = wrappers.iter().map(String::as_str).collect();
            wrappers.len() == expected_set.len() && actual_set == expected_set
        });
        if !matched {
            violations.push(BoundaryViolation {
                scope: "layer3-deny-wrappers",
                crate_name: "deny.toml".to_string(),
                offender: format!(
                    "{{ crate = \"{ocr_crate}\", wrappers = {expected_wrappers:?} }}"
                ),
                detail: format!(
                    "deny.toml must restrict `{ocr_crate}` strictly to wrappers = {expected_wrappers:?} (D-08, T-02-04)"
                ),
            });
        }
    }

    for banned_crate in DENY_REQUIRED_BANNED_CRATES {
        let crate_fragment = format!("crate=\"{banned_crate}\"");
        let matched = bans_lines
            .iter()
            .any(|line| compact_ws(line).contains(&crate_fragment));
        if !matched {
            violations.push(BoundaryViolation {
                scope: "layer3-deny-bans",
                crate_name: "deny.toml".to_string(),
                offender: (*banned_crate).to_string(),
                detail: format!(
                    "deny.toml [bans] must deny prohibited crate `{banned_crate}` to stay aligned with Layer 1 (D-06, D-08)"
                ),
            });
        }
    }

    violations
}

fn normalize_rel_path(workspace_root: &Path, path: &Path) -> String {
    let rel = path.strip_prefix(workspace_root).unwrap_or(path);
    rel.to_string_lossy().replace('\\', "/")
}

fn workspace_root_from_manifest() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("crates/prism-sim-harness must live two levels beneath workspace root")
        .to_path_buf()
}

fn baseline_clean_graph() -> WorkspaceDepGraph {
    let mut graph = WorkspaceDepGraph::default();
    for member in EXPECTED_WORKSPACE_MEMBERS {
        graph.with_member(member);
    }
    // Approved Win32 isolation: only prism-platform-win32 directly depends on `windows`.
    graph.add_direct_dep("prism-platform-win32", "windows");
    // Approved pure-Rust OCR isolation: only prism-vision depends on `ocrs`, and only
    // prism-vision/ocrs depend on `rten`.
    graph.add_direct_dep("prism-vision", "ocrs");
    graph.add_direct_dep("prism-vision", "rten");
    graph.add_edge("ocrs", "rten");
    // Realistic pure downstream usage of prism-vision.
    graph.add_direct_dep("prism-core", "prism-vision");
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
    { crate = "windows", wrappers = ["prism-platform-win32", "tao", "tauri", "tauri-runtime", "tauri-runtime-wry", "webview2-com", "webview2-com-sys", "wry"] },
    { crate = "xcap", wrappers = ["prism-platform-win32"] },
    { crate = "windows-capture", wrappers = ["prism-platform-win32"] },
    { crate = "ocrs", wrappers = ["prism-vision"] },
    { crate = "rten", wrappers = ["prism-vision", "ocrs"] },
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
    for banned in [
        "wry",
        "tauri",
        "xcap",
        "global-hotkey",
        "prism-platform-win32",
    ] {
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

    // (b) Pure crates reject windows::, ::windows::, windows_sys::, winapi::, tauri:: while
    // permitting Rust stdlib `std::os::windows::` (used in symlink unit tests).
    for token in PURE_CRATE_FORBIDDEN_TOKENS {
        let snippet = format!("use {token}Foo;\n");
        let violations = scan_source_text("crates/prism-core/src/lib.rs", &snippet);
        assert!(
            violations.iter().any(|v| v.offender == *token),
            "expected pure crate token `{token}` rejected, got: {violations:#?}"
        );
    }
    assert!(
        scan_source_text(
            "crates/prism-core/src/lib.rs",
            "use ::windows::Win32::Foundation::HWND;\n"
        )
        .iter()
        .any(|v| v.offender == "windows::"),
        "absolute crate-root ::windows:: must still be rejected in pure crates"
    );
    assert!(
        scan_source_text(
            "crates/prism-core/tests/config_store.rs",
            "let _ = std::os::windows::fs::symlink_file(a, b);\n"
        )
        .is_empty(),
        "Rust stdlib std::os::windows:: must not false-positive as external windows crate"
    );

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

    let weakened_windows_wrapper = deny_ok.replace(
        "\"prism-platform-win32\", \"tao\"",
        "\"prism-platform-win32\", \"prism-core\", \"tao\"",
    );
    assert!(
        !evaluate_guardrail_configs(cargo_ok, clippy_ok, &weakened_windows_wrapper).is_empty(),
        "adding another workspace crate to windows wrappers in deny.toml must be rejected"
    );

    let weakened_capture_wrapper = deny_ok.replace(
        "wrappers = [\"prism-platform-win32\"]",
        "wrappers = [\"prism-platform-win32\", \"prism-core\"]",
    );
    assert!(
        !evaluate_guardrail_configs(cargo_ok, clippy_ok, &weakened_capture_wrapper).is_empty(),
        "expanded capture wrappers list in deny.toml must be rejected"
    );

    let missing_wildcards = deny_ok.replace("wildcards = \"deny\"", "wildcards = \"allow\"");
    assert!(
        !evaluate_guardrail_configs(cargo_ok, clippy_ok, &missing_wildcards).is_empty(),
        "weakened wildcards setting in deny.toml must be rejected"
    );
}

#[test]
fn negative_rejects_ocrs_and_rten_outside_prism_vision() {
    let clean = baseline_clean_graph();
    assert!(
        evaluate_dependency_boundaries(&clean).is_empty(),
        "baseline graph with prism-vision->ocrs->rten and prism-core->prism-vision must pass cleanly"
    );

    for unauthorized in ["prism-core", "prism-app", "prism-platform-win32"] {
        let mut graph = baseline_clean_graph();
        graph.add_direct_dep(unauthorized, "ocrs");
        let violations = evaluate_dependency_boundaries(&graph);
        assert!(
            violations.iter().any(|v| v.scope == "ocr-crate-isolation"
                && v.crate_name == unauthorized
                && v.offender == "ocrs"),
            "expected `{unauthorized}` -> `ocrs` isolation violation, got: {violations:#?}"
        );
    }

    for unauthorized in ["prism-core", "prism-app", "prism-platform-win32"] {
        let mut graph = baseline_clean_graph();
        graph.add_direct_dep(unauthorized, "rten");
        let violations = evaluate_dependency_boundaries(&graph);
        assert!(
            violations.iter().any(|v| v.scope == "ocr-crate-isolation"
                && v.crate_name == unauthorized
                && v.offender == "rten"),
            "expected `{unauthorized}` -> `rten` isolation violation, got: {violations:#?}"
        );
    }

    // Source-token isolation: ocrs:: / rten:: forbidden outside crates/prism-vision/, allowed inside
    for token in OCR_ONLY_FORBIDDEN_TOKENS {
        let snippet = format!("use {token}Model;\n");
        for path in [
            "crates/prism-core/src/lib.rs",
            "crates/prism-platform-win32/src/lib.rs",
            "src-tauri/src/lib.rs",
        ] {
            let violations = scan_source_text(path, &snippet);
            assert!(
                violations
                    .iter()
                    .any(|v| v.scope == "ocr-source-token" && v.offender == *token),
                "expected `{token}` rejected in `{path}`, got: {violations:#?}"
            );
        }
        assert!(
            scan_source_text("crates/prism-vision/src/ocr/ocrs_recognizer.rs", &snippet).is_empty(),
            "`{token}` must be permitted inside crates/prism-vision/"
        );
    }
}

#[test]
fn negative_rejects_weakened_ocrs_rten_deny_wrappers() {
    let (cargo_ok, clippy_ok, deny_ok) = valid_guardrail_fixtures();
    assert!(
        evaluate_guardrail_configs(cargo_ok, clippy_ok, deny_ok).is_empty(),
        "valid guardrail fixture with ocrs/rten wrappers must pass cleanly"
    );

    // Order-independent rten wrapper list must pass
    let reordered_rten = deny_ok.replace(
        "wrappers = [\"prism-vision\", \"ocrs\"]",
        "wrappers = [\"ocrs\", \"prism-vision\"]",
    );
    assert!(
        evaluate_guardrail_configs(cargo_ok, clippy_ok, &reordered_rten).is_empty(),
        "reordered rten wrappers [\"ocrs\", \"prism-vision\"] must be accepted"
    );

    // Missing ocrs or rten wrapper entry must fail
    let missing_ocrs = deny_ok.replace("{ crate = \"ocrs\", wrappers = [\"prism-vision\"] },", "");
    assert!(
        !evaluate_guardrail_configs(cargo_ok, clippy_ok, &missing_ocrs).is_empty(),
        "missing ocrs wrapper restriction in deny.toml must be rejected"
    );

    let missing_rten = deny_ok.replace(
        "{ crate = \"rten\", wrappers = [\"prism-vision\", \"ocrs\"] },",
        "",
    );
    assert!(
        !evaluate_guardrail_configs(cargo_ok, clippy_ok, &missing_rten).is_empty(),
        "missing rten wrapper restriction in deny.toml must be rejected"
    );

    // Expanding ocrs or rten wrapper lists with unauthorized workspace crates must fail
    let expanded_ocrs = deny_ok.replace(
        "{ crate = \"ocrs\", wrappers = [\"prism-vision\"] }",
        "{ crate = \"ocrs\", wrappers = [\"prism-vision\", \"prism-core\"] }",
    );
    assert!(
        !evaluate_guardrail_configs(cargo_ok, clippy_ok, &expanded_ocrs).is_empty(),
        "expanding ocrs wrappers with prism-core must be rejected"
    );

    let expanded_rten = deny_ok.replace(
        "{ crate = \"rten\", wrappers = [\"prism-vision\", \"ocrs\"] }",
        "{ crate = \"rten\", wrappers = [\"prism-vision\", \"ocrs\", \"prism-app\"] }",
    );
    assert!(
        !evaluate_guardrail_configs(cargo_ok, clippy_ok, &expanded_rten).is_empty(),
        "expanding rten wrappers with prism-app must be rejected"
    );
}

#[test]
fn negative_rejects_unclassified_workspace_member_so_new_crates_fail_closed() {
    let mut graph = baseline_clean_graph();
    graph.add_direct_dep("prism-quests", "windows");

    let violations = evaluate_dependency_boundaries(&graph);
    assert!(
        violations
            .iter()
            .any(|v| v.scope == "unclassified-workspace-member" && v.crate_name == "prism-quests"),
        "expected unclassified workspace member `prism-quests` to be rejected, got: {violations:#?}"
    );
}

#[test]
fn workspace_dependency_graph_satisfies_external_safety_boundaries() {
    let metadata = MetadataCommand::new()
        .exec()
        .expect("cargo metadata must succeed for workspace");
    let graph = WorkspaceDepGraph::from_cargo_metadata(&metadata);

    let expected_members: BTreeSet<String> = EXPECTED_WORKSPACE_MEMBERS
        .iter()
        .map(|name| (*name).to_owned())
        .collect();
    assert_eq!(
        graph.workspace_members, expected_members,
        "workspace members must match EXPECTED_WORKSPACE_MEMBERS exactly so newly added crates cannot fail open"
    );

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
    let workspace_root = workspace_root_from_manifest();
    let files = collect_workspace_rust_files(&workspace_root);

    assert!(
        files.len() >= 15,
        "expected >= 15 scanned Rust files across crates/ and src-tauri/, found {}",
        files.len()
    );

    let rel_paths: BTreeSet<String> = files
        .iter()
        .map(|p| normalize_rel_path(&workspace_root, p))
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
        let rel = normalize_rel_path(&workspace_root, file);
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
    let root = workspace_root_from_manifest();

    let cargo_toml =
        fs::read_to_string(root.join("Cargo.toml")).expect("root Cargo.toml must be readable");
    let clippy_toml =
        fs::read_to_string(root.join("clippy.toml")).expect("root clippy.toml must be readable");
    let deny_toml =
        fs::read_to_string(root.join("deny.toml")).expect("root deny.toml must be readable");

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
