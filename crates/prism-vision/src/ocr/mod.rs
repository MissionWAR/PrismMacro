//! Offline OCR port abstraction, hardened `.rten` model loading, preprocessing, and BSS dictionary.

pub mod dictionary;
pub mod model_loader;
pub mod ocrs_recognizer;

pub use dictionary::{
    BearMatch, DICTIONARY_SCHEMA_VERSION, DictionaryEntry, DictionaryMatch, FieldEntry,
    FuzzyThresholds, MAX_DICTIONARY_TOML_BYTES, MAX_NUMERIC_TOKEN_CHARS, MobEntry,
    NormalizedObjective, NumericSubstitutions, ProgressCounts, QuestBearId, QuestDictionary,
    QuestKeywords, V1Bear,
};
pub use model_loader::{
    DETECTION_MODEL_FILENAME, DETECTION_MODEL_SHA256, LazyOcrEngine, MAX_MODEL_FILE_BYTES,
    OcrModelPaths, RECOGNITION_MODEL_FILENAME, RECOGNITION_MODEL_SHA256, load_verified_rten_model,
    read_verified_model_bytes, sha256_hex,
};
pub use ocrs_recognizer::{
    MAX_PREPROCESSED_AXIS_PX, OcrsRecognizer, PreprocessConfig, PreprocessedImage,
    map_rect_to_input, preprocess_for_ocr,
};

use std::sync::atomic::{AtomicUsize, Ordering};

use image::RgbImage;
use serde::{Deserialize, Serialize};

use crate::{PixelRect, VisionError};

/// A single recognized line of text mapped back to the input ROI coordinate space.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RecognizedLine {
    pub text: String,
    pub rect: PixelRect,
    pub confidence: f32,
}

/// Pure OS-agnostic OCR port decoupled from concrete neural weight loading (`D-06`).
pub trait TextRecognizer: Send + Sync {
    fn recognize_lines(&self, image: &RgbImage) -> Result<Vec<RecognizedLine>, VisionError>;
}

/// Deterministic test double for [`TextRecognizer`] that records exact call counts (`D-06`).
#[derive(Debug)]
pub struct StubTextRecognizer {
    lines: Vec<RecognizedLine>,
    error: Option<VisionError>,
    calls: AtomicUsize,
}

impl Default for StubTextRecognizer {
    fn default() -> Self {
        Self::new()
    }
}

impl StubTextRecognizer {
    /// Creates an empty stub returning `Ok(Vec::new())`.
    pub fn new() -> Self {
        Self {
            lines: Vec::new(),
            error: None,
            calls: AtomicUsize::new(0),
        }
    }

    /// Creates a stub returning clones of `lines` on every invocation.
    pub fn with_lines(lines: Vec<RecognizedLine>) -> Self {
        Self {
            lines,
            error: None,
            calls: AtomicUsize::new(0),
        }
    }

    /// Creates a stub that always returns `Err(error)`.
    pub fn failing(error: VisionError) -> Self {
        Self {
            lines: Vec::new(),
            error: Some(error),
            calls: AtomicUsize::new(0),
        }
    }

    /// Returns the total number of [`TextRecognizer::recognize_lines`] invocations so far.
    pub fn call_count(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

impl TextRecognizer for StubTextRecognizer {
    fn recognize_lines(&self, _image: &RgbImage) -> Result<Vec<RecognizedLine>, VisionError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        if let Some(err) = &self.error {
            return Err(err.clone());
        }
        Ok(self.lines.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_send_sync<T: Send + Sync>() {}

    #[test]
    fn stub_text_recognizer_tracks_calls_clones_lines_and_propagates_errors() {
        assert_send_sync::<StubTextRecognizer>();

        let sample = vec![RecognizedLine {
            text: "Black Bear".to_owned(),
            rect: PixelRect {
                x: 4,
                y: 8,
                width: 96,
                height: 20,
            },
            confidence: 0.95,
        }];
        let img = RgbImage::new(16, 16);

        let stub = StubTextRecognizer::with_lines(sample.clone());
        assert_eq!(stub.call_count(), 0);

        let first = stub.recognize_lines(&img).unwrap();
        assert_eq!(first, sample);
        assert_eq!(stub.call_count(), 1);

        let second = stub.recognize_lines(&img).unwrap();
        assert_eq!(second, sample);
        assert_eq!(stub.call_count(), 2);

        let empty_stub = StubTextRecognizer::new();
        assert_eq!(empty_stub.recognize_lines(&img).unwrap(), Vec::new());
        assert_eq!(empty_stub.call_count(), 1);

        let failing_stub = StubTextRecognizer::failing(VisionError::OcrFailed("stub_failure"));
        assert_eq!(
            failing_stub.recognize_lines(&img),
            Err(VisionError::OcrFailed("stub_failure"))
        );
        assert_eq!(failing_stub.call_count(), 1);
    }
}
