//! Hardened, symlink-safe, bounded, zero-TOCTOU SHA-256 `.rten` model loader and lazy engine.

use std::fmt::{self, Write as _};
use std::fs::{self, File};
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use ocrs::{OcrEngine, OcrEngineParams};
use rten::Model;
use sha2::{Digest, Sha256};

use crate::VisionError;

/// Bundled official `ocrs` text detection weight filename (`D-05`).
pub const DETECTION_MODEL_FILENAME: &str = "text-detection.rten";

/// Bundled official `ocrs` text recognition weight filename (`D-05`).
pub const RECOGNITION_MODEL_FILENAME: &str = "text-recognition.rten";

/// Pinned lowercase SHA-256 digest of `data/models/text-detection.rten` (`D-05`, `T-02-07`).
pub const DETECTION_MODEL_SHA256: &str =
    "614aafabf27c94d386f7aa036c967c2e47e4b9938fa11531ca8f5698c1ca4c36";

/// Pinned lowercase SHA-256 digest of `data/models/text-recognition.rten` (`D-05`, `T-02-07`).
pub const RECOGNITION_MODEL_SHA256: &str =
    "606d9a0414c6b73c99df75b707c11c70d1c8b12e1d4f900922e185fc37bfca65";

/// Hard upper bound (`32 MiB`) for any external `.rten` model file (`T-02-07`).
pub const MAX_MODEL_FILE_BYTES: u64 = 32 * 1024 * 1024;

/// External filesystem paths for the bundled `.rten` detection and recognition models (`D-05`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OcrModelPaths {
    pub detection_path: PathBuf,
    pub recognition_path: PathBuf,
}

impl OcrModelPaths {
    /// Resolves both model filenames inside `dir`.
    pub fn from_dir(dir: &Path) -> Self {
        Self {
            detection_path: dir.join(DETECTION_MODEL_FILENAME),
            recognition_path: dir.join(RECOGNITION_MODEL_FILENAME),
        }
    }

    /// Resolves the committed workspace `data/models/` directory for dev and offline CI tests.
    pub fn workspace_default() -> Self {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/models");
        Self::from_dir(&dir)
    }
}

/// Computes the 64-character lowercase hexadecimal SHA-256 digest of `bytes`.
pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut hex = String::with_capacity(digest.len() * 2);
    for byte in digest {
        let _ = write!(&mut hex, "{byte:02x}");
    }
    hex
}

/// Reads an external `.rten` file once into memory with symlink rejection, `32 MiB` ceiling,
/// and pinned SHA-256 verification before returning the exact verified bytes (`T-02-07`, `T-02-08`).
pub fn read_verified_model_bytes(
    path: &Path,
    expected_sha256: &str,
) -> Result<Vec<u8>, VisionError> {
    let meta = fs::symlink_metadata(path).map_err(|err| {
        if err.kind() == ErrorKind::NotFound {
            VisionError::ModelLoadFailed("not_found")
        } else {
            VisionError::ModelLoadFailed("metadata")
        }
    })?;

    if meta.file_type().is_symlink() {
        return Err(VisionError::ModelLoadFailed("symlink_rejected"));
    }
    if !meta.file_type().is_file() {
        return Err(VisionError::ModelLoadFailed("not_regular_file"));
    }
    if meta.len() == 0 {
        return Err(VisionError::ModelLoadFailed("empty_file"));
    }
    if meta.len() > MAX_MODEL_FILE_BYTES {
        return Err(VisionError::ModelLoadFailed("file_too_large"));
    }

    let file = File::open(path).map_err(|_| VisionError::ModelLoadFailed("open"))?;
    let initial_cap = usize::try_from(meta.len()).unwrap_or(0);
    let mut bytes = Vec::with_capacity(initial_cap);
    file.take(MAX_MODEL_FILE_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| VisionError::ModelLoadFailed("read"))?;

    if bytes.is_empty() {
        return Err(VisionError::ModelLoadFailed("empty_file"));
    }
    if bytes.len() as u64 > MAX_MODEL_FILE_BYTES {
        return Err(VisionError::ModelLoadFailed("file_too_large"));
    }

    if sha256_hex(&bytes) != expected_sha256 {
        return Err(VisionError::ModelIntegrityMismatch);
    }

    Ok(bytes)
}

/// Reads, verifies, and deserializes an external `.rten` model from the exact verified byte buffer.
pub fn load_verified_rten_model(path: &Path, expected_sha256: &str) -> Result<Model, VisionError> {
    let bytes = read_verified_model_bytes(path, expected_sha256)?;
    Model::load(bytes).map_err(|_| VisionError::ModelLoadFailed("rten_parse"))
}

/// Lazy `OnceLock`-backed holder for [`OcrEngine`] so construction performs zero disk IO (`D-06`).
pub struct LazyOcrEngine {
    paths: OcrModelPaths,
    engine: OnceLock<Result<OcrEngine, VisionError>>,
}

impl fmt::Debug for LazyOcrEngine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LazyOcrEngine")
            .field("paths", &self.paths)
            .field("is_initialized", &self.is_initialized())
            .field("is_loaded", &self.is_loaded())
            .finish()
    }
}

impl LazyOcrEngine {
    /// Creates a lazy engine handle without touching disk or initializing neural weights.
    pub fn new(paths: OcrModelPaths) -> Self {
        Self {
            paths,
            engine: OnceLock::new(),
        }
    }

    /// Returns the configured external `.rten` model paths.
    pub fn paths(&self) -> &OcrModelPaths {
        &self.paths
    }

    /// Returns `true` if initialization has been attempted (succeeded or failed).
    pub fn is_initialized(&self) -> bool {
        self.engine.get().is_some()
    }

    /// Returns `true` only if the neural `OcrEngine` loaded cleanly and is ready for inference.
    pub fn is_loaded(&self) -> bool {
        matches!(self.engine.get(), Some(Ok(_)))
    }

    /// Loads and caches the verified `OcrEngine` on first call, returning the cached instance thereafter.
    pub fn get_or_load(&self) -> Result<&OcrEngine, VisionError> {
        self.engine
            .get_or_init(|| {
                let det = load_verified_rten_model(
                    &self.paths.detection_path,
                    DETECTION_MODEL_SHA256,
                )?;
                let rec = load_verified_rten_model(
                    &self.paths.recognition_path,
                    RECOGNITION_MODEL_SHA256,
                )?;
                let params = OcrEngineParams {
                    detection_model: Some(det),
                    recognition_model: Some(rec),
                    ..OcrEngineParams::default()
                };
                OcrEngine::new(params).map_err(|_| VisionError::OcrFailed("engine_init"))
            })
            .as_ref()
            .map_err(Clone::clone)
    }
}

#[cfg(test)]
mod tests {
    use std::fs::{self, File};

    use tempfile::tempdir;

    use super::*;

    #[test]
    fn read_verified_model_bytes_accepts_valid_and_rejects_tampered_empty_missing_oversized() {
        let dir = tempdir().unwrap();

        // Happy path: valid regular file matching SHA-256
        let payload = b"prism-vision-rten-sha256-test-payload";
        let valid_path = dir.path().join("valid.rten");
        fs::write(&valid_path, payload).unwrap();
        let expected_hash = sha256_hex(payload);
        assert_eq!(expected_hash.len(), 64);

        let verified = read_verified_model_bytes(&valid_path, &expected_hash).unwrap();
        assert_eq!(verified, payload);

        // Tampered: flip 1 bit
        let mut tampered = payload.to_vec();
        tampered[0] ^= 0x01;
        let tampered_path = dir.path().join("tampered.rten");
        fs::write(&tampered_path, &tampered).unwrap();
        assert_eq!(
            read_verified_model_bytes(&tampered_path, &expected_hash),
            Err(VisionError::ModelIntegrityMismatch)
        );

        // Empty 0-byte file
        let empty_path = dir.path().join("empty.rten");
        fs::write(&empty_path, []).unwrap();
        assert_eq!(
            read_verified_model_bytes(&empty_path, &expected_hash),
            Err(VisionError::ModelLoadFailed("empty_file"))
        );

        // Missing file
        let missing_path = dir.path().join("does_not_exist.rten");
        assert_eq!(
            read_verified_model_bytes(&missing_path, &expected_hash),
            Err(VisionError::ModelLoadFailed("not_found"))
        );

        // Oversized (> 32 MiB) using sparse set_len so test is instant and avoids 32 MiB allocation
        let oversized_path = dir.path().join("oversized.rten");
        let file = File::create(&oversized_path).unwrap();
        file.set_len(MAX_MODEL_FILE_BYTES + 1).unwrap();
        drop(file);
        assert_eq!(
            read_verified_model_bytes(&oversized_path, &expected_hash),
            Err(VisionError::ModelLoadFailed("file_too_large"))
        );
    }

    #[test]
    fn read_verified_model_bytes_rejects_directories_and_symlinks_without_leaking_paths() {
        let dir = tempdir().unwrap();

        // Directory rejected as not_regular_file
        let dir_err = read_verified_model_bytes(dir.path(), DETECTION_MODEL_SHA256).unwrap_err();
        assert_eq!(dir_err, VisionError::ModelLoadFailed("not_regular_file"));
        let dir_err_text = dir_err.to_string();
        assert!(!dir_err_text.contains('\\') && !dir_err_text.contains('/'));

        // Symlink to valid file rejected
        let target = dir.path().join("real_model.rten");
        let payload = b"valid-model-bytes";
        fs::write(&target, payload).unwrap();
        let hash = sha256_hex(payload);
        let link = dir.path().join("symlink_model.rten");

        #[cfg(unix)]
        let link_result = std::os::unix::fs::symlink(&target, &link);

        #[cfg(windows)]
        let link_result = std::os::windows::fs::symlink_file(&target, &link);

        match link_result {
            Ok(()) => {
                let err = read_verified_model_bytes(&link, &hash).unwrap_err();
                assert_eq!(err, VisionError::ModelLoadFailed("symlink_rejected"));
                let msg = err.to_string();
                assert!(!msg.contains('\\') && !msg.contains('/'));
            }
            Err(err)
                if err.kind() == std::io::ErrorKind::PermissionDenied
                    || err.raw_os_error() == Some(1314) =>
            {
                // Non-elevated Windows without Developer Mode cannot create symlinks; directory check already verified.
            }
            Err(err) => panic!("unexpected error creating symlink for test: {err}"),
        }
    }

    #[test]
    fn lazy_ocr_engine_defers_disk_io_and_caches_verified_workspace_models() {
        // Construction with non-existent directory must never touch disk or fail
        let nonexistent = LazyOcrEngine::new(OcrModelPaths::from_dir(Path::new(
            "nonexistent_models_dir_for_lazy_test",
        )));
        assert!(!nonexistent.is_initialized());
        assert!(!nonexistent.is_loaded());

        // Workspace default starts unloaded and loads real verified .rten weights once
        let lazy = LazyOcrEngine::new(OcrModelPaths::workspace_default());
        assert!(!lazy.is_initialized());
        assert!(!lazy.is_loaded());

        let first_ptr: *const OcrEngine = lazy.get_or_load().unwrap();
        assert!(lazy.is_initialized());
        assert!(lazy.is_loaded());

        let second_ptr: *const OcrEngine = lazy.get_or_load().unwrap();
        assert_eq!(first_ptr, second_ptr);
    }
}
