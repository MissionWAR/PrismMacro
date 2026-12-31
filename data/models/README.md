# Bundled Offline OCR Neural Models (`ocrs` / `rten`)

This directory contains the pinned official pure-Rust `ocrs` neural OCR weight files used by `prism-vision` for 100% offline *Bee Swarm Simulator* Quest Log and Disconnect Modal text recognition (`VISN-03`, `D-05`).

## Upstream Provenance & Licensing

- **Upstream Model Repository:** <https://huggingface.co/robertknight/ocrs>
- **Upstream Source Code:** <https://github.com/robertknight/ocrs>
- **License:** Dual-licensed under **`MIT OR Apache-2.0`** (compatible with Prism Macro's `deny.toml` SPDX allowlist).

| Local Filename | Upstream Filename | Exact Size (bytes) | Pinned SHA-256 Digest |
| :--- | :--- | ---: | :--- |
| `text-detection.rten` | `text-detection-ssfbcj81.rten` | `2,523,564` | `614aafabf27c94d386f7aa036c967c2e47e4b9938fa11531ca8f5698c1ca4c36` |
| `text-recognition.rten` | `text-rec-checkpoint-s52qdbqt.rten` | `9,716,444` | `606d9a0414c6b73c99df75b707c11c70d1c8b12e1d4f900922e185fc37bfca65` |

## Packaging & Integrity Policy (`D-05`)

1. **Committed Directly in Git (No Git LFS):** Both `.rten` files (~12.2 MB combined) are committed directly in Git so local dev builds, dual-OS CI (`ubuntu-latest` and `windows-latest`), and offline fixture tests operate 100% without network access or Windows OS OCR language packs.
2. **External Tauri Bundle Resources (Never `include_bytes!`):** Weights are packaged via Tauri v2 `bundle.resources` in `src-tauri/tauri.conf.json` (mapped to `$RESOURCE/models/`), keeping compiled Rust test and desktop binaries lean and incremental links fast.
3. **Zero-TOCTOU Runtime Verification & Lazy Loading:** On first OCR invocation, `prism-vision` reads each model file once into memory with a strict `32 MiB` size ceiling (rejecting symlinks and out-of-bounds files), verifies the in-memory byte buffer against the pinned `sha2::Sha256` digest above, and passes that exact verified buffer to `rten::Model::load` inside a lazy `OnceLock`.

## Offline Local Verification

Contributors can verify both model files offline without network access:

**Windows (PowerShell):**
```powershell
Get-FileHash data/models/text-detection.rten, data/models/text-recognition.rten -Algorithm SHA256
```

**Linux / macOS:**
```bash
sha256sum data/models/text-detection.rten data/models/text-recognition.rten
```

**Cross-platform (Node.js):**
```bash
node -e "const fs=require('fs'),c=require('crypto');for(const p of ['data/models/text-detection.rten','data/models/text-recognition.rten']){const b=fs.readFileSync(p);console.log(p,b.length,c.createHash('sha256').update(b).digest('hex'));}"
```
