//! Day/night character death detector combining four-edge red perimeter vignette dominance and
//! top-right empty/critical health bar chrome checks (`D-07`, `D-10`, `D-12`).

use prism_ports::FrameBuffer;

use crate::color::{bgr_to_hsv, bgr_to_luma, hue_in_range};
use crate::profile::{HueRange, RoiId, VisionProfile};
use crate::viewport::ViewportMapper;
use crate::{HudAnchors, PixelRect};

/// Output of the lighting-invariant character death detector.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct DeathDetectionResult {
    pub is_dead: bool,
    pub confidence: f32,
    pub vignette_coverage: f32,
    pub health_bar_empty: bool,
}

struct StripStats {
    total: u32,
    red_hits: u32,
    luma_sum: u64,
    red_dom_sum: i64,
}

fn sample_edge_strip(
    frame: &FrameBuffer,
    rect: PixelRect,
    step_x: u32,
    step_y: u32,
    min_red_dominance: i16,
) -> StripStats {
    let clamped = rect.clamp_to(frame.width, frame.height);
    if clamped.is_empty() {
        return StripStats {
            total: 0,
            red_hits: 0,
            luma_sum: 0,
            red_dom_sum: 0,
        };
    }

    let stride = (frame.width as usize).saturating_mul(4);
    let pixels = &frame.bgra_pixels;

    let mut total = 0u32;
    let mut red_hits = 0u32;
    let mut luma_sum = 0u64;
    let mut red_dom_sum = 0i64;

    let mut y = clamped.y;
    while y < clamped.bottom() {
        let row_base = (y as usize).saturating_mul(stride);
        let mut x = clamped.x;
        while x < clamped.right() {
            let idx = row_base.saturating_add((x as usize).saturating_mul(4));
            if let Some(px) = pixels.get(idx..idx + 4) {
                let (b, g, r) = (px[0], px[1], px[2]);
                let red_dom = i16::from(r) - i16::from(g.max(b));
                total = total.saturating_add(1);
                luma_sum = luma_sum.saturating_add(u64::from(bgr_to_luma(b, g, r)));
                red_dom_sum = red_dom_sum.saturating_add(i64::from(red_dom));
                if red_dom >= min_red_dominance && r >= 80 {
                    red_hits = red_hits.saturating_add(1);
                }
            }
            x = x.saturating_add(step_x);
        }
        y = y.saturating_add(step_y);
    }

    StripStats {
        total,
        red_hits,
        luma_sum,
        red_dom_sum,
    }
}

fn check_uniform_interior(
    frame: &FrameBuffer,
    roi: PixelRect,
    perim_mean_luma: f32,
    perim_mean_red_dom: f32,
) -> bool {
    let stride = (frame.width as usize).saturating_mul(4);
    let pixels = &frame.bgra_pixels;

    let mut min_luma = u8::MAX;
    let mut max_luma = u8::MIN;
    let mut luma_sum = 0u64;
    let mut red_dom_sum = 0i64;
    let mut count = 0u32;

    for gy in 0..4u32 {
        let sy = roi.y.saturating_add((roi.height * (2 + gy * 2)) / 10);
        if sy >= frame.height {
            continue;
        }
        let row_base = (sy as usize).saturating_mul(stride);
        for gx in 0..4u32 {
            let sx = roi.x.saturating_add((roi.width * (2 + gx * 2)) / 10);
            if sx >= frame.width {
                continue;
            }
            let idx = row_base.saturating_add((sx as usize).saturating_mul(4));
            if let Some(px) = pixels.get(idx..idx + 4) {
                let (b, g, r) = (px[0], px[1], px[2]);
                let luma = bgr_to_luma(b, g, r);
                let red_dom = i16::from(r) - i16::from(g.max(b));
                min_luma = min_luma.min(luma);
                max_luma = max_luma.max(luma);
                luma_sum = luma_sum.saturating_add(u64::from(luma));
                red_dom_sum = red_dom_sum.saturating_add(i64::from(red_dom));
                count = count.saturating_add(1);
            }
        }
    }

    if count == 0 {
        return true;
    }

    let int_mean_luma = luma_sum as f32 / count as f32;
    let int_mean_red_dom = red_dom_sum as f32 / count as f32;
    let interior_span = max_luma.saturating_sub(min_luma);

    interior_span < 18
        && (perim_mean_luma - int_mean_luma).abs() < 18.0
        && (perim_mean_red_dom - int_mean_red_dom).abs() < 18.0
}

struct HealthBarMetrics {
    empty: bool,
    red_ratio: f32,
}

fn inspect_health_bar(
    frame: &FrameBuffer,
    health_roi: PixelRect,
    vignette_coverage: f32,
    vignette_min_coverage: f32,
    health_empty_max_green_ratio: f32,
) -> HealthBarMetrics {
    if health_roi.width < 12 || health_roi.height < 4 {
        return HealthBarMetrics {
            empty: false,
            red_ratio: 0.0,
        };
    }

    let green_range = HueRange {
        min_deg: 85.0,
        max_deg: 155.0,
    };
    let red_range = HueRange {
        min_deg: 340.0,
        max_deg: 20.0,
    };

    let step_x = (health_roi.width / 28).clamp(1, 8);
    let step_y = (health_roi.height / 6).clamp(1, 4);
    let stride = (frame.width as usize).saturating_mul(4);
    let pixels = &frame.bgra_pixels;

    let mut total = 0u32;
    let mut green_hits = 0u32;
    let mut red_hits = 0u32;
    let mut dark_hits = 0u32;
    let mut min_luma = u8::MAX;
    let mut max_luma = u8::MIN;
    let mut sum_luma = 0u64;
    let mut sum_b = 0u64;
    let mut sum_g = 0u64;
    let mut sum_r = 0u64;

    let mut y = health_roi.y;
    while y < health_roi.bottom() {
        let row_base = (y as usize).saturating_mul(stride);
        let mut x = health_roi.x;
        while x < health_roi.right() {
            let idx = row_base.saturating_add((x as usize).saturating_mul(4));
            if let Some(px) = pixels.get(idx..idx + 4) {
                let (b, g, r) = (px[0], px[1], px[2]);
                let luma = bgr_to_luma(b, g, r);
                total = total.saturating_add(1);
                min_luma = min_luma.min(luma);
                max_luma = max_luma.max(luma);
                sum_luma = sum_luma.saturating_add(u64::from(luma));
                sum_b = sum_b.saturating_add(u64::from(b));
                sum_g = sum_g.saturating_add(u64::from(g));
                sum_r = sum_r.saturating_add(u64::from(r));

                let max = r.max(g).max(b);
                let min = r.min(g).min(b);
                if luma <= 65 && max.saturating_sub(min) <= 32 {
                    dark_hits = dark_hits.saturating_add(1);
                } else if max >= 64 && u32::from(max - min) * 100 >= u32::from(max) * 35 {
                    let hsv = bgr_to_hsv(b, g, r);
                    if hsv.s >= 0.35 && hsv.v >= 0.25 {
                        if hue_in_range(hsv.h, green_range) {
                            green_hits = green_hits.saturating_add(1);
                        } else if hue_in_range(hsv.h, red_range) {
                            red_hits = red_hits.saturating_add(1);
                        }
                    }
                }
            }
            x = x.saturating_add(step_x);
        }
        y = y.saturating_add(step_y);
    }

    if total == 0 {
        return HealthBarMetrics {
            empty: false,
            red_ratio: 0.0,
        };
    }

    // Sample a narrow exterior margin strip immediately below `health_roi` to reject uniform screens.
    let margin_y = health_roi.bottom().saturating_add(2);
    let margin_rect = PixelRect {
        x: health_roi.x,
        y: margin_y,
        width: health_roi.width,
        height: 6,
    }
    .clamp_to(frame.width, frame.height);

    let mut m_total = 0u32;
    let mut m_luma = 0u64;
    let mut m_b = 0u64;
    let mut m_g = 0u64;
    let mut m_r = 0u64;
    if !margin_rect.is_empty() {
        let mut my = margin_rect.y;
        while my < margin_rect.bottom() {
            let row_base = (my as usize).saturating_mul(stride);
            let mut mx = margin_rect.x;
            while mx < margin_rect.right() {
                let idx = row_base.saturating_add((mx as usize).saturating_mul(4));
                if let Some(px) = pixels.get(idx..idx + 4) {
                    m_total = m_total.saturating_add(1);
                    m_luma = m_luma.saturating_add(u64::from(bgr_to_luma(px[0], px[1], px[2])));
                    m_b = m_b.saturating_add(u64::from(px[0]));
                    m_g = m_g.saturating_add(u64::from(px[1]));
                    m_r = m_r.saturating_add(u64::from(px[2]));
                }
                mx = mx.saturating_add(step_x);
            }
            my = my.saturating_add(2);
        }
    }

    let denom = total as f32;
    let green_ratio = green_hits as f32 / denom;
    let red_ratio = red_hits as f32 / denom;
    let dark_or_red_ratio = (dark_hits.saturating_add(red_hits)) as f32 / denom;
    let internal_span = max_luma.saturating_sub(min_luma);

    let (luma_delta, channel_delta) = if m_total > 0 {
        let m_denom = m_total as f32;
        let l_delta = (sum_luma as f32 / denom - m_luma as f32 / m_denom).abs();
        let b_delta = (sum_b as f32 / denom - m_b as f32 / m_denom).abs();
        let g_delta = (sum_g as f32 / denom - m_g as f32 / m_denom).abs();
        let r_delta = (sum_r as f32 / denom - m_r as f32 / m_denom).abs();
        (l_delta, b_delta.max(g_delta).max(r_delta))
    } else {
        (0.0, 0.0)
    };

    let bar_chrome_present = dark_or_red_ratio >= 0.40
        && (luma_delta >= 10.0 || channel_delta >= 14.0 || internal_span >= 18);

    let empty = bar_chrome_present
        && green_ratio <= health_empty_max_green_ratio
        && (red_ratio >= 0.08 || vignette_coverage >= vignette_min_coverage * 0.5);

    HealthBarMetrics { empty, red_ratio }
}

/// Classifies whether the player character is dead using four-edge red vignette dominance and
/// top-right empty/red health bar chrome verification with zero OCR.
pub fn detect_character_death(
    frame: &FrameBuffer,
    profile: &VisionProfile,
    mapper: &ViewportMapper<'_>,
    anchors: &HudAnchors,
) -> DeathDetectionResult {
    if frame.width < 16 || frame.height < 16 {
        return DeathDetectionResult::default();
    }

    let dt = &profile.thresholds.death;

    // Stage A: Four-edge red perimeter vignette check (< 0.05 ms even at 4K via strided sampling).
    let vignette_roi = mapper
        .resolve_roi(frame, anchors, RoiId::DeathVignette)
        .clamp_to(frame.width, frame.height);
    if vignette_roi.width < 16 || vignette_roi.height < 16 {
        return DeathDetectionResult::default();
    }

    let band_x = (vignette_roi.width / 16).max(2);
    let band_y = (vignette_roi.height / 16).max(2);

    let h_step_x = (vignette_roi.width / 48).clamp(1, 32);
    let h_step_y = (band_y / 8).clamp(1, 16);
    let v_step_x = (band_x / 8).clamp(1, 16);
    let v_step_y = (vignette_roi.height / 48).clamp(1, 32);

    let min_red_dom = i16::from(dt.vignette_red_dominance_min);

    let edges = [
        // Top
        sample_edge_strip(
            frame,
            PixelRect {
                x: vignette_roi.x,
                y: vignette_roi.y,
                width: vignette_roi.width,
                height: band_y,
            },
            h_step_x,
            h_step_y,
            min_red_dom,
        ),
        // Bottom
        sample_edge_strip(
            frame,
            PixelRect {
                x: vignette_roi.x,
                y: vignette_roi.bottom().saturating_sub(band_y),
                width: vignette_roi.width,
                height: band_y,
            },
            h_step_x,
            h_step_y,
            min_red_dom,
        ),
        // Left
        sample_edge_strip(
            frame,
            PixelRect {
                x: vignette_roi.x,
                y: vignette_roi.y,
                width: band_x,
                height: vignette_roi.height,
            },
            v_step_x,
            v_step_y,
            min_red_dom,
        ),
        // Right
        sample_edge_strip(
            frame,
            PixelRect {
                x: vignette_roi.right().saturating_sub(band_x),
                y: vignette_roi.y,
                width: band_x,
                height: vignette_roi.height,
            },
            v_step_x,
            v_step_y,
            min_red_dom,
        ),
    ];

    let mut total_samples = 0u32;
    let mut total_red = 0u32;
    let mut total_luma = 0u64;
    let mut total_red_dom = 0i64;
    let mut active_edges = 0u32;
    let edge_threshold = dt.vignette_min_coverage * 0.6;

    for edge in &edges {
        total_samples = total_samples.saturating_add(edge.total);
        total_red = total_red.saturating_add(edge.red_hits);
        total_luma = total_luma.saturating_add(edge.luma_sum);
        total_red_dom = total_red_dom.saturating_add(edge.red_dom_sum);
        if edge.total > 0 {
            let cov = edge.red_hits as f32 / edge.total as f32;
            if cov >= edge_threshold {
                active_edges = active_edges.saturating_add(1);
            }
        }
    }

    if total_samples == 0 {
        return DeathDetectionResult::default();
    }

    let vignette_coverage = total_red as f32 / total_samples as f32;
    let perim_mean_luma = total_luma as f32 / total_samples as f32;
    let perim_mean_red_dom = total_red_dom as f32 / total_samples as f32;

    let is_uniform_solid =
        check_uniform_interior(frame, vignette_roi, perim_mean_luma, perim_mean_red_dom);

    // Stage B: Top-right health bar empty/red chrome verification.
    let health_roi = mapper
        .resolve_roi(frame, anchors, RoiId::HealthBar)
        .clamp_to(frame.width, frame.height);
    let health = inspect_health_bar(
        frame,
        health_roi,
        vignette_coverage,
        dt.vignette_min_coverage,
        dt.health_empty_max_green_ratio,
    );

    let vignette_fired =
        !is_uniform_solid && active_edges >= 3 && vignette_coverage >= dt.vignette_min_coverage;
    let is_dead = vignette_fired
        || (health.empty
            && (vignette_coverage >= dt.vignette_min_coverage * 0.5 || health.red_ratio >= 0.15));

    if !is_dead {
        return DeathDetectionResult {
            is_dead: false,
            confidence: 0.0,
            vignette_coverage,
            health_bar_empty: health.empty,
        };
    }

    let base_confidence = if vignette_fired && health.empty {
        0.95
    } else if vignette_fired {
        0.82
    } else {
        0.74
    };

    let has_primary_anchor = anchors.topbar.is_some() || anchors.pollen_bar.is_some();
    let confidence = if has_primary_anchor {
        base_confidence
    } else {
        (base_confidence * profile.anchor_loss_confidence_scale).clamp(0.0, 1.0)
    };

    DeathDetectionResult {
        is_dead: true,
        confidence,
        vignette_coverage,
        health_bar_empty: health.empty,
    }
}

#[cfg(test)]
mod tests {
    use prism_ports::FrameBuffer;

    use super::*;
    use crate::PixelRect;
    use crate::profile::{RoiId, VisionProfile};

    fn make_solid_frame(width: u32, height: u32, dpi_scale: f32, bgra: [u8; 4]) -> FrameBuffer {
        let byte_len = (width as usize) * (height as usize) * 4;
        let mut bgra_pixels = vec![0u8; byte_len];
        let mut tile = [0u8; 4096];
        for chunk in tile.as_chunks_mut::<4>().0 {
            *chunk = bgra;
        }
        let mut offset = 0usize;
        while offset < byte_len {
            let take = (byte_len - offset).min(tile.len());
            bgra_pixels[offset..offset + take].copy_from_slice(&tile[..take]);
            offset += take;
        }
        FrameBuffer {
            width,
            height,
            dpi_scale,
            captured_at_ms: 5_000,
            bgra_pixels,
        }
    }

    fn fill_rect(frame: &mut FrameBuffer, rect: PixelRect, bgra: [u8; 4]) {
        let clamped = rect.clamp_to(frame.width, frame.height);
        for y in clamped.y..clamped.bottom() {
            for x in clamped.x..clamped.right() {
                let idx = ((y as usize) * (frame.width as usize) + (x as usize)) * 4;
                frame.bgra_pixels[idx..idx + 4].copy_from_slice(&bgra);
            }
        }
    }

    fn draw_four_edge_red_vignette(frame: &mut FrameBuffer, night: bool) {
        let bx = (frame.width / 18).max(4);
        let by = (frame.height / 18).max(4);
        let red_bgra: [u8; 4] = if night {
            [26, 24, 148, 255]
        } else {
            [35, 32, 210, 255]
        };

        fill_rect(
            frame,
            PixelRect {
                x: 0,
                y: 0,
                width: frame.width,
                height: by,
            },
            red_bgra,
        );
        fill_rect(
            frame,
            PixelRect {
                x: 0,
                y: frame.height.saturating_sub(by),
                width: frame.width,
                height: by,
            },
            red_bgra,
        );
        fill_rect(
            frame,
            PixelRect {
                x: 0,
                y: 0,
                width: bx,
                height: frame.height,
            },
            red_bgra,
        );
        fill_rect(
            frame,
            PixelRect {
                x: frame.width.saturating_sub(bx),
                y: 0,
                width: bx,
                height: frame.height,
            },
            red_bgra,
        );
    }

    fn draw_health_bar(
        frame: &mut FrameBuffer,
        roi: PixelRect,
        healthy_green: bool,
        red_sliver: bool,
    ) {
        fill_rect(frame, roi, [160, 160, 165, 255]);
        let inner = PixelRect {
            x: roi.x + 1,
            y: roi.y + 1,
            width: roi.width.saturating_sub(2),
            height: roi.height.saturating_sub(2),
        };
        fill_rect(frame, inner, [26, 26, 30, 255]);
        if healthy_green {
            fill_rect(
                frame,
                PixelRect {
                    x: inner.x,
                    y: inner.y,
                    width: (inner.width * 9) / 10,
                    height: inner.height,
                },
                [60, 215, 55, 255],
            );
        } else if red_sliver {
            fill_rect(
                frame,
                PixelRect {
                    x: inner.x,
                    y: inner.y,
                    width: (inner.width / 5).max(4),
                    height: inner.height,
                },
                [34, 34, 220, 255],
            );
        }
    }

    #[test]
    fn detects_day_and_night_character_death_and_ignores_rose_pepper_field_scenery() {
        let profile = VisionProfile::embedded_default().unwrap();
        let mapper = ViewportMapper::new(&profile);
        let anchors_present = HudAnchors {
            topbar: Some(PixelRect {
                x: 0,
                y: 0,
                width: 1920,
                height: 36,
            }),
            ..HudAnchors::default()
        };

        let skies = [
            ("day", false, [235u8, 195, 130, 255]),
            ("night", true, [68u8, 34, 24, 255]),
        ];

        for (lighting, night, sky) in skies {
            let health_roi = mapper.resolve_proportional_roi(1920, 1080, 1.0, RoiId::HealthBar);

            let mut both = make_solid_frame(1920, 1080, 1.0, sky);
            draw_four_edge_red_vignette(&mut both, night);
            draw_health_bar(&mut both, health_roi, false, true);
            let res_both = detect_character_death(&both, &profile, &mapper, &anchors_present);
            assert!(
                res_both.is_dead,
                "expected is_dead=true with vignette+empty bar ({lighting}), got {res_both:?}"
            );
            assert!(res_both.health_bar_empty);
            assert!(
                res_both.confidence >= 0.90,
                "expected confidence >= 0.90 when both cues agree ({lighting}), got {res_both:?}"
            );

            let mut vig_only = make_solid_frame(1920, 1080, 1.0, sky);
            draw_four_edge_red_vignette(&mut vig_only, night);
            let res_vig = detect_character_death(&vig_only, &profile, &mapper, &anchors_present);
            assert!(
                res_vig.is_dead,
                "expected is_dead=true on strong four-edge vignette ({lighting}), got {res_vig:?}"
            );
            assert!(
                res_vig.confidence >= 0.75,
                "expected confidence >= 0.75 ({lighting}), got {res_vig:?}"
            );

            let mut healthy_rose = make_solid_frame(1920, 1080, 1.0, sky);
            fill_rect(
                &mut healthy_rose,
                PixelRect {
                    x: 160,
                    y: 520,
                    width: 1600,
                    height: 560,
                },
                [42, 42, 225, 255],
            );
            draw_health_bar(&mut healthy_rose, health_roi, true, false);
            let res_healthy =
                detect_character_death(&healthy_rose, &profile, &mapper, &anchors_present);
            assert!(
                !res_healthy.is_dead,
                "Rose/Pepper red foliage with green health bar must NOT trigger death ({lighting}), got {res_healthy:?}"
            );
            assert!(!res_healthy.health_bar_empty);
        }
    }

    #[test]
    fn rejects_uniform_screens_and_1x1_frames_and_scales_confidence_on_anchor_loss() {
        let profile = VisionProfile::embedded_default().unwrap();
        let mapper = ViewportMapper::new(&profile);
        let anchors_present = HudAnchors {
            topbar: Some(PixelRect {
                x: 0,
                y: 0,
                width: 1920,
                height: 36,
            }),
            ..HudAnchors::default()
        };

        for bgra in [
            [0u8, 0, 0, 255],
            [28, 28, 32, 255],
            [128, 128, 128, 255],
            [255, 255, 255, 255],
            [30, 30, 220, 255],
        ] {
            let uniform = make_solid_frame(1920, 1080, 1.0, bgra);
            let res = detect_character_death(&uniform, &profile, &mapper, &anchors_present);
            assert!(
                !res.is_dead,
                "uniform screen {bgra:?} must return is_dead=false, got {res:?}"
            );
            assert_eq!(res.confidence, 0.0);
        }

        let tiny = make_solid_frame(1, 1, 1.0, [20, 20, 220, 255]);
        let res_tiny = detect_character_death(&tiny, &profile, &mapper, &HudAnchors::default());
        assert!(!res_tiny.is_dead);
        assert_eq!(res_tiny.confidence, 0.0);

        let mut dead = make_solid_frame(1920, 1080, 1.0, [235, 195, 130, 255]);
        draw_four_edge_red_vignette(&mut dead, false);
        let health_roi = mapper.resolve_proportional_roi(1920, 1080, 1.0, RoiId::HealthBar);
        draw_health_bar(&mut dead, health_roi, false, true);

        let anchored = detect_character_death(&dead, &profile, &mapper, &anchors_present);
        let unanchored = detect_character_death(&dead, &profile, &mapper, &HudAnchors::default());
        assert!(anchored.is_dead && unanchored.is_dead);
        assert!(
            unanchored.confidence <= profile.anchor_loss_confidence_scale + 1e-6,
            "expected unanchored confidence <= {}, got {}",
            profile.anchor_loss_confidence_scale,
            unanchored.confidence
        );
        assert!(unanchored.confidence < anchored.confidence);
    }
}
