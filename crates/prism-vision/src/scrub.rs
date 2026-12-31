//! DPI-aware, traversal-safe, atomic PII username-zone scrubber (`D-03`, `PROHIB-01`, `T-02-20`, `T-02-21`).
//!
//! Redacts 100% of pixels inside Roblox's top-left chat (`RoiId::ChatOverlay`) and top-right
//! leaderboard (`RoiId::LeaderboardOverlay`) username zones with forced-opaque masking so real
//! community BSS screenshots never leak player usernames into a public Git fixture corpus.

use std::fs::{self, File};
use std::io::{Cursor, ErrorKind, Read, Write};
use std::path::{Component, Path, PathBuf};

use image::codecs::png::PngEncoder;
use image::{ExtendedColorType, ImageEncoder, ImageFormat, ImageReader, Rgba, RgbaImage};
use prism_ports::FrameBuffer;
use serde::{Deserialize, Serialize};
use tempfile::NamedTempFile;
use thiserror::Error;

use crate::profile::{RoiId, VisionProfile};
use crate::viewport::ViewportMapper;
use crate::{PixelRect, VisionError};

/// Maximum PNG file size read into memory during file scrubbing (`32 MiB`, `T-02-21`).
pub const MAX_SCRUB_PNG_BYTES: u64 = 32 * 1024 * 1024;

/// Maximum permitted PNG width or height in pixels before pixel allocation (`T-02-21`).
pub const MAX_SCRUB_IMAGE_DIMENSION: u32 = 8192;

/// Default forced-opaque PII mask color in BGRA channel order (`[B, G, R, A]`).
pub const DEFAULT_PII_MASK_BGRA: [u8; 4] = [0, 0, 0, 255];

/// Default forced-opaque PII mask color in RGBA channel order (`[R, G, B, A]`).
pub const DEFAULT_PII_MASK_RGBA: [u8; 4] = [0, 0, 0, 255];

/// Default outward safety padding in pixels applied around chat and leaderboard PII rects (`T-02-20`).
pub const DEFAULT_SCRUB_PADDING_PX: u32 = 4;

/// Sanitized domain errors returned by the PII scrubber (strictly free of raw host paths, `T-02-21`).
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ScrubError {
    #[error("{0} path must not be empty")]
    EmptyPath(&'static str),
    #[error("{0} path must not contain parent-directory traversal")]
    PathTraversalRejected(&'static str),
    #[error("{0} path must include a valid file name")]
    MissingFileName(&'static str),
    #[error("refusing to access symlinked {0} path")]
    SymlinkRejected(&'static str),
    #[error("{0} path must reference a regular file, not a directory")]
    DirectoryTargetRejected(&'static str),
    #[error("input PNG exceeds maximum allowed size of {max_bytes} bytes")]
    FileTooLarge { max_bytes: u64 },
    #[error("PNG dimensions {width}x{height} exceed maximum allowed dimension {max_dimension}")]
    ImageDimensionsTooLarge {
        width: u32,
        height: u32,
        max_dimension: u32,
    },
    #[error("DPI scale must be finite and strictly positive")]
    InvalidDpiScale,
    #[error("vision frame error: {0}")]
    Vision(#[from] VisionError),
    #[error("PNG decode failed: {0}")]
    DecodeFailed(&'static str),
    #[error("PNG encode failed: {0}")]
    EncodeFailed(&'static str),
    #[error("filesystem error during {action} ({kind:?})")]
    Io {
        action: &'static str,
        kind: ErrorKind,
    },
}

/// Configuration for PII username-zone masking (`D-03`, `PROHIB-01`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScrubConfig {
    pub mask_rgba: [u8; 4],
    pub padding_px: u32,
    pub extra_rects: Vec<PixelRect>,
}

impl Default for ScrubConfig {
    fn default() -> Self {
        Self {
            mask_rgba: DEFAULT_PII_MASK_RGBA,
            padding_px: DEFAULT_SCRUB_PADDING_PX,
            extra_rects: Vec::new(),
        }
    }
}

impl ScrubConfig {
    /// Returns a sanitized copy forcing opaque alpha (`255`) and capping safety padding (`<= 64`).
    pub fn sanitized(&self) -> Self {
        let mut mask_rgba = self.mask_rgba;
        mask_rgba[3] = 255;
        Self {
            mask_rgba,
            padding_px: self.padding_px.min(64),
            extra_rects: self.extra_rects.clone(),
        }
    }
}

/// Machine-readable report describing the exact PII rects and pixel counts scrubbed from an image.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScrubReport {
    pub width: u32,
    pub height: u32,
    pub dpi_scale_milli: u32,
    pub chat_rect: PixelRect,
    pub leaderboard_rect: PixelRect,
    pub extra_rects: Vec<PixelRect>,
    pub masked_pixel_count: u64,
    pub mask_rgba: [u8; 4],
}

fn validate_dpi_scale(dpi_scale: f32) -> Result<(), ScrubError> {
    if !dpi_scale.is_finite() || dpi_scale <= 0.0 {
        return Err(ScrubError::InvalidDpiScale);
    }
    Ok(())
}

fn dpi_scale_to_milli(dpi_scale: f32) -> u32 {
    (dpi_scale * 1000.0).round().clamp(1.0, u32::MAX as f32) as u32
}

fn pad_and_clamp_rect(rect: PixelRect, pad: u32, frame_width: u32, frame_height: u32) -> PixelRect {
    let double_pad = pad.saturating_mul(2);
    PixelRect {
        x: rect.x.saturating_sub(pad),
        y: rect.y.saturating_sub(pad),
        width: rect.width.saturating_add(double_pad),
        height: rect.height.saturating_add(double_pad),
    }
    .clamp_to(frame_width, frame_height)
}

/// Computes the exact pixel area of the union of `rects` without double-counting overlaps.
fn union_pixel_count(rects: &[PixelRect]) -> u64 {
    let non_empty: Vec<PixelRect> = rects.iter().copied().filter(|r| !r.is_empty()).collect();
    if non_empty.is_empty() {
        return 0;
    }

    let min_y = non_empty.iter().map(|r| r.y).min().unwrap_or(0);
    let max_y = non_empty.iter().map(PixelRect::bottom).max().unwrap_or(0);
    let mut intervals: Vec<(u32, u32)> = Vec::with_capacity(non_empty.len());
    let mut total = 0u64;

    for y in min_y..max_y {
        intervals.clear();
        for rect in &non_empty {
            if y >= rect.y && y < rect.bottom() {
                intervals.push((rect.x, rect.right()));
            }
        }
        if intervals.is_empty() {
            continue;
        }
        intervals.sort_unstable_by_key(|&(start, _)| start);
        let mut cur_start = intervals[0].0;
        let mut cur_end = intervals[0].1;
        for &(start, end) in &intervals[1..] {
            if start <= cur_end {
                cur_end = cur_end.max(end);
            } else {
                total = total.saturating_add(u64::from(cur_end.saturating_sub(cur_start)));
                cur_start = start;
                cur_end = end;
            }
        }
        total = total.saturating_add(u64::from(cur_end.saturating_sub(cur_start)));
    }

    total
}

/// Resolves DPI-aware, safety-padded `(chat_rect, leaderboard_rect)` PII zones for a viewport.
pub fn resolve_pii_zones(
    width: u32,
    height: u32,
    dpi_scale: f32,
    profile: &VisionProfile,
    padding_px: u32,
) -> Result<(PixelRect, PixelRect), ScrubError> {
    if width == 0 || height == 0 {
        return Err(ScrubError::Vision(VisionError::InvalidFrameDimensions {
            width,
            height,
        }));
    }
    validate_dpi_scale(dpi_scale)?;

    let pad = padding_px.min(64);
    let mapper = ViewportMapper::new(profile);
    let raw_chat = mapper.resolve_proportional_roi(width, height, dpi_scale, RoiId::ChatOverlay);
    let raw_leaderboard =
        mapper.resolve_proportional_roi(width, height, dpi_scale, RoiId::LeaderboardOverlay);

    Ok((
        pad_and_clamp_rect(raw_chat, pad, width, height),
        pad_and_clamp_rect(raw_leaderboard, pad, width, height),
    ))
}

/// Overwrites 100% of pixels in chat, leaderboard, and extra PII zones on a BGRA8 `FrameBuffer`.
pub fn scrub_frame_buffer(
    frame: &FrameBuffer,
    profile: &VisionProfile,
    config: &ScrubConfig,
) -> Result<(FrameBuffer, ScrubReport), ScrubError> {
    crate::validate_frame_buffer(frame)?;
    let cfg = config.sanitized();
    let (chat_rect, leaderboard_rect) =
        resolve_pii_zones(frame.width, frame.height, frame.dpi_scale, profile, cfg.padding_px)?;

    let extra_rects: Vec<PixelRect> = cfg
        .extra_rects
        .iter()
        .map(|r| r.clamp_to(frame.width, frame.height))
        .filter(|r| !r.is_empty())
        .collect();

    let mut all_rects = Vec::with_capacity(2 + extra_rects.len());
    all_rects.push(chat_rect);
    all_rects.push(leaderboard_rect);
    all_rects.extend_from_slice(&extra_rects);

    // Direct opaque BGRA replacement — zero alpha blending, zero original-channel residue (PROHIB-01).
    let mask_bgra = [cfg.mask_rgba[2], cfg.mask_rgba[1], cfg.mask_rgba[0], 255u8];
    let mut out = frame.clone();
    let stride = (frame.width as usize) * 4;

    for rect in &all_rects {
        for y in rect.y..rect.bottom() {
            let row_base = (y as usize) * stride;
            for x in rect.x..rect.right() {
                let idx = row_base + (x as usize) * 4;
                out.bgra_pixels[idx..idx + 4].copy_from_slice(&mask_bgra);
            }
        }
    }

    let report = ScrubReport {
        width: frame.width,
        height: frame.height,
        dpi_scale_milli: dpi_scale_to_milli(frame.dpi_scale),
        chat_rect,
        leaderboard_rect,
        extra_rects,
        masked_pixel_count: union_pixel_count(&all_rects),
        mask_rgba: cfg.mask_rgba,
    };

    Ok((out, report))
}

fn validate_rgba_image_bounds(image: &RgbaImage, dpi_scale: f32) -> Result<(u32, u32), ScrubError> {
    let width = image.width();
    let height = image.height();
    if width == 0 || height == 0 {
        return Err(ScrubError::Vision(VisionError::InvalidFrameDimensions {
            width,
            height,
        }));
    }
    if width > MAX_SCRUB_IMAGE_DIMENSION || height > MAX_SCRUB_IMAGE_DIMENSION {
        return Err(ScrubError::ImageDimensionsTooLarge {
            width,
            height,
            max_dimension: MAX_SCRUB_IMAGE_DIMENSION,
        });
    }
    validate_dpi_scale(dpi_scale)?;
    Ok((width, height))
}

/// Overwrites 100% of pixels in chat, leaderboard, and extra PII zones on an `RgbaImage`.
pub fn scrub_rgba_image(
    image: &RgbaImage,
    dpi_scale: f32,
    profile: &VisionProfile,
    config: &ScrubConfig,
) -> Result<(RgbaImage, ScrubReport), ScrubError> {
    let (width, height) = validate_rgba_image_bounds(image, dpi_scale)?;
    let cfg = config.sanitized();
    let (chat_rect, leaderboard_rect) =
        resolve_pii_zones(width, height, dpi_scale, profile, cfg.padding_px)?;

    let extra_rects: Vec<PixelRect> = cfg
        .extra_rects
        .iter()
        .map(|r| r.clamp_to(width, height))
        .filter(|r| !r.is_empty())
        .collect();

    let mut all_rects = Vec::with_capacity(2 + extra_rects.len());
    all_rects.push(chat_rect);
    all_rects.push(leaderboard_rect);
    all_rects.extend_from_slice(&extra_rects);

    // Direct opaque RGBA replacement — zero alpha blending, zero original-channel residue (PROHIB-01).
    let mask_px = Rgba(cfg.mask_rgba);
    let mut out = image.clone();
    for rect in &all_rects {
        for y in rect.y..rect.bottom() {
            for x in rect.x..rect.right() {
                out.put_pixel(x, y, mask_px);
            }
        }
    }

    let report = ScrubReport {
        width,
        height,
        dpi_scale_milli: dpi_scale_to_milli(dpi_scale),
        chat_rect,
        leaderboard_rect,
        extra_rects,
        masked_pixel_count: union_pixel_count(&all_rects),
        mask_rgba: cfg.mask_rgba,
    };

    Ok((out, report))
}

/// Mechanically verifies that 100% of pixels in all resolved PII zones on `frame` are opaque-masked.
pub fn verify_frame_pii_zones_masked(
    frame: &FrameBuffer,
    profile: &VisionProfile,
    config: &ScrubConfig,
) -> Result<bool, ScrubError> {
    crate::validate_frame_buffer(frame)?;
    let cfg = config.sanitized();
    let (chat_rect, leaderboard_rect) =
        resolve_pii_zones(frame.width, frame.height, frame.dpi_scale, profile, cfg.padding_px)?;

    let expected_bgra = [cfg.mask_rgba[2], cfg.mask_rgba[1], cfg.mask_rgba[0], 255u8];
    let stride = (frame.width as usize) * 4;

    let rects = [chat_rect, leaderboard_rect]
        .into_iter()
        .chain(
            cfg.extra_rects
                .iter()
                .map(|r| r.clamp_to(frame.width, frame.height)),
        );

    for rect in rects {
        for y in rect.y..rect.bottom() {
            let row_base = (y as usize) * stride;
            for x in rect.x..rect.right() {
                let idx = row_base + (x as usize) * 4;
                if &frame.bgra_pixels[idx..idx + 4] != expected_bgra.as_slice() {
                    return Ok(false);
                }
            }
        }
    }

    Ok(true)
}

/// Mechanically verifies that 100% of pixels in all resolved PII zones on `image` are opaque-masked.
pub fn verify_rgba_pii_zones_masked(
    image: &RgbaImage,
    dpi_scale: f32,
    profile: &VisionProfile,
    config: &ScrubConfig,
) -> Result<bool, ScrubError> {
    let (width, height) = validate_rgba_image_bounds(image, dpi_scale)?;
    let cfg = config.sanitized();
    let (chat_rect, leaderboard_rect) =
        resolve_pii_zones(width, height, dpi_scale, profile, cfg.padding_px)?;

    let expected_rgba = cfg.mask_rgba;
    let rects = [chat_rect, leaderboard_rect]
        .into_iter()
        .chain(cfg.extra_rects.iter().map(|r| r.clamp_to(width, height)));

    for rect in rects {
        for y in rect.y..rect.bottom() {
            for x in rect.x..rect.right() {
                if image.get_pixel(x, y).0 != expected_rgba {
                    return Ok(false);
                }
            }
        }
    }

    Ok(true)
}

/// Rejects symlinked filesystem paths deterministically across OSes (`T-02-21`).
pub fn reject_if_symlink_flag(is_symlink: bool, role: &'static str) -> Result<(), ScrubError> {
    if is_symlink {
        return Err(ScrubError::SymlinkRejected(role));
    }
    Ok(())
}

/// Validates a contributor input or output path against traversal, symlinks, and directory targets.
pub fn validate_scrub_path(
    path: &Path,
    role: &'static str,
    must_exist: bool,
) -> Result<PathBuf, ScrubError> {
    if path.as_os_str().is_empty() {
        return Err(ScrubError::EmptyPath(role));
    }

    if path
        .components()
        .any(|component| matches!(component, Component::ParentDir))
    {
        return Err(ScrubError::PathTraversalRejected(role));
    }

    let Some(file_name) = path.file_name() else {
        return Err(ScrubError::MissingFileName(role));
    };
    if file_name.is_empty() {
        return Err(ScrubError::MissingFileName(role));
    }

    match fs::symlink_metadata(path) {
        Ok(meta) => {
            reject_if_symlink_flag(meta.file_type().is_symlink(), role)?;
            if meta.is_dir() {
                return Err(ScrubError::DirectoryTargetRejected(role));
            }
        }
        Err(err) if err.kind() == ErrorKind::NotFound => {
            if must_exist {
                return Err(ScrubError::Io {
                    action: "inspect_path",
                    kind: ErrorKind::NotFound,
                });
            }
        }
        Err(err) => {
            return Err(ScrubError::Io {
                action: "inspect_path",
                kind: err.kind(),
            });
        }
    }

    let mut ancestor = path.parent();
    while let Some(dir) = ancestor {
        if dir.as_os_str().is_empty() {
            break;
        }
        match fs::symlink_metadata(dir) {
            Ok(meta) => reject_if_symlink_flag(meta.file_type().is_symlink(), role)?,
            Err(err) if err.kind() == ErrorKind::NotFound => {}
            Err(err) => {
                return Err(ScrubError::Io {
                    action: "inspect_ancestor",
                    kind: err.kind(),
                });
            }
        }
        ancestor = dir.parent();
    }

    Ok(path.to_path_buf())
}

/// Reads an external PNG within size/dimension bounds, redacts PII zones, and writes atomically.
pub fn scrub_png_file(
    input_path: &Path,
    output_path: &Path,
    dpi_scale: f32,
    profile: &VisionProfile,
    config: &ScrubConfig,
) -> Result<ScrubReport, ScrubError> {
    validate_dpi_scale(dpi_scale)?;
    let validated_input = validate_scrub_path(input_path, "input", true)?;
    let validated_output = validate_scrub_path(output_path, "output", false)?;

    let file = File::open(&validated_input).map_err(|err| ScrubError::Io {
        action: "open_input",
        kind: err.kind(),
    })?;
    let mut bytes = Vec::new();
    file.take(MAX_SCRUB_PNG_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|err| ScrubError::Io {
            action: "read_input",
            kind: err.kind(),
        })?;

    if bytes.len() as u64 > MAX_SCRUB_PNG_BYTES {
        return Err(ScrubError::FileTooLarge {
            max_bytes: MAX_SCRUB_PNG_BYTES,
        });
    }

    // Enforce pre-decode dimension bomb caps before allocating any pixel buffers (T-02-21).
    let mut header_reader = ImageReader::with_format(Cursor::new(&bytes), ImageFormat::Png);
    header_reader.no_limits();
    let (width, height) = header_reader
        .into_dimensions()
        .map_err(|_| ScrubError::DecodeFailed("png_header"))?;
    if width == 0 || height == 0 {
        return Err(ScrubError::Vision(VisionError::InvalidFrameDimensions {
            width,
            height,
        }));
    }
    if width > MAX_SCRUB_IMAGE_DIMENSION || height > MAX_SCRUB_IMAGE_DIMENSION {
        return Err(ScrubError::ImageDimensionsTooLarge {
            width,
            height,
            max_dimension: MAX_SCRUB_IMAGE_DIMENSION,
        });
    }

    let decoded = ImageReader::with_format(Cursor::new(&bytes), ImageFormat::Png)
        .decode()
        .map_err(|_| ScrubError::DecodeFailed("png_decode"))?
        .to_rgba8();

    let (scrubbed, report) = scrub_rgba_image(&decoded, dpi_scale, profile, config)?;
    if !verify_rgba_pii_zones_masked(&scrubbed, dpi_scale, profile, config)? {
        return Err(ScrubError::EncodeFailed("pii_verification"));
    }

    let mut encoded = Vec::new();
    PngEncoder::new(&mut encoded)
        .write_image(
            scrubbed.as_raw(),
            scrubbed.width(),
            scrubbed.height(),
            ExtendedColorType::Rgba8,
        )
        .map_err(|_| ScrubError::EncodeFailed("png_encode"))?;

    let parent = match validated_output.parent() {
        Some(dir) if !dir.as_os_str().is_empty() => dir,
        _ => Path::new("."),
    };
    fs::create_dir_all(parent).map_err(|err| ScrubError::Io {
        action: "create_output_parent",
        kind: err.kind(),
    })?;

    let parent_meta = fs::symlink_metadata(parent).map_err(|err| ScrubError::Io {
        action: "inspect_output_parent",
        kind: err.kind(),
    })?;
    reject_if_symlink_flag(parent_meta.file_type().is_symlink(), "output")?;

    let mut tmp = NamedTempFile::new_in(parent).map_err(|err| ScrubError::Io {
        action: "create_temp_file",
        kind: err.kind(),
    })?;
    tmp.write_all(&encoded).map_err(|err| ScrubError::Io {
        action: "write_temp_file",
        kind: err.kind(),
    })?;
    tmp.flush().map_err(|err| ScrubError::Io {
        action: "flush_temp_file",
        kind: err.kind(),
    })?;
    tmp.as_file().sync_all().map_err(|err| ScrubError::Io {
        action: "sync_temp_file",
        kind: err.kind(),
    })?;
    tmp.persist(&validated_output)
        .map_err(|err| ScrubError::Io {
            action: "persist_output",
            kind: err.error.kind(),
        })?;

    Ok(report)
}
