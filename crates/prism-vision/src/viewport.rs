//! DPI-aware client-relative ROI resolution with HUD anchor refinement and proportional fallback.

use prism_ports::FrameBuffer;

use crate::profile::{RoiId, VisionProfile};
use crate::{HudAnchors, PixelRect};

/// Resolves normalized profile ROIs into clamped pixel coordinates across resolutions & DPI scales.
#[derive(Debug, Clone, Copy)]
pub struct ViewportMapper<'a> {
    profile: &'a VisionProfile,
}

impl<'a> ViewportMapper<'a> {
    /// Creates a new `ViewportMapper` backed by `profile`.
    pub const fn new(profile: &'a VisionProfile) -> Self {
        Self { profile }
    }

    /// Clamps a DPI scale into a safe finite range (`0.5..=4.0`), defaulting invalid values to `1.0`.
    pub fn effective_dpi_scale(_dpi_scale: f32) -> f32 {
        0.0
    }

    /// Resolves a client-relative ROI purely from frame dimensions and DPI scale.
    pub fn resolve_proportional_roi(
        &self,
        _frame_width: u32,
        _frame_height: u32,
        _dpi_scale: f32,
        _roi_id: RoiId,
    ) -> PixelRect {
        let _ = self.profile;
        PixelRect::default()
    }

    /// Resolves a client-relative ROI, refining against detected [`HudAnchors`] when available
    /// and gracefully falling back to proportional DPI-scaled geometry when anchors are absent (`D-12`).
    pub fn resolve_roi(
        &self,
        _frame: &FrameBuffer,
        _anchors: &HudAnchors,
        _roi_id: RoiId,
    ) -> PixelRect {
        PixelRect::default()
    }

    /// Returns clamped normalized `(0.0..=1.0, 0.0..=1.0)` center coordinates for `roi_id`.
    pub fn roi_center_normalized(
        &self,
        _frame: &FrameBuffer,
        _anchors: &HudAnchors,
        _roi_id: RoiId,
    ) -> (f32, f32) {
        (0.0, 0.0)
    }
}

#[cfg(test)]
mod tests {
    use prism_ports::FrameBuffer;

    use super::*;
    use crate::profile::{RoiId, VisionProfile};

    fn blank_frame(width: u32, height: u32, dpi_scale: f32) -> FrameBuffer {
        FrameBuffer {
            width,
            height,
            dpi_scale,
            captured_at_ms: 0,
            bgra_pixels: vec![0u8; (width as usize) * (height as usize) * 4],
        }
    }

    #[test]
    fn resolves_non_empty_clamped_rois_across_all_d04_resolutions_and_scales() {
        let profile = VisionProfile::embedded_default().unwrap();
        let mapper = ViewportMapper::new(&profile);
        let matrix = [
            (1920u32, 1080u32, 1.0f32),
            (1920, 1080, 1.25),
            (2560, 1440, 1.25),
            (2560, 1440, 1.5),
            (3840, 2160, 1.5),
            (1280, 720, 1.0),
            (1366, 768, 1.0),
        ];

        for (w, h, dpi) in matrix {
            let frame = blank_frame(w, h, dpi);
            for roi_id in RoiId::ALL {
                let rect = mapper.resolve_roi(&frame, &HudAnchors::default(), roi_id);
                assert!(
                    !rect.is_empty(),
                    "ROI {roi_id:?} was empty at {w}x{h}@{dpi}"
                );
                assert!(
                    rect.right() <= w && rect.bottom() <= h,
                    "ROI {roi_id:?} ({rect:?}) exceeded frame bounds {w}x{h}"
                );
            }
        }
    }

    #[test]
    fn topbar_height_scales_proportionally_with_dpi_scale() {
        let profile = VisionProfile::embedded_default().unwrap();
        let mapper = ViewportMapper::new(&profile);

        let tb_100 = mapper.resolve_proportional_roi(1920, 1080, 1.0, RoiId::Topbar);
        let tb_125 = mapper.resolve_proportional_roi(1920, 1080, 1.25, RoiId::Topbar);
        let tb_150 = mapper.resolve_proportional_roi(1920, 1080, 1.5, RoiId::Topbar);

        assert!(tb_125.height > tb_100.height);
        assert!(tb_150.height > tb_125.height);
        let ratio = tb_125.height as f32 / tb_100.height as f32;
        assert!(
            (ratio - 1.25).abs() <= 0.05,
            "expected ~1.25x topbar height scaling, got {ratio} ({} vs {})",
            tb_125.height,
            tb_100.height
        );
    }

    #[test]
    fn anchor_refinement_absorbs_4px_shift_and_falls_back_when_absent() {
        let profile = VisionProfile::embedded_default().unwrap();
        let mapper = ViewportMapper::new(&profile);
        let frame = blank_frame(1920, 1080, 1.0);

        let base_anchor = PixelRect {
            x: 730,
            y: 48,
            width: 460,
            height: 36,
        };
        let shifted_anchor = PixelRect {
            x: base_anchor.x + 4,
            y: base_anchor.y + 4,
            width: base_anchor.width,
            height: base_anchor.height,
        };

        let anchors_a = HudAnchors {
            pollen_bar: Some(base_anchor),
            ..HudAnchors::default()
        };
        let anchors_b = HudAnchors {
            pollen_bar: Some(shifted_anchor),
            ..HudAnchors::default()
        };

        let fill_a = mapper.resolve_roi(&frame, &anchors_a, RoiId::PollenFillBand);
        let fill_b = mapper.resolve_roi(&frame, &anchors_b, RoiId::PollenFillBand);
        assert_eq!(fill_b.x, fill_a.x + 4);
        assert_eq!(fill_b.y, fill_a.y + 4);

        let prompt_a = mapper.resolve_roi(&frame, &anchors_a, RoiId::HivePrompt);
        let prompt_b = mapper.resolve_roi(&frame, &anchors_b, RoiId::HivePrompt);
        assert_eq!(prompt_b.x, prompt_a.x + 4);
        assert_eq!(prompt_b.y, prompt_a.y + 4);

        // Fallback when anchors are None matches proportional resolution identically
        let fallback_fill =
            mapper.resolve_roi(&frame, &HudAnchors::default(), RoiId::PollenFillBand);
        let proportional_fill =
            mapper.resolve_proportional_roi(1920, 1080, 1.0, RoiId::PollenFillBand);
        assert_eq!(fallback_fill, proportional_fill);
    }

    #[test]
    fn clamps_1x1_frame_safely_without_panicking_or_out_of_bounds_rects() {
        let profile = VisionProfile::embedded_default().unwrap();
        let mapper = ViewportMapper::new(&profile);
        let tiny = blank_frame(1, 1, 1.0);

        for roi_id in RoiId::ALL {
            let rect = mapper.resolve_roi(&tiny, &HudAnchors::default(), roi_id);
            assert_eq!(
                rect,
                PixelRect {
                    x: 0,
                    y: 0,
                    width: 1,
                    height: 1,
                },
                "1x1 frame ROI {roi_id:?} must clamp cleanly to 1x1"
            );
            let (cx, cy) = mapper.roi_center_normalized(&tiny, &HudAnchors::default(), roi_id);
            assert!((0.0..=1.0).contains(&cx) && (0.0..=1.0).contains(&cy));
        }
    }
}
