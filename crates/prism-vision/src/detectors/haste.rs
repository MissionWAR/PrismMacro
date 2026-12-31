//! Zero-OCR buff-strip Haste lightning icon NCC and `1..=10` stack-badge bitmap NCC detector
//! (`D-07`, `D-10`, `D-12`).

use prism_ports::FrameBuffer;

use crate::HudAnchors;
use crate::profile::VisionProfile;
use crate::viewport::ViewportMapper;

/// Output of the zero-OCR Haste buff stack detector.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct HasteDetectionResult {
    pub haste_stacks: u8,
    pub confidence: f32,
    pub icon_ncc: f32,
    pub digit_ncc: f32,
}

const fn bitmap_16x16(rows: [&[u8; 16]; 16], bg: u8, fg: u8) -> [u8; 256] {
    let mut out = [bg; 256];
    let mut y = 0usize;
    while y < 16 {
        let mut x = 0usize;
        while x < 16 {
            if rows[y][x] == b'#' {
                out[y * 16 + x] = fg;
            }
            x += 1;
        }
        y += 1;
    }
    out
}

const fn bitmap_10x10(rows: [&[u8; 10]; 10], bg: u8, fg: u8) -> [u8; 100] {
    let mut out = [bg; 100];
    let mut y = 0usize;
    while y < 10 {
        let mut x = 0usize;
        while x < 10 {
            if rows[y][x] == b'#' {
                out[y * 10 + x] = fg;
            }
            x += 1;
        }
        y += 1;
    }
    out
}

/// Canonical `16x16` grayscale Haste lightning-bolt icon template (`28` background, `245` strokes).
pub const HASTE_ICON_TEMPLATE_16X16: [u8; 256] = bitmap_16x16(
    [
        b"................",
        b".......####.....",
        b"......####......",
        b".....####.......",
        b"....####........",
        b"...####.........",
        b"..##########....",
        b"..##########....",
        b"......####......",
        b".....####.......",
        b"....####........",
        b"...####.........",
        b"..####..........",
        b"..###...........",
        b"..##............",
        b"................",
    ],
    28,
    245,
);

/// Canonical `10x10` grayscale stack-badge bitmap templates for Haste stack counts `1..=10`
/// (index `0` = `"1"` through index `9` = `"10"`).
pub const STACK_BADGE_TEMPLATES_10X10: [[u8; 100]; 10] = [
    // "1"
    bitmap_10x10(
        [
            b"..........",
            b"....##....",
            b"...###....",
            b"..####....",
            b"....##....",
            b"....##....",
            b"....##....",
            b"....##....",
            b"..######..",
            b"..........",
        ],
        24,
        246,
    ),
    // "2"
    bitmap_10x10(
        [
            b"..........",
            b"..######..",
            b".##....##.",
            b".......##.",
            b".....###..",
            b"...###....",
            b"..##......",
            b".##.......",
            b".########.",
            b"..........",
        ],
        24,
        246,
    ),
    // "3"
    bitmap_10x10(
        [
            b"..........",
            b"..######..",
            b".##....##.",
            b".......##.",
            b"....####..",
            b".......##.",
            b".##....##.",
            b".##....##.",
            b"..######..",
            b"..........",
        ],
        24,
        246,
    ),
    // "4"
    bitmap_10x10(
        [
            b"..........",
            b".....###..",
            b"....####..",
            b"...##.##..",
            b"..##..##..",
            b".########.",
            b"......##..",
            b"......##..",
            b"......##..",
            b"..........",
        ],
        24,
        246,
    ),
    // "5"
    bitmap_10x10(
        [
            b"..........",
            b".########.",
            b".##.......",
            b".##.......",
            b".#######..",
            b".......##.",
            b".......##.",
            b".##....##.",
            b"..######..",
            b"..........",
        ],
        24,
        246,
    ),
    // "6"
    bitmap_10x10(
        [
            b"..........",
            b"...#####..",
            b"..##......",
            b".##.......",
            b".#######..",
            b".##....##.",
            b".##....##.",
            b".##....##.",
            b"..######..",
            b"..........",
        ],
        24,
        246,
    ),
    // "7"
    bitmap_10x10(
        [
            b"..........",
            b".########.",
            b".########.",
            b"......##..",
            b".....##...",
            b"....##....",
            b"...##.....",
            b"...##.....",
            b"...##.....",
            b"..........",
        ],
        24,
        246,
    ),
    // "8"
    bitmap_10x10(
        [
            b"..........",
            b"..######..",
            b".##....##.",
            b".##....##.",
            b"..######..",
            b".##....##.",
            b".##....##.",
            b".##....##.",
            b"..######..",
            b"..........",
        ],
        24,
        246,
    ),
    // "9"
    bitmap_10x10(
        [
            b"..........",
            b"..######..",
            b".##....##.",
            b".##....##.",
            b"..#######.",
            b".......##.",
            b"......##..",
            b"....###...",
            b"..####....",
            b"..........",
        ],
        24,
        246,
    ),
    // "10"
    bitmap_10x10(
        [
            b"..........",
            b"..#..###..",
            b".##.##.##.",
            b"..#.##.##.",
            b"..#.##.##.",
            b"..#.##.##.",
            b"..#.##.##.",
            b"..#.##.##.",
            b".###.###..",
            b"..........",
        ],
        24,
        246,
    ),
];

/// Scans [`crate::RoiId::BuffStrip`] using yellow-bright HSV pre-filtering, `16x16` Haste
/// lightning icon NCC, and `10x10` stack-badge bitmap NCC with strictly zero OCR.
pub fn detect_haste_stacks(
    _frame: &FrameBuffer,
    _profile: &VisionProfile,
    _mapper: &ViewportMapper<'_>,
    _anchors: &HudAnchors,
) -> HasteDetectionResult {
    HasteDetectionResult::default()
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
            captured_at_ms: 4_000,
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

    fn draw_haste_tile(
        frame: &mut FrameBuffer,
        rect: PixelRect,
        stacks: Option<u8>,
        night: bool,
    ) {
        let clamped = rect.clamp_to(frame.width, frame.height);
        if clamped.is_empty() {
            return;
        }
        let tile_bg: [u8; 4] = if night {
            [24, 24, 30, 255]
        } else {
            [30, 30, 36, 255]
        };
        let bolt_fg: [u8; 4] = if night {
            [18, 200, 232, 255]
        } else {
            [22, 232, 252, 255]
        };

        for dy in 0..clamped.height {
            let ty = ((dy as usize) * 16 / (clamped.height as usize)).min(15);
            for dx in 0..clamped.width {
                let tx = ((dx as usize) * 16 / (clamped.width as usize)).min(15);
                let is_fg = HASTE_ICON_TEMPLATE_16X16[ty * 16 + tx] > 128;
                let px = if is_fg { bolt_fg } else { tile_bg };
                let idx = (((clamped.y + dy) as usize) * (frame.width as usize)
                    + ((clamped.x + dx) as usize))
                    * 4;
                frame.bgra_pixels[idx..idx + 4].copy_from_slice(&px);
            }
        }

        if let Some(count) = stacks
            && (1..=10).contains(&count)
        {
            let badge_x = clamped.x + ((clamped.width as f32) * 0.44).round() as u32;
            let badge_y = clamped.y + ((clamped.height as f32) * 0.46).round() as u32;
            let badge_r = clamped.x + ((clamped.width as f32) * 0.98).round() as u32;
            let badge_b = clamped.y + ((clamped.height as f32) * 0.98).round() as u32;
            let badge = PixelRect {
                x: badge_x,
                y: badge_y,
                width: badge_r.saturating_sub(badge_x).max(1),
                height: badge_b.saturating_sub(badge_y).max(1),
            }
            .clamp_to(frame.width, frame.height);

            let template = &STACK_BADGE_TEMPLATES_10X10[usize::from(count - 1)];
            let badge_bg = [22u8, 22, 26, 255];
            let badge_fg = [246u8, 246, 246, 255];
            for dy in 0..badge.height {
                let ty = ((dy as usize) * 10 / (badge.height as usize)).min(9);
                for dx in 0..badge.width {
                    let tx = ((dx as usize) * 10 / (badge.width as usize)).min(9);
                    let px = if template[ty * 10 + tx] > 128 {
                        badge_fg
                    } else {
                        badge_bg
                    };
                    let idx = (((badge.y + dy) as usize) * (frame.width as usize)
                        + ((badge.x + dx) as usize))
                        * 4;
                    frame.bgra_pixels[idx..idx + 4].copy_from_slice(&px);
                }
            }
        }
    }

    fn draw_non_haste_buff_tile(frame: &mut FrameBuffer, rect: PixelRect, accent: [u8; 4]) {
        fill_rect(frame, rect, [28, 28, 34, 255]);
        let inset = (rect.width / 5).max(2);
        fill_rect(
            frame,
            PixelRect {
                x: rect.x + inset,
                y: rect.y + inset,
                width: rect.width.saturating_sub(inset * 2),
                height: rect.height.saturating_sub(inset * 2),
            },
            accent,
        );
    }

    #[test]
    fn detects_haste_stacks_1_to_10_and_bare_tile_across_dpi_slots_and_day_night() {
        let profile = VisionProfile::embedded_default().unwrap();
        let mapper = ViewportMapper::new(&profile);

        let configs = [
            (1920u32, 1080u32, 1.0f32),
            (2560, 1440, 1.5),
            (1280, 720, 1.0),
        ];
        let skies = [
            ("day", false, [235u8, 195, 130, 255]),
            ("night", true, [68u8, 34, 24, 255]),
        ];

        let anchors_present = HudAnchors {
            topbar: Some(PixelRect {
                x: 0,
                y: 0,
                width: 1920,
                height: 36,
            }),
            ..HudAnchors::default()
        };

        for (w, h, dpi) in configs {
            let strip = mapper.resolve_proportional_roi(w, h, dpi, RoiId::BuffStrip);
            let slot_size = strip.height.clamp(16, strip.width);
            let gap = (slot_size / 8).max(4);

            for (lighting, night, sky) in skies {
                for (slot_idx, badge, expected) in [
                    (0u32, None, 1u8),
                    (0, Some(1), 1),
                    (1, Some(2), 2),
                    (2, Some(5), 5),
                    (1, Some(7), 7),
                    (3, Some(10), 10),
                ] {
                    let mut frame = make_solid_frame(w, h, dpi, sky);
                    for idx in 0..4u32 {
                        let x = strip.x + idx * (slot_size + gap);
                        let tile_rect = PixelRect {
                            x,
                            y: strip.y,
                            width: slot_size,
                            height: slot_size,
                        };
                        if idx == slot_idx {
                            draw_haste_tile(&mut frame, tile_rect, badge, night);
                        } else {
                            let color = match idx % 3 {
                                0 => [235, 130, 45, 255], // blue boost
                                1 => [55, 65, 235, 255],  // red boost
                                _ => [75, 215, 70, 255],  // focus green
                            };
                            draw_non_haste_buff_tile(&mut frame, tile_rect, color);
                        }
                    }

                    let res = detect_haste_stacks(&frame, &profile, &mapper, &anchors_present);
                    assert_eq!(
                        res.haste_stacks, expected,
                        "expected haste_stacks={expected} at {w}x{h}@{dpi} ({lighting}, slot={slot_idx}, badge={badge:?}), got {res:?}"
                    );
                    assert!(
                        res.icon_ncc >= profile.thresholds.haste.icon_min_ncc,
                        "expected icon_ncc >= {}, got {}",
                        profile.thresholds.haste.icon_min_ncc,
                        res.icon_ncc
                    );
                    assert!(
                        res.confidence >= 0.75,
                        "expected confidence >= 0.75, got {res:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn rejects_non_haste_buffs_uniform_screens_1x1_and_scales_confidence_on_anchor_loss() {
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

        // 1. Empty buff strip
        let empty_day = make_solid_frame(1920, 1080, 1.0, [235, 195, 130, 255]);
        let res_empty = detect_haste_stacks(&empty_day, &profile, &mapper, &anchors_present);
        assert_eq!(res_empty.haste_stacks, 0);
        assert_eq!(res_empty.icon_ncc, 0.0);
        assert_eq!(res_empty.confidence, 0.0);

        // 2. Non-Haste blue/red/green buff tiles only
        let mut non_haste = make_solid_frame(1920, 1080, 1.0, [235, 195, 130, 255]);
        let strip = mapper.resolve_proportional_roi(1920, 1080, 1.0, RoiId::BuffStrip);
        let slot_size = strip.height.clamp(16, strip.width);
        for (idx, color) in [
            [235u8, 120, 40, 255],
            [45, 55, 235, 255],
            [65, 215, 65, 255],
            [215, 70, 215, 255],
        ]
        .iter()
        .enumerate()
        {
            let rect = PixelRect {
                x: strip.x + (idx as u32) * (slot_size + 6),
                y: strip.y,
                width: slot_size,
                height: slot_size,
            };
            draw_non_haste_buff_tile(&mut non_haste, rect, *color);
        }
        let res_non_haste = detect_haste_stacks(&non_haste, &profile, &mapper, &anchors_present);
        assert_eq!(res_non_haste.haste_stacks, 0);
        assert_eq!(res_non_haste.icon_ncc, 0.0);
        assert_eq!(res_non_haste.confidence, 0.0);

        // 3. Uniform solid black, white, and bright yellow screens
        for bgra in [
            [0u8, 0, 0, 255],
            [255, 255, 255, 255],
            [20, 230, 250, 255],
        ] {
            let uniform = make_solid_frame(1920, 1080, 1.0, bgra);
            let res = detect_haste_stacks(&uniform, &profile, &mapper, &anchors_present);
            assert_eq!(res.haste_stacks, 0);
            assert_eq!(res.icon_ncc, 0.0);
            assert_eq!(res.confidence, 0.0);
        }

        // 4. Minimal 1x1 valid frame
        let tiny = make_solid_frame(1, 1, 1.0, [20, 230, 250, 255]);
        let res_tiny = detect_haste_stacks(&tiny, &profile, &mapper, &HudAnchors::default());
        assert_eq!(res_tiny.haste_stacks, 0);
        assert_eq!(res_tiny.icon_ncc, 0.0);
        assert_eq!(res_tiny.confidence, 0.0);

        // 5. Missing primary HUD anchors scale confidence down by <= anchor_loss_confidence_scale
        let mut with_haste = make_solid_frame(1920, 1080, 1.0, [235, 195, 130, 255]);
        draw_haste_tile(
            &mut with_haste,
            PixelRect {
                x: strip.x,
                y: strip.y,
                width: slot_size,
                height: slot_size,
            },
            Some(6),
            false,
        );
        let res_anchored = detect_haste_stacks(&with_haste, &profile, &mapper, &anchors_present);
        let res_unanchored =
            detect_haste_stacks(&with_haste, &profile, &mapper, &HudAnchors::default());
        assert_eq!(res_anchored.haste_stacks, 6);
        assert_eq!(res_unanchored.haste_stacks, 6);
        assert!(res_unanchored.confidence > 0.0);
        assert!(
            res_unanchored.confidence <= profile.anchor_loss_confidence_scale + 1e-6,
            "expected unanchored confidence <= {}, got {}",
            profile.anchor_loss_confidence_scale,
            res_unanchored.confidence
        );
        assert!(res_unanchored.confidence < res_anchored.confidence);
    }
}
