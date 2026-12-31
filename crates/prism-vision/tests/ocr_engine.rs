//! Real-model offline OCR integration tests (`D-05`, `D-06`, `D-08`, `D-16`, `VISN-03`).

use std::fs::{self, File};
use std::path::{Path, PathBuf};

use ab_glyph::{FontVec, PxScale};
use image::{Rgb, RgbImage};
use imageproc::drawing::draw_text_mut;
use tempfile::tempdir;

use prism_vision::ocr::{
    DETECTION_MODEL_FILENAME, DETECTION_MODEL_SHA256, MAX_MODEL_FILE_BYTES,
    RECOGNITION_MODEL_FILENAME, read_verified_model_bytes,
};
use prism_vision::{
    OcrModelPaths, OcrsRecognizer, QuestBearId, QuestDictionary, TextRecognizer, V1Bear,
    VisionError,
};

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn load_roboto_bold() -> FontVec {
    let path = workspace_root().join("tests/fixtures/fonts/Roboto-Bold.ttf");
    let bytes = fs::read(&path).expect("committed Roboto-Bold.ttf fixture font must be readable");
    FontVec::try_from_vec(bytes).expect("committed Roboto-Bold.ttf must be valid TrueType font")
}

fn render_dark_card(width: u32, height: u32, bg: Rgb<u8>, lines: &[(&str, Rgb<u8>, i32, f32)]) -> RgbImage {
    let font = load_roboto_bold();
    let mut img = RgbImage::from_pixel(width, height, bg);
    for &(text, color, y, scale) in lines {
        draw_text_mut(&mut img, color, 18, y, PxScale::from(scale), &font, text);
    }
    img
}

#[test]
fn real_ocrs_lazy_loads_models_recognizes_bss_quest_and_disconnect_lines_and_normalizes() {
    let dict = QuestDictionary::embedded_default().unwrap();
    let recognizer = OcrsRecognizer::workspace_default();
    assert!(!recognizer.is_loaded());

    // 1. Render synthetic light-on-dark BSS Quest Panel strip
    let quest_img = render_dark_card(
        680,
        196,
        Rgb([45, 32, 22]),
        &[
            ("Black Bear", Rgb([255, 224, 112]), 14, 26.0),
            (
                "Collect 49,999 / 50,000 Pollen from Sunflower Field",
                Rgb([245, 245, 245]),
                58,
                24.0,
            ),
            ("Defeat 5 Rhino Beetles 2/5", Rgb([245, 245, 245]), 102, 24.0),
            ("Spirit Bear", Rgb([180, 235, 255]), 148, 26.0),
        ],
    );

    let quest_lines = recognizer.recognize_lines(&quest_img).unwrap();
    assert!(recognizer.is_loaded());
    assert!(
        quest_lines.len() >= 4,
        "expected >= 4 quest lines recognized, got {:?}",
        quest_lines
    );

    // Bear header 1 -> KnownV1(BlackBear)
    let black_bear = dict
        .match_bear_header(&quest_lines[0].text)
        .unwrap_or_else(|| panic!("failed to match Black Bear from {:?}", quest_lines));
    assert_eq!(black_bear.bear_id, QuestBearId::KnownV1(V1Bear::BlackBear));

    // Objective 1 -> Sunflower Field + 49,999 / 50,000
    let pollen_obj = dict.normalize_objective_line(&quest_lines[1].text);
    assert_eq!(
        pollen_obj.matched_field.as_deref(),
        Some("Sunflower Field"),
        "raw OCR line: {:?}",
        quest_lines[1].text
    );
    assert_eq!(
        pollen_obj.progress.map(|p| (p.current, p.target)),
        Some((49_999, 50_000)),
        "raw OCR line: {:?}",
        quest_lines[1].text
    );

    // Objective 2 -> Rhino Beetle + 2 / 5
    let mob_obj = dict.normalize_objective_line(&quest_lines[2].text);
    assert_eq!(
        mob_obj.matched_mob.as_deref(),
        Some("Rhino Beetle"),
        "raw OCR line: {:?}",
        quest_lines[2].text
    );
    assert_eq!(
        mob_obj.progress.map(|p| (p.current, p.target)),
        Some((2, 5)),
        "raw OCR line: {:?}",
        quest_lines[2].text
    );

    // Bear header 2 -> Other("Spirit Bear") (NEVER coerced into V1Bear)
    let spirit_bear = dict
        .match_bear_header(&quest_lines[3].text)
        .unwrap_or_else(|| panic!("failed to match Spirit Bear from {:?}", quest_lines));
    assert_eq!(
        spirit_bear.bear_id,
        QuestBearId::Other("Spirit Bear".to_owned())
    );

    // 2. Render synthetic Roblox Disconnect modal card
    let disconnect_img = render_dark_card(
        560,
        72,
        Rgb([57, 59, 61]),
        &[("Disconnected (Error Code: 277)", Rgb([245, 245, 245]), 22, 26.0)],
    );
    let modal_lines = recognizer.recognize_lines(&disconnect_img).unwrap();
    let joined_modal: String = modal_lines
        .iter()
        .map(|l| l.text.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    assert!(
        joined_modal.contains("277"),
        "expected error code 277 in recognized disconnect text, got {:?}",
        modal_lines
    );
}

#[test]
fn tampered_oversized_and_symlinked_models_or_dictionaries_fail_closed() {
    let dir = tempdir().unwrap();

    // (a) Flip 1 byte of a copied real .rten model -> ModelIntegrityMismatch
    let real_det = workspace_root()
        .join("data/models")
        .join(DETECTION_MODEL_FILENAME);
    let real_rec = workspace_root()
        .join("data/models")
        .join(RECOGNITION_MODEL_FILENAME);
    let tampered_det = dir.path().join(DETECTION_MODEL_FILENAME);
    let copied_rec = dir.path().join(RECOGNITION_MODEL_FILENAME);

    let mut det_bytes = fs::read(&real_det).unwrap();
    det_bytes[128] ^= 0xFF;
    fs::write(&tampered_det, &det_bytes).unwrap();
    fs::copy(&real_rec, &copied_rec).unwrap();

    let tampered_recognizer = OcrsRecognizer::new(OcrModelPaths {
        detection_path: tampered_det,
        recognition_path: copied_rec,
    });
    let sample_crop = render_dark_card(
        260,
        56,
        Rgb([45, 32, 22]),
        &[("Black Bear", Rgb([255, 255, 255]), 14, 24.0)],
    );
    assert_eq!(
        tampered_recognizer.recognize_lines(&sample_crop),
        Err(VisionError::ModelIntegrityMismatch)
    );
    assert!(!tampered_recognizer.is_loaded());

    // (b) Oversized > 32 MiB model file rejected before reading into memory
    let oversized_path = dir.path().join("oversized.rten");
    let file = File::create(&oversized_path).unwrap();
    file.set_len(MAX_MODEL_FILE_BYTES + 1).unwrap();
    drop(file);
    assert_eq!(
        read_verified_model_bytes(&oversized_path, DETECTION_MODEL_SHA256),
        Err(VisionError::ModelLoadFailed("file_too_large"))
    );

    // (c) Symlinked model and dictionary rejected (with directory fallback on non-elevated Windows)
    let dict_source = workspace_root().join("data/dictionaries/bss_quests.toml");
    let model_link = dir.path().join("symlink_det.rten");
    let dict_link = dir.path().join("symlink_dict.toml");

    #[cfg(unix)]
    let (model_link_res, dict_link_res) = (
        std::os::unix::fs::symlink(&real_det, &model_link),
        std::os::unix::fs::symlink(&dict_source, &dict_link),
    );
    #[cfg(windows)]
    let (model_link_res, dict_link_res) = (
        std::os::windows::fs::symlink_file(&real_det, &model_link),
        std::os::windows::fs::symlink_file(&dict_source, &dict_link),
    );

    match model_link_res {
        Ok(()) => {
            assert_eq!(
                read_verified_model_bytes(&model_link, DETECTION_MODEL_SHA256),
                Err(VisionError::ModelLoadFailed("symlink_rejected"))
            );
        }
        Err(err)
            if err.kind() == std::io::ErrorKind::PermissionDenied
                || err.raw_os_error() == Some(1314) =>
        {
            assert_eq!(
                read_verified_model_bytes(dir.path(), DETECTION_MODEL_SHA256),
                Err(VisionError::ModelLoadFailed("not_regular_file"))
            );
        }
        Err(err) => panic!("unexpected symlink error: {err}"),
    }

    match dict_link_res {
        Ok(()) => {
            assert_eq!(
                QuestDictionary::load_from_path(&dict_link),
                Err(VisionError::InvalidDictionary("symlink_rejected"))
            );
        }
        Err(err)
            if err.kind() == std::io::ErrorKind::PermissionDenied
                || err.raw_os_error() == Some(1314) =>
        {
            assert_eq!(
                QuestDictionary::load_from_path(dir.path()),
                Err(VisionError::InvalidDictionary("not_regular_file"))
            );
        }
        Err(err) => panic!("unexpected symlink error: {err}"),
    }
}
