//! Game-UI OCR preprocessing (`2x`–`3x` Lanczos3, dark-UI polarity inversion, contrast stretch,
//! white border padding) and lazy [`OcrsRecognizer`] wrapping `ocrs 0.14.0` (`D-06`, `D-08`).

use std::fmt;
use std::path::Path;

use image::imageops::{FilterType, resize};
use image::{GrayImage, Rgb, RgbImage};
use ocrs::{ImageSource, TextItem};

use crate::color::{bgr_to_luma, normalize_dark_ui_luma};
use crate::ocr::model_loader::{LazyOcrEngine, OcrModelPaths};
use crate::ocr::{RecognizedLine, TextRecognizer};
use crate::{PixelRect, VisionError};

/// Hard per-axis upper bound (`8192 px`) on preprocessed OCR images to prevent OOM DoS (`T-02-09`).
pub const MAX_PREPROCESSED_AXIS_PX: u32 = 8192;

/// Configuration for game-UI OCR image preprocessing (`D-08`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PreprocessConfig {
    pub min_upscale: u32,
    pub max_upscale: u32,
    pub small_crop_max_height_px: u32,
    pub padding_px: u32,
}

impl Default for PreprocessConfig {
    fn default() -> Self {
        Self {
            min_upscale: 2,
            max_upscale: 3,
            small_crop_max_height_px: 64,
            padding_px: 16,
        }
    }
}

/// Result of preprocessing an RGB ROI prior to neural text detection and recognition.
#[derive(Debug, Clone)]
pub struct PreprocessedImage {
    pub image: RgbImage,
    pub scale_factor: u32,
    pub padding_px: u32,
    pub original_width: u32,
    pub original_height: u32,
    pub is_uniform: bool,
}

/// Preprocesses a game-UI RGB crop for `ocrs` (`D-08`, `T-02-09`).
pub fn preprocess_for_ocr(input: &RgbImage, config: &PreprocessConfig) -> PreprocessedImage {
    let orig_w = input.width();
    let orig_h = input.height();
    if orig_w == 0 || orig_h == 0 {
        return PreprocessedImage {
            image: RgbImage::new(0, 0),
            scale_factor: 1,
            padding_px: 0,
            original_width: orig_w,
            original_height: orig_h,
            is_uniform: true,
        };
    }

    let pixel_count = (orig_w as usize).saturating_mul(orig_h as usize);
    let mut luma = Vec::with_capacity(pixel_count);
    let mut min_luma = u8::MAX;
    let mut max_luma = u8::MIN;
    for px in input.pixels() {
        let [r, g, b] = px.0;
        let y = bgr_to_luma(b, g, r);
        min_luma = min_luma.min(y);
        max_luma = max_luma.max(y);
        luma.push(y);
    }

    if max_luma.saturating_sub(min_luma) < 6 {
        return PreprocessedImage {
            image: RgbImage::new(0, 0),
            scale_factor: 1,
            padding_px: 0,
            original_width: orig_w,
            original_height: orig_h,
            is_uniform: true,
        };
    }

    let normalized = normalize_dark_ui_luma(&luma);

    let max_up = config.max_upscale.max(1);
    let min_up = config.min_upscale.clamp(1, max_up);
    let mut scale = if orig_h <= config.small_crop_max_height_px {
        max_up
    } else {
        min_up
    };

    let mut pad = config.padding_px;
    while scale > 1
        && (orig_w
            .saturating_mul(scale)
            .saturating_add(pad.saturating_mul(2))
            > MAX_PREPROCESSED_AXIS_PX
            || orig_h
                .saturating_mul(scale)
                .saturating_add(pad.saturating_mul(2))
                > MAX_PREPROCESSED_AXIS_PX)
    {
        scale -= 1;
    }

    let scaled_w = orig_w.saturating_mul(scale).min(MAX_PREPROCESSED_AXIS_PX);
    let scaled_h = orig_h.saturating_mul(scale).min(MAX_PREPROCESSED_AXIS_PX);
    let max_pad_w = MAX_PREPROCESSED_AXIS_PX.saturating_sub(scaled_w) / 2;
    let max_pad_h = MAX_PREPROCESSED_AXIS_PX.saturating_sub(scaled_h) / 2;
    pad = pad.min(max_pad_w).min(max_pad_h);

    let gray = GrayImage::from_raw(orig_w, orig_h, normalized).unwrap_or_else(|| {
        GrayImage::from_fn(orig_w, orig_h, |x, y| {
            let [r, g, b] = input.get_pixel(x, y).0;
            image::Luma([bgr_to_luma(b, g, r)])
        })
    });

    let resized = if scaled_w == orig_w && scaled_h == orig_h {
        gray
    } else {
        resize(&gray, scaled_w, scaled_h, FilterType::Lanczos3)
    };

    let out_w = scaled_w.saturating_add(pad.saturating_mul(2));
    let out_h = scaled_h.saturating_add(pad.saturating_mul(2));
    let mut padded = RgbImage::from_pixel(out_w, out_h, Rgb([255, 255, 255]));
    for y in 0..scaled_h {
        for x in 0..scaled_w {
            let v = resized.get_pixel(x, y).0[0];
            padded.put_pixel(x + pad, y + pad, Rgb([v, v, v]));
        }
    }

    PreprocessedImage {
        image: padded,
        scale_factor: scale,
        padding_px: pad,
        original_width: orig_w,
        original_height: orig_h,
        is_uniform: false,
    }
}

/// Maps a bounding rectangle `[left, top, right, bottom]` from preprocessed OCR coordinates
/// back into the original input ROI pixel space.
pub fn map_rect_to_input(raw_ltrb: [i32; 4], prep: &PreprocessedImage) -> PixelRect {
    if prep.original_width == 0 || prep.original_height == 0 {
        return PixelRect::default();
    }

    let scale = i32::try_from(prep.scale_factor.max(1)).unwrap_or(1);
    let pad = i32::try_from(prep.padding_px).unwrap_or(0);

    let x0 = raw_ltrb[0].saturating_sub(pad).max(0) / scale;
    let y0 = raw_ltrb[1].saturating_sub(pad).max(0) / scale;
    let x1 = raw_ltrb[2]
        .saturating_sub(pad)
        .max(0)
        .saturating_add(scale - 1)
        / scale;
    let y1 = raw_ltrb[3]
        .saturating_sub(pad)
        .max(0)
        .saturating_add(scale - 1)
        / scale;

    PixelRect {
        x: x0 as u32,
        y: y0 as u32,
        width: x1.saturating_sub(x0).max(1) as u32,
        height: y1.saturating_sub(y0).max(1) as u32,
    }
    .clamp_to(prep.original_width, prep.original_height)
}

/// Lazy pure-Rust `ocrs 0.14.0` recognizer implementing [`TextRecognizer`] (`D-06`, `D-08`).
pub struct OcrsRecognizer {
    engine: LazyOcrEngine,
    preprocess: PreprocessConfig,
}

impl fmt::Debug for OcrsRecognizer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OcrsRecognizer")
            .field("engine", &self.engine)
            .field("preprocess", &self.preprocess)
            .finish()
    }
}

impl OcrsRecognizer {
    /// Creates a lazy recognizer backed by explicit `.rten` file paths without loading weights.
    pub fn new(paths: OcrModelPaths) -> Self {
        Self {
            engine: LazyOcrEngine::new(paths),
            preprocess: PreprocessConfig::default(),
        }
    }

    /// Creates a lazy recognizer resolving both `.rten` filenames inside `model_dir`.
    pub fn from_model_dir(model_dir: &Path) -> Self {
        Self::new(OcrModelPaths::from_dir(model_dir))
    }

    /// Creates a lazy recognizer targeting the workspace's committed `data/models/` directory.
    pub fn workspace_default() -> Self {
        Self::new(OcrModelPaths::workspace_default())
    }

    /// Overrides the game-UI preprocessing configuration.
    pub fn with_preprocess(mut self, config: PreprocessConfig) -> Self {
        self.preprocess = config;
        self
    }

    /// Returns `true` only after the underlying `.rten` weights have been verified and loaded.
    pub fn is_loaded(&self) -> bool {
        self.engine.is_loaded()
    }
}

/// Probability threshold applied to `ocrs::OcrEngine::detect_text_pixels` when segmenting
/// clean single-column game-UI line bands.
///
/// The bundled `text-detection.rten` model outputs `~0.19..0.205` on uniform solid regions
/// (barely above `ocrs`'s internal `0.20` default threshold), whereas true text strokes peak
/// at `0.55..0.999`. Segmenting line bands at `0.45` eliminates blank-background false-positive
/// blobs cleanly before per-line recognition.
const LINE_MASK_THRESHOLD: f32 = 0.45;

/// Extracts tight horizontal `[x0, y0, x1, y1]` text line bands from a row-major `detect_text_pixels`
/// probability map of dimensions `(width, height)`.
fn segment_line_bands(mask: &[f32], width: u32, height: u32, scale: u32) -> Vec<[u32; 4]> {
    let w = width as usize;
    let h = height as usize;
    if w == 0 || h == 0 || mask.len() != w.saturating_mul(h) {
        return Vec::new();
    }

    let min_row_pixels = (scale.max(1) as usize).saturating_mul(3);
    let mut row_bounds: Vec<Option<(u32, u32)>> = Vec::with_capacity(h);
    for y in 0..h {
        let row = &mask[y * w..(y + 1) * w];
        let mut count = 0usize;
        let mut min_x = u32::MAX;
        let mut max_x = 0u32;
        for (x, &prob) in row.iter().enumerate() {
            if prob >= LINE_MASK_THRESHOLD {
                count += 1;
                let xu = x as u32;
                min_x = min_x.min(xu);
                max_x = max_x.max(xu);
            }
        }
        if count >= min_row_pixels {
            row_bounds.push(Some((min_x, max_x)));
        } else {
            row_bounds.push(None);
        }
    }

    // Group active rows into contiguous line bands, bridging tiny 1..=scale*2 vertical gaps
    // (e.g., dot over 'i' or slight kerning dips).
    let max_gap = (scale.max(1) as usize).saturating_mul(2);
    let min_band_height = (scale.max(1) as usize).saturating_mul(4);
    let mut bands = Vec::new();
    let mut y = 0usize;
    while y < h {
        if row_bounds[y].is_none() {
            y += 1;
            continue;
        }
        let start_y = y;
        let mut end_y = y;
        let mut min_x = u32::MAX;
        let mut max_x = 0u32;
        let mut gap = 0usize;
        while y < h {
            if let Some((rx0, rx1)) = row_bounds[y] {
                min_x = min_x.min(rx0);
                max_x = max_x.max(rx1);
                end_y = y;
                gap = 0;
            } else {
                gap += 1;
                if gap > max_gap {
                    break;
                }
            }
            y += 1;
        }
        if end_y.saturating_sub(start_y) + 1 >= min_band_height && max_x > min_x {
            bands.push([min_x, start_y as u32, max_x + 1, (end_y + 1) as u32]);
        }
    }

    bands
}

fn crop_subimage_with_white_border(
    img: &RgbImage,
    x0: u32,
    y0: u32,
    x1: u32,
    y1: u32,
    pad: u32,
) -> RgbImage {
    let crop_x0 = x0.saturating_sub(pad);
    let crop_y0 = y0.saturating_sub(pad);
    let crop_x1 = x1.saturating_add(pad).min(img.width());
    let crop_y1 = y1.saturating_add(pad).min(img.height());
    let cw = crop_x1.saturating_sub(crop_x0).min(MAX_PREPROCESSED_AXIS_PX);
    let ch = crop_y1.saturating_sub(crop_y0).min(MAX_PREPROCESSED_AXIS_PX);
    let safe_pad = pad
        .min(MAX_PREPROCESSED_AXIS_PX.saturating_sub(cw) / 2)
        .min(MAX_PREPROCESSED_AXIS_PX.saturating_sub(ch) / 2);

    let mut out = RgbImage::from_pixel(
        cw.saturating_add(safe_pad.saturating_mul(2)),
        ch.saturating_add(safe_pad.saturating_mul(2)),
        Rgb([255, 255, 255]),
    );
    for dy in 0..ch {
        for dx in 0..cw {
            out.put_pixel(
                dx + safe_pad,
                dy + safe_pad,
                *img.get_pixel(crop_x0 + dx, crop_y0 + dy),
            );
        }
    }
    out
}

impl TextRecognizer for OcrsRecognizer {
    fn recognize_lines(&self, image: &RgbImage) -> Result<Vec<RecognizedLine>, VisionError> {
        if image.width() == 0 || image.height() == 0 {
            return Ok(Vec::new());
        }

        let prep = preprocess_for_ocr(image, &self.preprocess);
        if prep.is_uniform || prep.image.width() == 0 || prep.image.height() == 0 {
            return Ok(Vec::new());
        }

        let engine = self.engine.get_or_load()?;
        let full_src = ImageSource::from_bytes(prep.image.as_raw(), prep.image.dimensions())
            .map_err(|_| VisionError::OcrFailed("image_source"))?;
        let full_input = engine
            .prepare_input(full_src)
            .map_err(|_| VisionError::OcrFailed("prepare"))?;
        let mask = engine
            .detect_text_pixels(&full_input)
            .map_err(|_| VisionError::OcrFailed("detect"))?;
        let (pw, ph) = prep.image.dimensions();
        let bands = segment_line_bands(&mask.into_data(), pw, ph, prep.scale_factor);

        let mut lines = Vec::with_capacity(bands.len());
        let pad = prep.scale_factor.max(1).saturating_mul(4);

        for [bx0, by0, bx1, by1] in bands {
            let band_img =
                crop_subimage_with_white_border(&prep.image, bx0, by0, bx1, by1, pad);
            let band_src = ImageSource::from_bytes(band_img.as_raw(), band_img.dimensions())
                .map_err(|_| VisionError::OcrFailed("image_source"))?;
            let band_input = engine
                .prepare_input(band_src)
                .map_err(|_| VisionError::OcrFailed("prepare"))?;
            let words = engine
                .detect_words(&band_input)
                .map_err(|_| VisionError::OcrFailed("detect"))?;
            if words.is_empty() {
                continue;
            }
            let line_rects = engine.find_text_lines(&band_input, &words);
            let recognized = engine
                .recognize_text(&band_input, &line_rects)
                .map_err(|_| VisionError::OcrFailed("recognize"))?;

            // Collect recognized pieces in this single horizontal band sorted left-to-right.
            let mut band_pieces: Vec<(i32, String, f32)> = Vec::new();
            for line in recognized.into_iter().flatten() {
                let text = line.to_string();
                let trimmed = text.trim();
                if trimmed.is_empty() {
                    continue;
                }
                let r = line.bounding_rect();
                let total_chars = line.chars().len().max(1) as f32;
                let printable_chars = line
                    .chars()
                    .iter()
                    .filter(|c| !c.char.is_control())
                    .count() as f32;
                let confidence = (printable_chars / total_chars).clamp(0.0, 1.0);
                band_pieces.push((r.left(), trimmed.to_owned(), confidence));
            }
            if band_pieces.is_empty() {
                continue;
            }
            band_pieces.sort_by_key(|(left, _, _)| *left);

            let joined_text = band_pieces
                .iter()
                .map(|(_, t, _)| t.as_str())
                .collect::<Vec<_>>()
                .join(" ");
            let mean_conf = (band_pieces.iter().map(|(_, _, c)| *c).sum::<f32>()
                / (band_pieces.len() as f32))
                .clamp(0.0, 1.0);

            let rect = map_rect_to_input(
                [bx0 as i32, by0 as i32, bx1 as i32, by1 as i32],
                &prep,
            );
            if rect.is_empty() {
                continue;
            }

            lines.push(RecognizedLine {
                text: joined_text,
                rect,
                confidence: mean_conf,
            });
        }

        lines.sort_by_key(|l| (l.rect.y, l.rect.x));
        Ok(lines)
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use ab_glyph::{FontVec, PxScale};
    use image::Rgb;
    use imageproc::drawing::draw_text_mut;

    use super::*;

    fn load_fixture_font() -> FontVec {
        let font_path =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/fonts/Roboto-Bold.ttf");
        let bytes = fs::read(&font_path).unwrap();
        FontVec::try_from_vec(bytes).unwrap()
    }

    #[test]
    fn empty_and_uniform_blank_rois_return_empty_without_loading_models() {
        let recognizer =
            OcrsRecognizer::from_model_dir(Path::new("nonexistent_dir_must_not_be_read"));
        assert!(!recognizer.is_loaded());

        // 0x0 empty image
        let empty = RgbImage::new(0, 0);
        assert_eq!(recognizer.recognize_lines(&empty).unwrap(), Vec::new());
        assert!(!recognizer.is_loaded());

        // Uniform solid dark 64x32 image
        let blank = RgbImage::from_pixel(64, 32, Rgb([40, 28, 20]));
        assert_eq!(recognizer.recognize_lines(&blank).unwrap(), Vec::new());
        assert!(!recognizer.is_loaded());
    }

    #[test]
    fn preprocess_inverts_dark_ui_preserves_light_ui_adds_white_padding_and_caps_axis() {
        let cfg = PreprocessConfig::default();

        // Small dark-UI crop (120x24) with bright white horizontal strokes
        let mut dark = RgbImage::from_pixel(120, 24, Rgb([40, 28, 20]));
        for x in 20..100 {
            for y in 8..16 {
                dark.put_pixel(x, y, Rgb([245, 245, 245]));
            }
        }
        let prep_dark = preprocess_for_ocr(&dark, &cfg);
        assert!(!prep_dark.is_uniform);
        assert_eq!(prep_dark.scale_factor, 3);
        assert_eq!(prep_dark.padding_px, cfg.padding_px);
        assert_eq!(
            prep_dark.image.dimensions(),
            (120 * 3 + 2 * cfg.padding_px, 24 * 3 + 2 * cfg.padding_px)
        );
        // Border pixel is pure white
        assert_eq!(prep_dark.image.get_pixel(0, 0).0, [255, 255, 255]);
        // Inverted interior background near corner of scaled crop is bright (> 200)
        let bg_sample = prep_dark.image.get_pixel(cfg.padding_px + 2, cfg.padding_px + 2).0[0];
        assert!(bg_sample > 200, "expected bright inverted bg, got {bg_sample}");
        // Inverted stroke pixel in middle is dark (< 60)
        let fg_sample = prep_dark
            .image
            .get_pixel(cfg.padding_px + 50 * 3, cfg.padding_px + 12 * 3)
            .0[0];
        assert!(fg_sample < 60, "expected dark inverted stroke, got {fg_sample}");

        // Larger light-background crop (400x200) -> 2x upscale, no inversion
        let mut light = RgbImage::from_pixel(400, 200, Rgb([240, 240, 240]));
        for x in 50..350 {
            for y in 80..120 {
                light.put_pixel(x, y, Rgb([30, 30, 30]));
            }
        }
        let prep_light = preprocess_for_ocr(&light, &cfg);
        assert!(!prep_light.is_uniform);
        assert_eq!(prep_light.scale_factor, 2);
        assert_eq!(
            prep_light.image.dimensions(),
            (400 * 2 + 2 * cfg.padding_px, 200 * 2 + 2 * cfg.padding_px)
        );
        let light_bg = prep_light
            .image
            .get_pixel(cfg.padding_px + 4, cfg.padding_px + 4)
            .0[0];
        assert!(light_bg > 200, "expected light bg preserved, got {light_bg}");

        // Very wide crop (5000x100) must clamp scale factor to respect MAX_PREPROCESSED_AXIS_PX
        let mut wide = RgbImage::from_pixel(5000, 100, Rgb([35, 35, 35]));
        for x in 100..200 {
            for y in 20..80 {
                wide.put_pixel(x, y, Rgb([240, 240, 240]));
            }
        }
        let prep_wide = preprocess_for_ocr(&wide, &cfg);
        assert!(!prep_wide.is_uniform);
        assert_eq!(prep_wide.scale_factor, 1);
        assert!(prep_wide.image.width() <= MAX_PREPROCESSED_AXIS_PX);
        assert!(prep_wide.image.height() <= MAX_PREPROCESSED_AXIS_PX);
    }

    #[test]
    fn map_rect_to_input_removes_padding_unscales_and_clamps_defensively() {
        let prep = PreprocessedImage {
            image: RgbImage::new(392, 104),
            scale_factor: 3,
            padding_px: 16,
            original_width: 120,
            original_height: 24,
            is_uniform: false,
        };

        // Exact unmapping: padded [16 + 10*3, 16 + 4*3, 16 + 50*3, 16 + 18*3] -> (10, 4, 40, 14)
        let mapped = map_rect_to_input([46, 28, 166, 70], &prep);
        assert_eq!(
            mapped,
            PixelRect {
                x: 10,
                y: 4,
                width: 40,
                height: 14,
            }
        );

        // Negative and out-of-bounds coordinates clamp cleanly without panic/underflow
        let clamped = map_rect_to_input([-20, -10, 9999, 9999], &prep);
        assert_eq!(
            clamped,
            PixelRect {
                x: 0,
                y: 0,
                width: 120,
                height: 24,
            }
        );

        // Defensive zero scale_factor and zero dimensions never divide by zero
        let zero_scale = PreprocessedImage {
            scale_factor: 0,
            ..prep.clone()
        };
        let safe = map_rect_to_input([20, 20, 40, 30], &zero_scale);
        assert!(safe.right() <= 120 && safe.bottom() <= 24);

        let zero_dims = PreprocessedImage {
            original_width: 0,
            original_height: 0,
            ..prep
        };
        assert_eq!(map_rect_to_input([10, 10, 50, 30], &zero_dims), PixelRect::default());
    }

    #[test]
    fn lazy_ocrs_recognizer_loads_real_models_and_returns_sorted_in_bounds_lines() {
        let font = load_fixture_font();
        let mut img = RgbImage::from_pixel(360, 84, Rgb([45, 32, 22]));
        draw_text_mut(&mut img, Rgb([255, 220, 100]), 16, 12, PxScale::from(24.0), &font, "Black Bear");
        draw_text_mut(
            &mut img,
            Rgb([245, 245, 245]),
            16,
            46,
            PxScale::from(22.0),
            &font,
            "Collect 50,000 Pollen",
        );

        let recognizer = OcrsRecognizer::workspace_default();
        assert!(!recognizer.is_loaded());

        let lines = recognizer.recognize_lines(&img).unwrap();
        assert!(recognizer.is_loaded());
        assert!(
            lines.len() >= 2,
            "expected at least 2 recognized lines, got {:?}",
            lines
        );

        for pair in lines.windows(2) {
            assert!(
                (pair[0].rect.y, pair[0].rect.x) <= (pair[1].rect.y, pair[1].rect.x),
                "lines must be sorted top-to-bottom: {:?}",
                lines
            );
        }

        for line in &lines {
            assert!(!line.text.trim().is_empty());
            assert!(line.confidence.is_finite() && (0.0..=1.0).contains(&line.confidence));
            assert!(line.rect.right() <= img.width());
            assert!(line.rect.bottom() <= img.height());
            assert!(!line.rect.is_empty());
        }
    }
}
