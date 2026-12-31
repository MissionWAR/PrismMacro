//! Deterministic `ChaCha8Rng`-seeded vision perturbation transforms (`D-03`).
//!
//! Provides pure BGRA8 image perturbations (brightness/contrast shifts, BSS night-tint shifts,
//! edge-clamped 2–4 px positional jitter, and DPI-aware Chat/Leaderboard/TopBanner HUD occlusions)
//! for offline regression testing against versioned screenshot fixtures.

use prism_ports::FrameBuffer;
use rand::{RngExt, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

use crate::color::bgr_to_luma;
use crate::profile::{RoiId, VisionProfile};
use crate::viewport::ViewportMapper;
use crate::{PixelRect, VisionError};

/// Default deterministic seed (`"PRISM_P2"` in ASCII) for vision perturbation suites (`D-03`).
pub const DEFAULT_PERTURB_SEED: u64 = 0x5052_4953_4D5F_5032;

/// Maximum permitted positional jitter magnitude in pixels (`D-03`).
pub const MAX_JITTER_PX: i32 = 4;

/// Supported Roblox / BSS HUD occlusion overlays synthesized during perturbation testing (`D-03`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OcclusionKind {
    Chat,
    Leaderboard,
    TopBanner,
}

/// Linear contrast + additive brightness shift parameters applied to RGB channels.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BrightnessContrastParams {
    pub brightness_delta: f32,
    pub contrast_factor: f32,
}

impl Default for BrightnessContrastParams {
    fn default() -> Self {
        Self {
            brightness_delta: 0.0,
            contrast_factor: 1.0,
        }
    }
}

impl BrightnessContrastParams {
    /// Returns finite, bounded brightness/contrast parameters without panicking on `NaN`/`Inf`.
    pub fn sanitized(self) -> Self {
        let brightness_delta = if self.brightness_delta.is_finite() {
            self.brightness_delta.clamp(-255.0, 255.0)
        } else {
            0.0
        };
        let contrast_factor = if self.contrast_factor.is_finite() {
            self.contrast_factor.clamp(0.0, 4.0)
        } else {
            1.0
        };
        Self {
            brightness_delta,
            contrast_factor,
        }
    }
}

/// BSS night-lighting simulation parameters (dimming RGB while shifting slightly toward blue).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct NightTintParams {
    pub luminance_scale: f32,
    pub red_scale: f32,
    pub green_scale: f32,
    pub blue_boost: f32,
}

impl Default for NightTintParams {
    fn default() -> Self {
        Self {
            luminance_scale: 0.68,
            red_scale: 0.80,
            green_scale: 0.90,
            blue_boost: 22.0,
        }
    }
}

impl NightTintParams {
    /// Returns finite, bounded night-tint parameters with safe defaults for non-finite inputs.
    pub fn sanitized(self) -> Self {
        let defaults = Self::default();
        Self {
            luminance_scale: if self.luminance_scale.is_finite() {
                self.luminance_scale.clamp(0.25, 1.25)
            } else {
                defaults.luminance_scale
            },
            red_scale: if self.red_scale.is_finite() {
                self.red_scale.clamp(0.30, 1.20)
            } else {
                defaults.red_scale
            },
            green_scale: if self.green_scale.is_finite() {
                self.green_scale.clamp(0.30, 1.20)
            } else {
                defaults.green_scale
            },
            blue_boost: if self.blue_boost.is_finite() {
                self.blue_boost.clamp(0.0, 64.0)
            } else {
                defaults.blue_boost
            },
        }
    }
}

/// Pixel translation offset for edge-clamped positional jitter (`D-03`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct JitterParams {
    pub dx: i32,
    pub dy: i32,
}

/// Bounds governing deterministic seeded perturbation generation (`D-03`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PerturbationPresetConfig {
    pub max_brightness_delta: f32,
    pub min_contrast_factor: f32,
    pub max_contrast_factor: f32,
    pub min_jitter_px: u8,
    pub max_jitter_px: u8,
}

impl Default for PerturbationPresetConfig {
    fn default() -> Self {
        Self {
            max_brightness_delta: 22.0,
            min_contrast_factor: 0.88,
            max_contrast_factor: 1.14,
            min_jitter_px: 2,
            max_jitter_px: 4,
        }
    }
}

impl PerturbationPresetConfig {
    /// Returns a sanitized preset configuration with valid finite bounds and `min <= max`.
    pub fn sanitized(self) -> Self {
        let defaults = Self::default();
        let max_brightness_delta = if self.max_brightness_delta.is_finite() {
            self.max_brightness_delta.abs().clamp(0.0, 64.0)
        } else {
            defaults.max_brightness_delta
        };
        let min_c_raw = if self.min_contrast_factor.is_finite() {
            self.min_contrast_factor.clamp(0.5, 1.5)
        } else {
            defaults.min_contrast_factor
        };
        let max_c_raw = if self.max_contrast_factor.is_finite() {
            self.max_contrast_factor.clamp(0.5, 1.5)
        } else {
            defaults.max_contrast_factor
        };
        let (min_contrast_factor, max_contrast_factor) = if min_c_raw <= max_c_raw {
            (min_c_raw, max_c_raw)
        } else {
            (max_c_raw, min_c_raw)
        };
        let min_jitter_px = self.min_jitter_px.clamp(1, MAX_JITTER_PX as u8);
        let max_jitter_px = self.max_jitter_px.clamp(min_jitter_px, MAX_JITTER_PX as u8);
        Self {
            max_brightness_delta,
            min_contrast_factor,
            max_contrast_factor,
            min_jitter_px,
            max_jitter_px,
        }
    }
}

/// Composable perturbation recipe generated deterministically from a seed (`D-03`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PerturbationSpec {
    pub label: String,
    pub seed: u64,
    pub brightness_contrast: Option<BrightnessContrastParams>,
    pub night_tint: Option<NightTintParams>,
    pub jitter: Option<JitterParams>,
    pub occlusions: Vec<OcclusionKind>,
}

fn clamp_u8(value: f32) -> u8 {
    value.round().clamp(0.0, 255.0) as u8
}

/// Applies brightness and contrast shifts to a BGRA8 frame buffer while preserving alpha.
pub fn apply_brightness_contrast(
    frame: &FrameBuffer,
    params: BrightnessContrastParams,
) -> Result<FrameBuffer, VisionError> {
    crate::validate_frame_buffer(frame)?;
    let params = params.sanitized();

    let mut out = frame.clone();
    for px in out.bgra_pixels.as_chunks_mut::<4>().0 {
        let b = ((f32::from(px[0]) - 128.0) * params.contrast_factor
            + 128.0
            + params.brightness_delta)
            .round()
            .clamp(0.0, 255.0) as u8;
        let g = ((f32::from(px[1]) - 128.0) * params.contrast_factor
            + 128.0
            + params.brightness_delta)
            .round()
            .clamp(0.0, 255.0) as u8;
        let r = ((f32::from(px[2]) - 128.0) * params.contrast_factor
            + 128.0
            + params.brightness_delta)
            .round()
            .clamp(0.0, 255.0) as u8;
        px[0] = b;
        px[1] = g;
        px[2] = r;
    }

    Ok(out)
}

/// Applies a BSS night-lighting color tint to a BGRA8 frame buffer while preserving alpha.
pub fn apply_night_tint(
    frame: &FrameBuffer,
    params: NightTintParams,
) -> Result<FrameBuffer, VisionError> {
    crate::validate_frame_buffer(frame)?;
    let params = params.sanitized();

    let r_mult = params.luminance_scale * params.red_scale;
    let g_mult = params.luminance_scale * params.green_scale;
    let b_mult = params.luminance_scale;

    let mut out = frame.clone();
    for px in out.bgra_pixels.as_chunks_mut::<4>().0 {
        // Weight additive moonlight blue boost quadratically by pixel value so daytime scenes
        // gain a cool blue night cast while dark neutral UI tracks/borders keep low saturation.
        let max_norm = f32::from(px[0].max(px[1]).max(px[2])) / 255.0;
        let blue_boost = params.blue_boost * max_norm * max_norm;
        let b = clamp_u8(f32::from(px[0]) * b_mult + blue_boost);
        let g = clamp_u8(f32::from(px[1]) * g_mult);
        let r = clamp_u8(f32::from(px[2]) * r_mult);
        px[0] = b;
        px[1] = g;
        px[2] = r;
    }

    Ok(out)
}

/// Applies edge-clamped positional pixel jitter `(dx, dy)` to a BGRA8 frame buffer.
pub fn apply_positional_jitter(
    frame: &FrameBuffer,
    params: JitterParams,
) -> Result<FrameBuffer, VisionError> {
    crate::validate_frame_buffer(frame)?;

    let width = frame.width as usize;
    let height = frame.height as usize;
    let max_x = (frame.width - 1) as i64;
    let max_y = (frame.height - 1) as i64;
    let dx = i64::from(params.dx);
    let dy = i64::from(params.dy);

    let mut out_pixels = vec![0u8; frame.bgra_pixels.len()];
    let row_bytes = width * 4;

    for y in 0..height {
        let src_y = (y as i64 - dy).clamp(0, max_y) as usize;
        let src_row_start = src_y * row_bytes;
        let dst_row_start = y * row_bytes;
        for x in 0..width {
            let src_x = (x as i64 - dx).clamp(0, max_x) as usize;
            let src_idx = src_row_start + src_x * 4;
            let dst_idx = dst_row_start + x * 4;
            out_pixels[dst_idx..dst_idx + 4]
                .copy_from_slice(&frame.bgra_pixels[src_idx..src_idx + 4]);
        }
    }

    Ok(FrameBuffer {
        width: frame.width,
        height: frame.height,
        dpi_scale: frame.dpi_scale,
        captured_at_ms: frame.captured_at_ms,
        bgra_pixels: out_pixels,
    })
}

fn resolve_occlusion_roi(
    frame: &FrameBuffer,
    profile: &VisionProfile,
    kind: OcclusionKind,
) -> PixelRect {
    let mapper = ViewportMapper::new(profile);
    match kind {
        OcclusionKind::Chat => mapper.resolve_proportional_roi(
            frame.width,
            frame.height,
            frame.dpi_scale,
            RoiId::ChatOverlay,
        ),
        OcclusionKind::Leaderboard => mapper.resolve_proportional_roi(
            frame.width,
            frame.height,
            frame.dpi_scale,
            RoiId::LeaderboardOverlay,
        ),
        OcclusionKind::TopBanner => {
            let topbar = mapper.resolve_proportional_roi(
                frame.width,
                frame.height,
                frame.dpi_scale,
                RoiId::Topbar,
            );
            let x = (frame.width as f32 * 0.24).round() as u32;
            let width = (frame.width as f32 * 0.52).round() as u32;
            let y = topbar.bottom();
            let height = (28.0 * ViewportMapper::effective_dpi_scale(frame.dpi_scale))
                .round()
                .max(1.0) as u32;
            PixelRect {
                x,
                y,
                width,
                height,
            }
            .clamp_to(frame.width, frame.height)
        }
    }
}

/// Renders a translucent Roblox/BSS HUD occlusion overlay strictly inside its DPI-aware ROI.
pub fn apply_hud_occlusion(
    frame: &FrameBuffer,
    profile: &VisionProfile,
    kind: OcclusionKind,
) -> Result<FrameBuffer, VisionError> {
    crate::validate_frame_buffer(frame)?;

    let roi = resolve_occlusion_roi(frame, profile, kind).clamp_to(frame.width, frame.height);
    let mut out = frame.clone();
    if roi.is_empty() {
        return Ok(out);
    }

    let overlay_bgr: [f32; 3] = match kind {
        OcclusionKind::Chat | OcclusionKind::Leaderboard => [34.0, 29.0, 26.0],
        OcclusionKind::TopBanner => [46.0, 36.0, 28.0],
    };
    const OVERLAY_ALPHA: f32 = 0.80;
    const BACKDROP_WEIGHT: f32 = 1.0 - OVERLAY_ALPHA;

    let stride = (frame.width as usize) * 4;
    for y in roi.y..roi.bottom() {
        let row_base = (y as usize) * stride;
        for x in roi.x..roi.right() {
            let idx = row_base + (x as usize) * 4;
            let src_b = out.bgra_pixels[idx];
            let src_g = out.bgra_pixels[idx + 1];
            let src_r = out.bgra_pixels[idx + 2];
            // Frosted charcoal blend against source luminance keeps translucent backdrop variation
            // while maintaining Roblox's low-saturation dark panel appearance over any field color.
            let src_luma = f32::from(bgr_to_luma(src_b, src_g, src_r));
            out.bgra_pixels[idx] =
                clamp_u8(overlay_bgr[0] * OVERLAY_ALPHA + src_luma * BACKDROP_WEIGHT);
            out.bgra_pixels[idx + 1] =
                clamp_u8(overlay_bgr[1] * OVERLAY_ALPHA + src_luma * BACKDROP_WEIGHT);
            out.bgra_pixels[idx + 2] =
                clamp_u8(overlay_bgr[2] * OVERLAY_ALPHA + src_luma * BACKDROP_WEIGHT);
        }
    }

    // Paint subtle light-gray horizontal text-line accents strictly inside the inner band so
    // `detect_hud_anchors_and_hygiene` recognizes `chat_open` / `leaderboard_open` cleanly while
    // keeping top/side margins dark and every pixel outside `roi` byte-identical.
    let pad_x = (roi.width / 8).max(6);
    let pad_y = match kind {
        OcclusionKind::TopBanner => (roi.height / 4).max(2),
        OcclusionKind::Chat | OcclusionKind::Leaderboard => (roi.height / 8).max(6),
    };
    if roi.width > pad_x.saturating_mul(2) && roi.height > pad_y.saturating_mul(2) {
        let text_x_start = roi.x + pad_x;
        let text_x_end = roi.right() - pad_x;
        let text_y_start = roi.y + pad_y;
        let text_y_end = roi.bottom() - pad_y;
        let line_height = match kind {
            OcclusionKind::TopBanner => (text_y_end.saturating_sub(text_y_start)).clamp(2, 6),
            OcclusionKind::Chat | OcclusionKind::Leaderboard => 5,
        };
        let line_pitch = match kind {
            OcclusionKind::TopBanner => text_y_end.saturating_sub(text_y_start).max(1),
            OcclusionKind::Chat | OcclusionKind::Leaderboard => 18,
        };
        let text_bgr: [f32; 3] = [208.0, 206.0, 204.0];
        const TEXT_ALPHA: f32 = 0.85;
        const TEXT_BG: f32 = 1.0 - TEXT_ALPHA;

        let mut line_y = text_y_start;
        while line_y < text_y_end {
            let band_end = line_y.saturating_add(line_height).min(text_y_end);
            for y in line_y..band_end {
                let row_base = (y as usize) * stride;
                for x in text_x_start..text_x_end {
                    let idx = row_base + (x as usize) * 4;
                    out.bgra_pixels[idx] = clamp_u8(
                        text_bgr[0] * TEXT_ALPHA + f32::from(out.bgra_pixels[idx]) * TEXT_BG,
                    );
                    out.bgra_pixels[idx + 1] = clamp_u8(
                        text_bgr[1] * TEXT_ALPHA + f32::from(out.bgra_pixels[idx + 1]) * TEXT_BG,
                    );
                    out.bgra_pixels[idx + 2] = clamp_u8(
                        text_bgr[2] * TEXT_ALPHA + f32::from(out.bgra_pixels[idx + 2]) * TEXT_BG,
                    );
                }
            }
            line_y = line_y.saturating_add(line_pitch);
        }
    }

    Ok(out)
}

/// Applies all enabled stages of `spec` sequentially to `frame`.
pub fn apply_perturbation(
    frame: &FrameBuffer,
    profile: &VisionProfile,
    spec: &PerturbationSpec,
) -> Result<FrameBuffer, VisionError> {
    crate::validate_frame_buffer(frame)?;

    let mut current = frame.clone();
    if let Some(bc) = spec.brightness_contrast {
        current = apply_brightness_contrast(&current, bc)?;
    }
    if let Some(nt) = spec.night_tint {
        current = apply_night_tint(&current, nt)?;
    }
    if let Some(jitter) = spec.jitter {
        current = apply_positional_jitter(&current, jitter)?;
    }
    for &kind in &spec.occlusions {
        current = apply_hud_occlusion(&current, profile, kind)?;
    }

    Ok(current)
}

fn sample_f32_inclusive(rng: &mut ChaCha8Rng, lo: f32, hi: f32) -> f32 {
    if (hi - lo).abs() <= f32::EPSILON {
        lo
    } else {
        rng.random_range(lo..=hi)
    }
}

fn sample_signed_jitter(rng: &mut ChaCha8Rng, min_px: u8, max_px: u8) -> i32 {
    let mag = i32::from(rng.random_range(min_px..=max_px));
    if rng.random_range(0u8..=1u8) == 0 {
        -mag
    } else {
        mag
    }
}

fn sample_brightness_contrast(
    rng: &mut ChaCha8Rng,
    config: PerturbationPresetConfig,
) -> BrightnessContrastParams {
    let min_mag = 6.0f32.min(config.max_brightness_delta);
    let mag = sample_f32_inclusive(rng, min_mag, config.max_brightness_delta);
    let sign = if rng.random_range(0u8..=1u8) == 0 {
        -1.0
    } else {
        1.0
    };
    let contrast_factor =
        sample_f32_inclusive(rng, config.min_contrast_factor, config.max_contrast_factor);
    BrightnessContrastParams {
        brightness_delta: mag * sign,
        contrast_factor,
    }
}

fn sample_night_tint(rng: &mut ChaCha8Rng) -> NightTintParams {
    NightTintParams {
        luminance_scale: sample_f32_inclusive(rng, 0.58, 0.76),
        red_scale: sample_f32_inclusive(rng, 0.74, 0.86),
        green_scale: sample_f32_inclusive(rng, 0.84, 0.94),
        blue_boost: sample_f32_inclusive(rng, 16.0, 28.0),
    }
}

fn sample_jitter_pair(rng: &mut ChaCha8Rng, config: PerturbationPresetConfig) -> JitterParams {
    JitterParams {
        dx: sample_signed_jitter(rng, config.min_jitter_px, config.max_jitter_px),
        dy: sample_signed_jitter(rng, config.min_jitter_px, config.max_jitter_px),
    }
}

/// Deterministically generates 7 labeled perturbation recipes from `base_seed` via `ChaCha8Rng`.
pub fn generate_seeded_perturbations(
    base_seed: u64,
    config: PerturbationPresetConfig,
) -> Vec<PerturbationSpec> {
    let cfg = config.sanitized();
    let mut rng = ChaCha8Rng::seed_from_u64(base_seed);

    let bc_1 = sample_brightness_contrast(&mut rng, cfg);
    let nt_2 = sample_night_tint(&mut rng);
    let jit_3 = sample_jitter_pair(&mut rng, cfg);
    let bc_4 = sample_brightness_contrast(&mut rng, cfg);
    let nt_4 = sample_night_tint(&mut rng);
    let jit_4 = sample_jitter_pair(&mut rng, cfg);
    let jit_5 = sample_jitter_pair(&mut rng, cfg);
    let jit_6 = sample_jitter_pair(&mut rng, cfg);
    let bc_7 = sample_brightness_contrast(&mut rng, cfg);

    vec![
        PerturbationSpec {
            label: "brightness_contrast".to_owned(),
            seed: base_seed,
            brightness_contrast: Some(bc_1),
            night_tint: None,
            jitter: None,
            occlusions: Vec::new(),
        },
        PerturbationSpec {
            label: "night_tint".to_owned(),
            seed: base_seed.wrapping_add(1),
            brightness_contrast: None,
            night_tint: Some(nt_2),
            jitter: None,
            occlusions: Vec::new(),
        },
        PerturbationSpec {
            label: "positional_jitter".to_owned(),
            seed: base_seed.wrapping_add(2),
            brightness_contrast: None,
            night_tint: None,
            jitter: Some(jit_3),
            occlusions: Vec::new(),
        },
        PerturbationSpec {
            label: "lighting_and_jitter".to_owned(),
            seed: base_seed.wrapping_add(3),
            brightness_contrast: Some(bc_4),
            night_tint: Some(nt_4),
            jitter: Some(jit_4),
            occlusions: Vec::new(),
        },
        PerturbationSpec {
            label: "chat_occlusion".to_owned(),
            seed: base_seed.wrapping_add(4),
            brightness_contrast: None,
            night_tint: None,
            jitter: Some(jit_5),
            occlusions: vec![OcclusionKind::Chat],
        },
        PerturbationSpec {
            label: "leaderboard_occlusion".to_owned(),
            seed: base_seed.wrapping_add(5),
            brightness_contrast: None,
            night_tint: None,
            jitter: Some(jit_6),
            occlusions: vec![OcclusionKind::Leaderboard],
        },
        PerturbationSpec {
            label: "top_banner_occlusion".to_owned(),
            seed: base_seed.wrapping_add(6),
            brightness_contrast: Some(bc_7),
            night_tint: None,
            jitter: None,
            occlusions: vec![OcclusionKind::TopBanner],
        },
    ]
}

#[cfg(test)]
mod tests {
    use prism_ports::FrameBuffer;

    use super::*;
    use crate::profile::{RoiId, VisionProfile};
    use crate::viewport::ViewportMapper;

    fn make_frame(width: u32, height: u32, dpi_scale: f32, bgra: [u8; 4]) -> FrameBuffer {
        let mut pixels = vec![0u8; (width as usize) * (height as usize) * 4];
        for chunk in pixels.as_chunks_mut::<4>().0 {
            *chunk = bgra;
        }
        FrameBuffer {
            width,
            height,
            dpi_scale,
            captured_at_ms: 12_345,
            bgra_pixels: pixels,
        }
    }

    fn set_pixel(frame: &mut FrameBuffer, x: u32, y: u32, bgra: [u8; 4]) {
        let idx = ((y as usize) * (frame.width as usize) + (x as usize)) * 4;
        frame.bgra_pixels[idx..idx + 4].copy_from_slice(&bgra);
    }

    fn get_pixel(frame: &FrameBuffer, x: u32, y: u32) -> [u8; 4] {
        let idx = ((y as usize) * (frame.width as usize) + (x as usize)) * 4;
        [
            frame.bgra_pixels[idx],
            frame.bgra_pixels[idx + 1],
            frame.bgra_pixels[idx + 2],
            frame.bgra_pixels[idx + 3],
        ]
    }

    #[test]
    fn seeded_perturbations_are_bit_exact_reproducible_distinct_across_seeds_and_bounded_jitter() {
        let profile = VisionProfile::embedded_default().unwrap();
        let specs_a =
            generate_seeded_perturbations(DEFAULT_PERTURB_SEED, PerturbationPresetConfig::default());
        let specs_b =
            generate_seeded_perturbations(DEFAULT_PERTURB_SEED, PerturbationPresetConfig::default());
        let specs_other = generate_seeded_perturbations(
            DEFAULT_PERTURB_SEED.wrapping_add(1),
            PerturbationPresetConfig::default(),
        );

        assert_eq!(specs_a, specs_b, "identical seeds must produce bit-exact specs");
        assert_eq!(specs_a.len(), 7, "expected 7 labeled perturbation presets");
        assert_ne!(
            specs_a, specs_other,
            "different seeds must produce distinct perturbation parameters"
        );

        let labels: Vec<&str> = specs_a.iter().map(|s| s.label.as_str()).collect();
        assert_eq!(
            labels,
            vec![
                "brightness_contrast",
                "night_tint",
                "positional_jitter",
                "lighting_and_jitter",
                "chat_occlusion",
                "leaderboard_occlusion",
                "top_banner_occlusion",
            ]
        );

        let mut jitter_count = 0usize;
        for spec in &specs_a {
            if let Some(j) = spec.jitter {
                jitter_count += 1;
                assert!(
                    (2..=4).contains(&j.dx.abs()),
                    "spec {} had |dx|={} outside 2..=4",
                    spec.label,
                    j.dx.abs()
                );
                assert!(
                    (2..=4).contains(&j.dy.abs()),
                    "spec {} had |dy|={} outside 2..=4",
                    spec.label,
                    j.dy.abs()
                );
            }
        }
        assert!(
            jitter_count >= 4,
            "expected at least 4 specs exercising 2..=4 px positional jitter"
        );

        let mut base = make_frame(320, 180, 1.0, [220, 180, 120, 255]);
        // Paint a centered non-uniform feature block so positional jitter visibly shifts pixels.
        for y in 70..110 {
            for x in 120..200 {
                set_pixel(&mut base, x, y, [40, 160, 235, 255]);
            }
        }
        for spec in &specs_a {
            let out_a = apply_perturbation(&base, &profile, spec).unwrap();
            let out_b = apply_perturbation(&base, &profile, spec).unwrap();
            assert_eq!(
                out_a.bgra_pixels, out_b.bgra_pixels,
                "apply_perturbation must be bit-exact reproducible for {}",
                spec.label
            );
            assert!(
                out_a.bgra_pixels != base.bgra_pixels,
                "perturbation {} must visibly transform the source frame",
                spec.label
            );
        }
    }

    #[test]
    fn brightness_contrast_and_night_tint_transform_bgra_clamp_and_sanitize_non_finite() {
        let mut frame = make_frame(4, 2, 1.0, [100, 100, 100, 255]);
        set_pixel(&mut frame, 1, 0, [250, 10, 200, 200]);

        let shifted = apply_brightness_contrast(
            &frame,
            BrightnessContrastParams {
                brightness_delta: 20.0,
                contrast_factor: 1.0,
            },
        )
        .unwrap();
        assert_eq!(get_pixel(&shifted, 0, 0), [120, 120, 120, 255]);
        assert_eq!(get_pixel(&shifted, 1, 0), [255, 30, 220, 200]);

        // Non-finite brightness/contrast sanitizes cleanly to identity without panicking
        let nan_bc = apply_brightness_contrast(
            &frame,
            BrightnessContrastParams {
                brightness_delta: f32::NAN,
                contrast_factor: f32::INFINITY,
            },
        )
        .unwrap();
        assert_eq!(nan_bc.bgra_pixels, frame.bgra_pixels);

        // Night tint darkens daytime RGB while boosting blue relative to red and green
        let day = make_frame(4, 2, 1.0, [160, 180, 200, 255]);
        let night = apply_night_tint(&day, NightTintParams::default()).unwrap();
        let px = get_pixel(&night, 0, 0);
        assert_eq!(px[3], 255, "alpha channel must be preserved");
        assert!(px[2] < 200 && px[1] < 180, "night tint must darken R and G");
        assert!(
            px[0] > px[2],
            "night tint must shift blue ({}) above darkened red ({})",
            px[0],
            px[2]
        );

        // Non-finite night tint sanitizes cleanly to default night tint
        let nan_night = apply_night_tint(
            &day,
            NightTintParams {
                luminance_scale: f32::NAN,
                red_scale: f32::INFINITY,
                green_scale: f32::NEG_INFINITY,
                blue_boost: f32::NAN,
            },
        )
        .unwrap();
        assert_eq!(nan_night.bgra_pixels, night.bgra_pixels);
    }

    #[test]
    fn positional_jitter_edge_clamps_handles_1x1_and_rejects_malformed_frames() {
        let mut frame = make_frame(16, 16, 1.25, [10, 20, 30, 255]);
        let marker = [255, 128, 64, 255];
        let left_edge = [11, 22, 33, 255];
        let right_edge = [99, 88, 77, 255];
        set_pixel(&mut frame, 6, 7, marker);
        set_pixel(&mut frame, 0, 5, left_edge);
        set_pixel(&mut frame, 15, 5, right_edge);

        let shifted = apply_positional_jitter(&frame, JitterParams { dx: 3, dy: -2 }).unwrap();
        assert_eq!(shifted.width, frame.width);
        assert_eq!(shifted.height, frame.height);
        assert_eq!(shifted.bgra_pixels.len(), frame.bgra_pixels.len());
        assert_eq!(
            get_pixel(&shifted, 9, 5),
            marker,
            "feature at (6, 7) shifted by (+3, -2) must land at (9, 5)"
        );
        // Edge clamp: with dx=+3, dy=-2, destination (0..=3, 3) reads clamped src_x=0, src_y=5 (never wraps right_edge!)
        assert_eq!(get_pixel(&shifted, 0, 3), left_edge);
        assert_eq!(get_pixel(&shifted, 2, 3), left_edge);
        assert_ne!(get_pixel(&shifted, 0, 3), right_edge);

        // Minimal 1x1 valid frame does not panic
        let tiny = make_frame(1, 1, 1.0, [42, 43, 44, 255]);
        let tiny_shifted = apply_positional_jitter(&tiny, JitterParams { dx: -4, dy: 4 }).unwrap();
        assert_eq!(tiny_shifted.bgra_pixels, tiny.bgra_pixels);

        // Rejects malformed 0x0 and truncated buffers cleanly via validate_frame_buffer
        let zero = FrameBuffer {
            width: 0,
            height: 0,
            dpi_scale: 1.0,
            captured_at_ms: 0,
            bgra_pixels: Vec::new(),
        };
        assert_eq!(
            apply_positional_jitter(&zero, JitterParams { dx: 2, dy: 2 }),
            Err(VisionError::InvalidFrameDimensions {
                width: 0,
                height: 0,
            })
        );

        let truncated = FrameBuffer {
            width: 4,
            height: 4,
            dpi_scale: 1.0,
            captured_at_ms: 0,
            bgra_pixels: vec![0u8; 8],
        };
        assert_eq!(
            apply_positional_jitter(&truncated, JitterParams { dx: 2, dy: 2 }),
            Err(VisionError::InvalidPixelBufferLen {
                expected: 64,
                actual: 8,
            })
        );
    }

    #[test]
    fn hud_occlusion_renders_strictly_inside_dpi_roi_and_preserves_metadata() {
        let profile = VisionProfile::embedded_default().unwrap();
        let mapper = ViewportMapper::new(&profile);
        let base = make_frame(1280, 720, 1.25, [230, 190, 130, 255]);

        for kind in [
            OcclusionKind::Chat,
            OcclusionKind::Leaderboard,
            OcclusionKind::TopBanner,
        ] {
            let occluded = apply_hud_occlusion(&base, &profile, kind).unwrap();
            assert_eq!(occluded.width, base.width);
            assert_eq!(occluded.height, base.height);
            assert_eq!(occluded.dpi_scale, base.dpi_scale);
            assert_eq!(occluded.captured_at_ms, base.captured_at_ms);

            let expected_roi = match kind {
                OcclusionKind::Chat => {
                    mapper.resolve_proportional_roi(base.width, base.height, base.dpi_scale, RoiId::ChatOverlay)
                }
                OcclusionKind::Leaderboard => mapper.resolve_proportional_roi(
                    base.width,
                    base.height,
                    base.dpi_scale,
                    RoiId::LeaderboardOverlay,
                ),
                OcclusionKind::TopBanner => {
                    let topbar = mapper.resolve_proportional_roi(
                        base.width,
                        base.height,
                        base.dpi_scale,
                        RoiId::Topbar,
                    );
                    let x = (base.width as f32 * 0.24).round() as u32;
                    let width = (base.width as f32 * 0.52).round() as u32;
                    let y = topbar.bottom();
                    let height = (28.0 * ViewportMapper::effective_dpi_scale(base.dpi_scale))
                        .round()
                        .max(1.0) as u32;
                    crate::PixelRect {
                        x,
                        y,
                        width,
                        height,
                    }
                    .clamp_to(base.width, base.height)
                }
            };

            let mut changed_inside = 0u64;
            for y in 0..base.height {
                for x in 0..base.width {
                    let inside = x >= expected_roi.x
                        && x < expected_roi.right()
                        && y >= expected_roi.y
                        && y < expected_roi.bottom();
                    let before = get_pixel(&base, x, y);
                    let after = get_pixel(&occluded, x, y);
                    if inside {
                        if before != after {
                            changed_inside += 1;
                        }
                    } else {
                        assert_eq!(
                            before, after,
                            "pixel ({x}, {y}) outside {kind:?} ROI ({expected_roi:?}) must remain untouched"
                        );
                    }
                }
            }
            assert!(
                changed_inside > 0,
                "occlusion {kind:?} must modify pixels inside its ROI"
            );
        }
    }
}
