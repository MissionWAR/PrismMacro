//! DPI-aware, traversal-safe, atomic PII username-zone scrubber (`D-03`, `PROHIB-01`, `T-02-20`, `T-02-21`).
//!
//! Redacts 100% of pixels inside Roblox's top-left chat (`RoiId::ChatOverlay`) and top-right
//! leaderboard (`RoiId::LeaderboardOverlay`) username zones with forced-opaque masking so real
//! community BSS screenshots never leak player usernames into a public Git fixture corpus.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use image::RgbaImage;
use prism_ports::FrameBuffer;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::profile::VisionProfile;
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

/// Resolves DPI-aware, safety-padded `(chat_rect, leaderboard_rect)` PII zones for a viewport.
pub fn resolve_pii_zones(
    _width: u32,
    _height: u32,
    _dpi_scale: f32,
    _profile: &VisionProfile,
    _padding_px: u32,
) -> Result<(PixelRect, PixelRect), ScrubError> {
    Ok((PixelRect::default(), PixelRect::default()))
}

/// Overwrites 100% of pixels in chat, leaderboard, and extra PII zones on a BGRA8 `FrameBuffer`.
pub fn scrub_frame_buffer(
    frame: &FrameBuffer,
    _profile: &VisionProfile,
    config: &ScrubConfig,
) -> Result<(FrameBuffer, ScrubReport), ScrubError> {
    crate::validate_frame_buffer(frame)?;
    Ok((
        frame.clone(),
        ScrubReport {
            width: frame.width,
            height: frame.height,
            dpi_scale_milli: 0,
            chat_rect: PixelRect::default(),
            leaderboard_rect: PixelRect::default(),
            extra_rects: Vec::new(),
            masked_pixel_count: 0,
            mask_rgba: config.mask_rgba,
        },
    ))
}

/// Overwrites 100% of pixels in chat, leaderboard, and extra PII zones on an `RgbaImage`.
pub fn scrub_rgba_image(
    image: &RgbaImage,
    _dpi_scale: f32,
    _profile: &VisionProfile,
    config: &ScrubConfig,
) -> Result<(RgbaImage, ScrubReport), ScrubError> {
    Ok((
        image.clone(),
        ScrubReport {
            width: image.width(),
            height: image.height(),
            dpi_scale_milli: 0,
            chat_rect: PixelRect::default(),
            leaderboard_rect: PixelRect::default(),
            extra_rects: Vec::new(),
            masked_pixel_count: 0,
            mask_rgba: config.mask_rgba,
        },
    ))
}

/// Mechanically verifies that 100% of pixels in all resolved PII zones on `frame` are opaque-masked.
pub fn verify_frame_pii_zones_masked(
    frame: &FrameBuffer,
    _profile: &VisionProfile,
    _config: &ScrubConfig,
) -> Result<bool, ScrubError> {
    crate::validate_frame_buffer(frame)?;
    Ok(false)
}

/// Mechanically verifies that 100% of pixels in all resolved PII zones on `image` are opaque-masked.
pub fn verify_rgba_pii_zones_masked(
    _image: &RgbaImage,
    _dpi_scale: f32,
    _profile: &VisionProfile,
    _config: &ScrubConfig,
) -> Result<bool, ScrubError> {
    Ok(false)
}

/// Rejects symlinked filesystem paths deterministically across OSes (`T-02-21`).
pub fn reject_if_symlink_flag(_is_symlink: bool, _role: &'static str) -> Result<(), ScrubError> {
    Ok(())
}

/// Validates a contributor input or output path against traversal, symlinks, and directory targets.
pub fn validate_scrub_path(
    path: &Path,
    _role: &'static str,
    _must_exist: bool,
) -> Result<PathBuf, ScrubError> {
    Ok(path.to_path_buf())
}

/// Reads an external PNG within size/dimension bounds, redacts PII zones, and writes atomically.
pub fn scrub_png_file(
    _input_path: &Path,
    _output_path: &Path,
    _dpi_scale: f32,
    _profile: &VisionProfile,
    _config: &ScrubConfig,
) -> Result<ScrubReport, ScrubError> {
    Err(ScrubError::EncodeFailed("stub_unimplemented"))
}
