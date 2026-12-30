use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use prism_protocol::{GENERATED_TS_FILENAMES, export_all_ts_bindings, normalize_line_endings};
use tempfile::TempDir;

fn committed_bindings_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("src")
        .join("types")
        .join("generated")
}

fn collect_ts_files(dir: &Path) -> Result<BTreeMap<String, String>, String> {
    if !dir.exists() {
        return Err(format!(
            "bindings directory does not exist: {} (run `UPDATE_TS_BINDINGS=1 cargo test -p prism-protocol --test ts_drift`)",
            dir.display()
        ));
    }

    let entries = fs::read_dir(dir)
        .map_err(|err| format!("failed to read bindings directory {}: {err}", dir.display()))?;

    let mut files = BTreeMap::new();
    for entry_res in entries {
        let entry = entry_res
            .map_err(|err| format!("failed to read directory entry in {}: {err}", dir.display()))?;
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("ts") {
            continue;
        }
        let filename = entry.file_name().to_string_lossy().into_owned();
        let raw = fs::read_to_string(&path)
            .map_err(|err| format!("failed to read {}: {err}", path.display()))?;
        files.insert(filename, normalize_line_endings(&raw));
    }

    Ok(files)
}

fn contains_bigint_keyword(source: &str) -> bool {
    let bytes = source.as_bytes();
    let needle = b"bigint";
    if bytes.len() < needle.len() {
        return false;
    }

    for idx in 0..=(bytes.len() - needle.len()) {
        if &bytes[idx..idx + needle.len()] != needle {
            continue;
        }
        let prev_is_ident = idx > 0 && is_ident_byte(bytes[idx - 1]);
        let next_idx = idx + needle.len();
        let next_is_ident = next_idx < bytes.len() && is_ident_byte(bytes[next_idx]);
        if !prev_is_ident && !next_is_ident {
            return true;
        }
    }

    false
}

const fn is_ident_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

fn compare_binding_dirs(expected_dir: &Path, actual_dir: &Path) -> Result<(), Vec<String>> {
    let mut errors = Vec::new();

    let expected = match collect_ts_files(expected_dir) {
        Ok(files) => files,
        Err(err) => return Err(vec![err]),
    };

    for (filename, content) in &expected {
        if contains_bigint_keyword(content) {
            errors.push(format!(
                "forbidden `bigint` type detected in freshly exported {filename}; ensure `.cargo/config.toml` sets `TS_RS_LARGE_INT = \"number\"`"
            ));
        }
    }

    let actual = match collect_ts_files(actual_dir) {
        Ok(files) => files,
        Err(err) => {
            errors.push(err);
            return Err(errors);
        }
    };

    for (filename, content) in &actual {
        if contains_bigint_keyword(content) {
            errors.push(format!(
                "forbidden `bigint` type detected in committed {filename}; ensure `TS_RS_LARGE_INT = \"number\"` and regenerate with `UPDATE_TS_BINDINGS=1 cargo test -p prism-protocol --test ts_drift`"
            ));
        }
    }

    for (filename, expected_content) in &expected {
        match actual.get(filename) {
            None => errors.push(format!(
                "missing committed TypeScript binding: {filename} (run `UPDATE_TS_BINDINGS=1 cargo test -p prism-protocol --test ts_drift`)"
            )),
            Some(actual_content) if actual_content != expected_content => {
                errors.push(format!(
                    "drifted TypeScript binding content in {filename} (run `UPDATE_TS_BINDINGS=1 cargo test -p prism-protocol --test ts_drift`)"
                ));
            }
            Some(_) => {}
        }
    }

    for filename in actual.keys() {
        if !expected.contains_key(filename) {
            errors.push(format!(
                "unexpected extra TypeScript binding file: {filename} (remove it or run `UPDATE_TS_BINDINGS=1 cargo test -p prism-protocol --test ts_drift`)"
            ));
        }
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

fn sync_binding_dir(source_dir: &Path, target_dir: &Path) {
    fs::create_dir_all(target_dir).expect("create target bindings directory");
    let source_files = collect_ts_files(source_dir).expect("collect freshly exported ts files");

    if let Ok(entries) = fs::read_dir(target_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|ext| ext.to_str()) == Some("ts") {
                let filename = entry.file_name().to_string_lossy().into_owned();
                if !source_files.contains_key(&filename) {
                    fs::remove_file(&path).expect("remove stale generated ts file");
                }
            }
        }
    }

    for (filename, normalized_content) in source_files {
        fs::write(target_dir.join(filename), normalized_content)
            .expect("write LF-normalized generated ts file");
    }
}

#[test]
fn ts_bindings_are_up_to_date() {
    let temp = TempDir::new().expect("create tempdir for ts-rs export");
    export_all_ts_bindings(temp.path()).expect("export all prism-protocol ts bindings");

    let exported = collect_ts_files(temp.path()).expect("read exported tempdir bindings");
    let exported_names: Vec<&str> = exported.keys().map(String::as_str).collect();
    assert_eq!(
        exported_names, GENERATED_TS_FILENAMES,
        "exported ts-rs file list diverged from GENERATED_TS_FILENAMES"
    );

    let committed_dir = committed_bindings_dir();
    if std::env::var("UPDATE_TS_BINDINGS").as_deref() == Ok("1") {
        sync_binding_dir(temp.path(), &committed_dir);
    }

    if let Err(diffs) = compare_binding_dirs(temp.path(), &committed_dir) {
        panic!(
            "TypeScript bindings drift detected between prism-protocol and {}:\n - {}",
            committed_dir.display(),
            diffs.join("\n - ")
        );
    }
}

fn export_pair_fixture() -> (TempDir, TempDir) {
    let expected = TempDir::new().expect("create expected tempdir");
    let actual = TempDir::new().expect("create actual tempdir");
    export_all_ts_bindings(expected.path()).expect("export expected ts bindings");
    sync_binding_dir(expected.path(), actual.path());
    (expected, actual)
}

#[test]
fn compare_tolerates_crlf_line_endings() {
    let (expected, actual) = export_pair_fixture();
    for entry in fs::read_dir(actual.path()).expect("read actual tempdir") {
        let path = entry.expect("dir entry").path();
        if path.extension().and_then(|ext| ext.to_str()) == Some("ts") {
            let content = fs::read_to_string(&path).expect("read ts fixture");
            let crlf_content = content.replace('\n', "\r\n");
            fs::write(&path, crlf_content).expect("write crlf ts fixture");
        }
    }

    assert_eq!(compare_binding_dirs(expected.path(), actual.path()), Ok(()));
}

#[test]
fn compare_rejects_modified_content() {
    let (expected, actual) = export_pair_fixture();
    let snapshot_path = actual.path().join("EngineSnapshot.ts");
    let original = fs::read_to_string(&snapshot_path).expect("read EngineSnapshot.ts");
    let mutated = original.replace("virtualMs: number", "virtualMs: string");
    assert_ne!(
        original, mutated,
        "fixture mutation must change file content"
    );
    fs::write(&snapshot_path, mutated).expect("write mutated EngineSnapshot.ts");

    let errs = compare_binding_dirs(expected.path(), actual.path())
        .expect_err("expected drift comparator to reject modified EngineSnapshot.ts");
    assert!(
        errs.iter().any(|msg| msg.contains("EngineSnapshot.ts")),
        "expected error mentioning EngineSnapshot.ts, got: {errs:?}"
    );
}

#[test]
fn compare_rejects_missing_file() {
    let (expected, actual) = export_pair_fixture();
    fs::remove_file(actual.path().join("IpcError.ts")).expect("remove IpcError.ts");

    let errs = compare_binding_dirs(expected.path(), actual.path())
        .expect_err("expected drift comparator to reject missing IpcError.ts");
    assert!(
        errs.iter().any(|msg| msg.contains("IpcError.ts")),
        "expected error mentioning IpcError.ts, got: {errs:?}"
    );
}

#[test]
fn compare_rejects_extra_stale_file() {
    let (expected, actual) = export_pair_fixture();
    fs::write(
        actual.path().join("ObsoleteDto.ts"),
        "export type ObsoleteDto = { id: number };\n",
    )
    .expect("write stray ObsoleteDto.ts");

    let errs = compare_binding_dirs(expected.path(), actual.path())
        .expect_err("expected drift comparator to reject extra ObsoleteDto.ts");
    assert!(
        errs.iter().any(|msg| msg.contains("ObsoleteDto.ts")),
        "expected error mentioning ObsoleteDto.ts, got: {errs:?}"
    );
}

#[test]
fn compare_rejects_bigint_regression() {
    let (expected, actual) = export_pair_fixture();
    let expected_snapshot = expected.path().join("EngineSnapshot.ts");
    let actual_snapshot = actual.path().join("EngineSnapshot.ts");
    let original = fs::read_to_string(&expected_snapshot).expect("read EngineSnapshot.ts");
    let with_bigint = original.replace("virtualMs: number", "virtualMs: bigint");
    assert_ne!(original, with_bigint, "fixture must inject bigint");
    fs::write(&expected_snapshot, &with_bigint).expect("write expected bigint fixture");
    fs::write(&actual_snapshot, &with_bigint).expect("write actual bigint fixture");

    let errs = compare_binding_dirs(expected.path(), actual.path())
        .expect_err("expected drift comparator to reject bigint regression");
    assert!(
        errs.iter()
            .any(|msg| msg.contains("bigint") && msg.contains("EngineSnapshot.ts")),
        "expected bigint error for EngineSnapshot.ts, got: {errs:?}"
    );
}
