//! DPI-aware client-relative ROI resolution with HUD anchor refinement and proportional fallback.

use prism_ports::FrameBuffer;

use crate::profile::{AnchorKind, RoiId, VisionProfile};
use crate::{HudAnchors, PixelRect};

/// Minimum effective DPI scale factor clamped by [`ViewportMapper::effective_dpi_scale`].
const MIN_DPI_SCALE: f32 = 0.5;
/// Maximum effective DPI scale factor clamped by [`ViewportMapper::effective_dpi_scale`].
const MAX_DPI_SCALE: f32 = 4.0;

/// Resolves normalized profile ROIs into clamped pixel coordinates across resolutions & DPI scales.
#[derive(Debug, Clone, Copy)]
pub struct ViewportMapper<'a> {
    profile: &'a VisionProfile,
}

fn clamp_non_empty_rect(
    raw_x: f32,
    raw_y: f32,
    raw_w: f32,
    raw_h: f32,
    frame_width: u32,
    frame_height: u32,
) -> PixelRect {
    if frame_width == 0 || frame_height == 0 {
        return PixelRect::default();
    }

    let max_x = frame_width.saturating_sub(1);
    let max_y = frame_height.saturating_sub(1);

    let x = if raw_x.is_finite() {
        (raw_x.round().max(0.0) as u32).min(max_x)
    } else {
        0
    };
    let y = if raw_y.is_finite() {
        (raw_y.round().max(0.0) as u32).min(max_y)
    } else {
        0
    };

    let avail_w = frame_width.saturating_sub(x).max(1);
    let avail_h = frame_height.saturating_sub(y).max(1);

    let width = if raw_w.is_finite() {
        (raw_w.round().max(1.0) as u32).clamp(1, avail_w)
    } else {
        1
    };
    let height = if raw_h.is_finite() {
        (raw_h.round().max(1.0) as u32).clamp(1, avail_h)
    } else {
        1
    };

    PixelRect {
        x,
        y,
        width,
        height,
    }
    .clamp_to(frame_width, frame_height)
}

impl<'a> ViewportMapper<'a> {
    /// Creates a new `ViewportMapper` backed by `profile`.
    pub const fn new(profile: &'a VisionProfile) -> Self {
        Self { profile }
    }

    /// Clamps a DPI scale into a safe finite range (`0.5..=4.0`), defaulting invalid values to `1.0`.
    pub fn effective_dpi_scale(dpi_scale: f32) -> f32 {
        if dpi_scale.is_finite() && dpi_scale > 0.0 {
            dpi_scale.clamp(MIN_DPI_SCALE, MAX_DPI_SCALE)
        } else {
            1.0
        }
    }

    /// Resolves a client-relative ROI purely from frame dimensions and DPI scale.
    pub fn resolve_proportional_roi(
        &self,
        frame_width: u32,
        frame_height: u32,
        dpi_scale: f32,
        roi_id: RoiId,
    ) -> PixelRect {
        if frame_width == 0 || frame_height == 0 {
            return PixelRect::default();
        }

        let spec = self.profile.roi(roi_id);
        let scale = Self::effective_dpi_scale(dpi_scale);
        let fw = frame_width as f32;
        let fh = frame_height as f32;

        let raw_w = (spec.w_frac * fw)
            .max(spec.min_width_px as f32)
            .min(fw);

        let base_h = (spec.h_frac * fh).max(spec.min_height_px as f32);
        let raw_h = if spec.scale_height_with_dpi {
            (base_h * scale).min(fh)
        } else {
            base_h.min(fh)
        };

        let dx = spec.dx_logical_px * scale;
        let dy = spec.dy_logical_px * scale;

        let (raw_x, raw_y) = match spec.anchor {
            AnchorKind::TopLeft => (spec.x_frac * fw + dx, spec.y_frac * fh + dy),
            AnchorKind::TopCenter => (spec.x_frac * fw - raw_w * 0.5 + dx, spec.y_frac * fh + dy),
            AnchorKind::TopRight => (spec.x_frac * fw - raw_w + dx, spec.y_frac * fh + dy),
            AnchorKind::LeftCenter => (spec.x_frac * fw + dx, spec.y_frac * fh - raw_h * 0.5 + dy),
            AnchorKind::Center => (
                spec.x_frac * fw - raw_w * 0.5 + dx,
                spec.y_frac * fh - raw_h * 0.5 + dy,
            ),
            AnchorKind::BottomLeft => (spec.x_frac * fw + dx, spec.y_frac * fh - raw_h + dy),
            AnchorKind::BottomCenter => (
                spec.x_frac * fw - raw_w * 0.5 + dx,
                spec.y_frac * fh - raw_h + dy,
            ),
        };

        clamp_non_empty_rect(raw_x, raw_y, raw_w, raw_h, frame_width, frame_height)
    }

    /// Resolves a client-relative ROI, refining against detected [`HudAnchors`] when available
    /// and gracefully falling back to proportional DPI-scaled geometry when anchors are absent (`D-12`).
    pub fn resolve_roi(
        &self,
        frame: &FrameBuffer,
        anchors: &HudAnchors,
        roi_id: RoiId,
    ) -> PixelRect {
        if frame.width == 0 || frame.height == 0 {
            return PixelRect::default();
        }

        let scale = Self::effective_dpi_scale(frame.dpi_scale);

        match roi_id {
            RoiId::Topbar => {
                if let Some(tb) = anchors.topbar {
                    let clamped = tb.clamp_to(frame.width, frame.height);
                    if !clamped.is_empty() {
                        return clamped;
                    }
                }
            }
            RoiId::PollenBar => {
                if let Some(pb) = anchors.pollen_bar {
                    let clamped = pb.clamp_to(frame.width, frame.height);
                    if !clamped.is_empty() {
                        return clamped;
                    }
                }
                if let Some(tb) = anchors.topbar
                    && !tb.is_empty()
                {
                    let prop = self.resolve_proportional_roi(
                        frame.width,
                        frame.height,
                        frame.dpi_scale,
                        RoiId::PollenBar,
                    );
                    let y = tb.bottom().saturating_add((6.0 * scale).round() as u32);
                    return clamp_non_empty_rect(
                        prop.x as f32,
                        y as f32,
                        prop.width as f32,
                        prop.height as f32,
                        frame.width,
                        frame.height,
                    );
                }
            }
            RoiId::PollenFillBand => {
                if let Some(pb) = anchors.pollen_bar {
                    let clamped_pb = pb.clamp_to(frame.width, frame.height);
                    if !clamped_pb.is_empty() {
                        let inset_x = (clamped_pb.width / 24).min(clamped_pb.width / 4);
                        let inset_y = (clamped_pb.height / 6).min(clamped_pb.height / 4);
                        let x = clamped_pb.x.saturating_add(inset_x);
                        let y = clamped_pb.y.saturating_add(inset_y);
                        let width = clamped_pb
                            .width
                            .saturating_sub(inset_x.saturating_mul(2))
                            .max(1);
                        let height = clamped_pb
                            .height
                            .saturating_sub(inset_y.saturating_mul(2))
                            .max(1);
                        return clamp_non_empty_rect(
                            x as f32,
                            y as f32,
                            width as f32,
                            height as f32,
                            frame.width,
                            frame.height,
                        );
                    }
                }
            }
            RoiId::HivePrompt => {
                if let Some(pb) = anchors.pollen_bar {
                    let clamped_pb = pb.clamp_to(frame.width, frame.height);
                    if !clamped_pb.is_empty() {
                        let prop = self.resolve_proportional_roi(
                            frame.width,
                            frame.height,
                            frame.dpi_scale,
                            RoiId::HivePrompt,
                        );
                        let center_x = clamped_pb.x as f32 + clamped_pb.width as f32 * 0.5;
                        let raw_x = center_x - prop.width as f32 * 0.5;
                        let raw_y = clamped_pb.bottom() as f32 + 8.0 * scale;
                        return clamp_non_empty_rect(
                            raw_x,
                            raw_y,
                            prop.width as f32,
                            prop.height as f32,
                            frame.width,
                            frame.height,
                        );
                    }
                }
            }
            RoiId::QuestPanel => {
                if let Some(qp) = anchors.quest_panel {
                    let clamped = qp.clamp_to(frame.width, frame.height);
                    if !clamped.is_empty() {
                        return clamped;
                    }
                }
                if let Some(tb) = anchors.topbar
                    && !tb.is_empty()
                {
                    let prop = self.resolve_proportional_roi(
                        frame.width,
                        frame.height,
                        frame.dpi_scale,
                        RoiId::QuestPanel,
                    );
                    let min_y = tb.bottom().saturating_add((6.0 * scale).round() as u32);
                    let y = prop.y.max(min_y);
                    return clamp_non_empty_rect(
                        prop.x as f32,
                        y as f32,
                        prop.width as f32,
                        prop.height as f32,
                        frame.width,
                        frame.height,
                    );
                }
            }
            _ => {}
        }

        self.resolve_proportional_roi(frame.width, frame.height, frame.dpi_scale, roi_id)
    }

    /// Returns clamped normalized `(0.0..=1.0, 0.0..=1.0)` center coordinates for `roi_id`.
    pub fn roi_center_normalized(
        &self,
        frame: &FrameBuffer,
        anchors: &HudAnchors,
        roi_id: RoiId,
    ) -> (f32, f32) {
        if frame.width == 0 || frame.height == 0 {
            return (0.0, 0.0);
        }
        let rect = self.resolve_roi(frame, anchors, roi_id);
        let cx = ((rect.x as f32 + rect.width as f32 * 0.5) / frame.width as f32).clamp(0.0, 1.0);
        let cy = ((rect.y as f32 + rect.height as f32 * 0.5) / frame.height as f32).clamp(0.0, 1.0);
        (cx, cy)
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
