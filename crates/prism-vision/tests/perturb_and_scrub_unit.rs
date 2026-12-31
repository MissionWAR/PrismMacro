//! Integration tests verifying deterministic `ChaCha8Rng` vision perturbations against
//! `DefaultVisionPipeline`, 100% opaque PII username-zone redaction across all D-04 resolutions
//! and Windows DPI scales (`PROHIB-01`, `T-02-20`), and traversal/symlink/PNG-bomb/atomic-write
//! filesystem safety (`D-03`, `T-02-21`, `FOUND-03`, `VISN-02`).

use std::fs::{self, File};
use std::io::Write;
use std::path::Path;

use image::codecs::png::PngEncoder;
use image::{ColorType, ImageEncoder, Rgba, RgbaImage};
use prism_ports::FrameBuffer;
use prism_vision::{
    DEFAULT_PERTURB_SEED, DefaultVisionPipeline, HivePromptKind, HudAnchors,
    MAX_SCRUB_IMAGE_DIMENSION, MAX_SCRUB_PNG_BYTES, PerturbationPresetConfig, PixelRect, RoiId,
    ScrubConfig, ScrubError, StubTextRecognizer, ViewportMapper, VisionPipeline, VisionProfile,
    apply_perturbation, generate_seeded_perturbations, reject_if_symlink_flag, resolve_pii_zones,
    scrub_frame_buffer, scrub_png_file, scrub_rgba_image, validate_scrub_path,
    verify_frame_pii_zones_masked, verify_rgba_pii_zones_masked,
};
use tempfile::TempDir;

const DAY_SKY: [u8; 4] = [235, 195, 130, 255];
const CLAIM_BANNER: [u8; 4] = [85, 215, 60, 255];
const SENTINEL_RGBA: [u8; 4] = [255, 64, 192, 255];
const SENTINEL_BGRA: [u8; 4] = [192, 64, 255, 255];
const CENTER_SAFE_RGBA: [u8; 4] = [40, 200, 90, 255];
const CENTER_SAFE_BGRA: [u8; 4] = [90, 200, 40, 255];

fn make_solid_frame(
    width: u32,
    height: u32,
    dpi_scale: f32,
    captured_at_ms: u64,
    bgra: [u8; 4],
) -> FrameBuffer {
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
        captured_at_ms,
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

fn fill_rgba_rect(img: &mut RgbaImage, rect: PixelRect, rgba: [u8; 4]) {
    let clamped = rect.clamp_to(img.width(), img.height());
    let px = Rgba(rgba);
    for y in clamped.y..clamped.bottom() {
        for x in clamped.x..clamped.right() {
            img.put_pixel(x, y, px);
        }
    }
}

fn draw_topbar(frame: &mut FrameBuffer, rect: PixelRect) {
    fill_rect(frame, rect, [32, 30, 28, 255]);
    let icon_size = (rect.height / 2).max(6);
    let icon_y = rect.y + (rect.height.saturating_sub(icon_size)) / 2;
    for i in 0..4u32 {
        let icon_x = rect.x + 16 + i * (icon_size + 14);
        fill_rect(
            frame,
            PixelRect {
                x: icon_x,
                y: icon_y,
                width: icon_size,
                height: icon_size,
            },
            [235, 235, 235, 255],
        );
    }
}

fn draw_pollen_bar(frame: &mut FrameBuffer, bar_rect: PixelRect, fill_pct: f32) {
    fill_rect(frame, bar_rect, [22, 22, 26, 255]);
    let inset_x = (bar_rect.width / 24).min(bar_rect.width / 4);
    let inset_y = (bar_rect.height / 6).min(bar_rect.height / 4);
    let inner = PixelRect {
        x: bar_rect.x + inset_x,
        y: bar_rect.y + inset_y,
        width: bar_rect.width.saturating_sub(inset_x * 2),
        height: bar_rect.height.saturating_sub(inset_y * 2),
    };
    fill_rect(frame, inner, [38, 38, 42, 255]);

    let fill_w = ((inner.width as f32) * (fill_pct / 100.0)).round() as u32;
    if fill_w > 0 {
        // Warm orange-gold fill for ~60% pollen
        fill_rect(
            frame,
            PixelRect {
                x: inner.x,
                y: inner.y,
                width: fill_w.min(inner.width),
                height: inner.height,
            },
            [26, 155, 248, 255],
        );
    }

    // Centered numeric overlay band simulating "150,000 / 250,000"
    let text_w = ((inner.width as f32) * 0.10).round() as u32;
    let text_h = (inner.height / 2).max(4);
    fill_rect(
        frame,
        PixelRect {
            x: inner.x + (inner.width.saturating_sub(text_w)) / 2,
            y: inner.y + (inner.height.saturating_sub(text_h)) / 2,
            width: text_w,
            height: text_h,
        },
        [246, 246, 246, 255],
    );
}

fn draw_keycap_e(frame: &mut FrameBuffer, rect: PixelRect) {
    fill_rect(frame, rect, [28, 28, 32, 255]);
    let bw = (rect.width / 16).max(1);
    let bh = (rect.height / 16).max(1);
    fill_rect(
        frame,
        PixelRect {
            x: rect.x + bw,
            y: rect.y + bh,
            width: rect.width.saturating_sub(bw * 2),
            height: rect.height.saturating_sub(bh * 2),
        },
        [242, 242, 242, 255],
    );

    let sx = |u: u32| rect.x + (u * rect.width) / 16;
    let sy = |v: u32| rect.y + (v * rect.height) / 16;
    let sw = |u: u32| ((u * rect.width) / 16).max(1);
    let sh = |v: u32| ((v * rect.height) / 16).max(1);
    let stroke = [24, 24, 28, 255];

    fill_rect(
        frame,
        PixelRect {
            x: sx(4),
            y: sy(3),
            width: sw(2),
            height: sh(10),
        },
        stroke,
    );
    fill_rect(
        frame,
        PixelRect {
            x: sx(4),
            y: sy(3),
            width: sw(8),
            height: sh(2),
        },
        stroke,
    );
    fill_rect(
        frame,
        PixelRect {
            x: sx(4),
            y: sy(7),
            width: sw(7),
            height: sh(2),
        },
        stroke,
    );
    fill_rect(
        frame,
        PixelRect {
            x: sx(4),
            y: sy(11),
            width: sw(8),
            height: sh(2),
        },
        stroke,
    );
}

fn draw_claim_hive_prompt(frame: &mut FrameBuffer, roi: PixelRect) {
    fill_rect(frame, roi, CLAIM_BANNER);
    let side = ((roi.height as f32) * 0.74).round().max(12.0) as u32;
    let kx = roi.x + (roi.width / 16).max(4);
    let ky = roi.y + (roi.height.saturating_sub(side)) / 2;
    draw_keycap_e(
        frame,
        PixelRect {
            x: kx,
            y: ky,
            width: side,
            height: side,
        },
    );
}

fn encode_rgba_png(path: &Path, img: &RgbaImage) {
    let mut bytes = Vec::new();
    let encoder = PngEncoder::new(&mut bytes);
    encoder
        .write_image(img.as_raw(), img.width(), img.height(), ColorType::Rgba8.into())
        .expect("PNG encoding should succeed for synthetic RGBA test image");
    fs::write(path, bytes).expect("writing synthetic PNG fixture should succeed");
}

/// Builds a minimal valid PNG header with an IHDR chunk declaring `width x height` so
/// pre-decode dimension guards trigger without allocating gigabytes of pixel data.
fn build_minimal_png_ihdr_bytes(width: u32, height: u32) -> Vec<u8> {
    fn crc32_ieee(data: &[u8]) -> u32 {
        let mut crc: u32 = 0xFFFF_FFFF;
        for &byte in data {
            crc ^= u32::from(byte);
            for _ in 0..8 {
                let mask = (crc & 1).wrapping_neg();
                crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
            }
        }
        !crc
    }

    let mut out = Vec::with_capacity(57);
    out.extend_from_slice(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]);
    let mut ihdr = Vec::with_capacity(17);
    ihdr.extend_from_slice(b"IHDR");
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]); // 8-bit RGBA, deflate, no filter, non-interlaced
    out.extend_from_slice(&13u32.to_be_bytes());
    out.extend_from_slice(&ihdr);
    out.extend_from_slice(&crc32_ieee(&ihdr).to_be_bytes());
    // Minimal IDAT marker so PNG header parser reaches image info before IEND without allocating pixels
    out.extend_from_slice(&0u32.to_be_bytes());
    out.extend_from_slice(b"IDAT");
    out.extend_from_slice(&crc32_ieee(b"IDAT").to_be_bytes());
    out.extend_from_slice(&0u32.to_be_bytes());
    out.extend_from_slice(b"IEND");
    out.extend_from_slice(&crc32_ieee(b"IEND").to_be_bytes());
    out
}

fn assert_error_has_no_path_leak(err: &ScrubError) {
    let msg = err.to_string();
    assert!(
        !msg.contains('/') && !msg.contains('\\'),
        "ScrubError message must not leak raw filesystem paths: {msg}"
    );
}

#[test]
fn pii_scrubber_opaque_masks_chat_and_leaderboard_across_all_d04_resolutions_and_dpi_scales() {
    let profile = VisionProfile::embedded_default().unwrap();
    let mapper = ViewportMapper::new(&profile);
    let d04_matrix = [
        (1920u32, 1080u32, 1.0f32),
        (1920, 1080, 1.25),
        (2560, 1440, 1.25),
        (2560, 1440, 1.5),
        (3840, 2160, 1.5),
        (1280, 720, 1.0),
        (1366, 768, 1.0),
    ];

    // Supply semi-transparent alpha=40 to prove PROHIB-01 forces opaque alpha=255 unconditionally.
    let caller_cfg = ScrubConfig {
        mask_rgba: [12, 34, 56, 40],
        padding_px: 4,
        extra_rects: Vec::new(),
    };
    let expected_mask_rgba = [12u8, 34, 56, 255];
    let expected_mask_bgra = [56u8, 34, 12, 255];

    for (w, h, dpi) in d04_matrix {
        let raw_chat = mapper.resolve_proportional_roi(w, h, dpi, RoiId::ChatOverlay);
        let raw_lb = mapper.resolve_proportional_roi(w, h, dpi, RoiId::LeaderboardOverlay);
        let (padded_chat, padded_lb) =
            resolve_pii_zones(w, h, dpi, &profile, caller_cfg.padding_px).unwrap();
        assert!(!padded_chat.is_empty() && !padded_lb.is_empty());

        // FrameBuffer path
        let mut frame = make_solid_frame(w, h, dpi, 1000, CENTER_SAFE_BGRA);
        fill_rect(&mut frame, raw_chat, SENTINEL_BGRA);
        fill_rect(&mut frame, raw_lb, SENTINEL_BGRA);

        // Fail-first check BEFORE scrubbing
        assert!(
            !verify_frame_pii_zones_masked(&frame, &profile, &caller_cfg).unwrap(),
            "unscrubbed frame at {w}x{h}@{dpi} must fail PII verification"
        );

        let (mut scrubbed_frame, frame_report) =
            scrub_frame_buffer(&frame, &profile, &caller_cfg).unwrap();
        assert_eq!(frame_report.width, w);
        assert_eq!(frame_report.height, h);
        assert_eq!(frame_report.mask_rgba, expected_mask_rgba);
        assert_eq!(frame_report.chat_rect, padded_chat);
        assert_eq!(frame_report.leaderboard_rect, padded_lb);
        assert!(frame_report.masked_pixel_count >= padded_chat.area() + padded_lb.area());
        assert!(
            verify_frame_pii_zones_masked(&scrubbed_frame, &profile, &caller_cfg).unwrap(),
            "scrubbed frame at {w}x{h}@{dpi} must pass 100% opaque PII verification"
        );

        // Verify zero sentinel pixels inside either zone and untouched center pixel
        for rect in [padded_chat, padded_lb] {
            for y in rect.y..rect.bottom() {
                for x in rect.x..rect.right() {
                    let idx = ((y as usize) * (w as usize) + (x as usize)) * 4;
                    let px = &scrubbed_frame.bgra_pixels[idx..idx + 4];
                    assert_eq!(px, expected_mask_bgra);
                    assert_ne!(px, SENTINEL_BGRA);
                }
            }
        }
        let cx = w / 2;
        let cy = h / 2;
        let center_idx = ((cy as usize) * (w as usize) + (cx as usize)) * 4;
        assert_eq!(
            &scrubbed_frame.bgra_pixels[center_idx..center_idx + 4],
            CENTER_SAFE_BGRA
        );

        // Mutating 1 pixel inside chat_rect (even alpha=254) must flip verifier back to false
        let chat_leak_idx =
            ((padded_chat.y as usize) * (w as usize) + (padded_chat.x as usize)) * 4;
        scrubbed_frame.bgra_pixels[chat_leak_idx + 3] = 254;
        assert!(
            !verify_frame_pii_zones_masked(&scrubbed_frame, &profile, &caller_cfg).unwrap(),
            "1 semi-transparent pixel inside chat zone must fail verification"
        );
        scrubbed_frame.bgra_pixels[chat_leak_idx + 3] = 255;

        let lb_leak_idx = ((padded_lb.y as usize) * (w as usize) + (padded_lb.x as usize)) * 4;
        scrubbed_frame.bgra_pixels[lb_leak_idx] = 255;
        assert!(
            !verify_frame_pii_zones_masked(&scrubbed_frame, &profile, &caller_cfg).unwrap(),
            "1 unmasked pixel inside leaderboard zone must fail verification"
        );

        // RgbaImage path (keep full matrix coverage while running fast)
        let mut rgba_img = RgbaImage::from_pixel(w, h, Rgba(CENTER_SAFE_RGBA));
        fill_rgba_rect(&mut rgba_img, raw_chat, SENTINEL_RGBA);
        fill_rgba_rect(&mut rgba_img, raw_lb, SENTINEL_RGBA);

        assert!(!verify_rgba_pii_zones_masked(&rgba_img, dpi, &profile, &caller_cfg).unwrap());

        let (mut scrubbed_rgba, rgba_report) =
            scrub_rgba_image(&rgba_img, dpi, &profile, &caller_cfg).unwrap();
        assert_eq!(rgba_report.mask_rgba, expected_mask_rgba);
        assert_eq!(rgba_report.chat_rect, padded_chat);
        assert_eq!(rgba_report.leaderboard_rect, padded_lb);
        assert!(verify_rgba_pii_zones_masked(&scrubbed_rgba, dpi, &profile, &caller_cfg).unwrap());
        assert_eq!(scrubbed_rgba.get_pixel(cx, cy).0, CENTER_SAFE_RGBA);

        // Single-pixel leak inside leaderboard zone flips verifier to false
        scrubbed_rgba.put_pixel(padded_lb.x, padded_lb.y, Rgba(SENTINEL_RGBA));
        assert!(!verify_rgba_pii_zones_masked(&scrubbed_rgba, dpi, &profile, &caller_cfg).unwrap());
    }
}

#[test]
fn scrub_path_validation_and_png_file_reject_traversal_symlink_oversized_bomb_and_bad_dpi() {
    let profile = VisionProfile::embedded_default().unwrap();
    let cfg = ScrubConfig::default();
    let dir = TempDir::new().unwrap();

    // Empty path
    let empty_err = validate_scrub_path(Path::new(""), "input", false).unwrap_err();
    assert_eq!(empty_err, ScrubError::EmptyPath("input"));
    assert_error_has_no_path_leak(&empty_err);

    // Parent-directory traversal ('..')
    for bad in ["../escape.png", "nested/../escape.png"] {
        let err = validate_scrub_path(Path::new(bad), "output", false).unwrap_err();
        assert_eq!(err, ScrubError::PathTraversalRejected("output"));
        assert_error_has_no_path_leak(&err);
    }

    // Missing file name (current dir ".")
    let missing_name_err = validate_scrub_path(Path::new("."), "output", false).unwrap_err();
    assert_eq!(missing_name_err, ScrubError::MissingFileName("output"));
    assert_error_has_no_path_leak(&missing_name_err);

    // Directory target
    let dir_err = validate_scrub_path(dir.path(), "output", false).unwrap_err();
    assert_eq!(dir_err, ScrubError::DirectoryTargetRejected("output"));
    assert_error_has_no_path_leak(&dir_err);

    // Deterministic symlink flag helper across all OSes/privileges
    assert_eq!(reject_if_symlink_flag(false, "output"), Ok(()));
    let sym_err = reject_if_symlink_flag(true, "output").unwrap_err();
    assert_eq!(sym_err, ScrubError::SymlinkRejected("output"));
    assert_error_has_no_path_leak(&sym_err);

    // Real OS symlink checks when host permits symlink creation
    let real_png = dir.path().join("real.png");
    let small_img = RgbaImage::from_pixel(64, 64, Rgba(CENTER_SAFE_RGBA));
    encode_rgba_png(&real_png, &small_img);
    let link_png = dir.path().join("link.png");
    let out_ok = dir.path().join("out.png");

    #[cfg(unix)]
    let file_link_ok = std::os::unix::fs::symlink(&real_png, &link_png).is_ok();
    #[cfg(windows)]
    let file_link_ok = std::os::windows::fs::symlink_file(&real_png, &link_png).is_ok();

    if file_link_ok {
        let err_in = scrub_png_file(&link_png, &out_ok, 1.0, &profile, &cfg).unwrap_err();
        assert_eq!(err_in, ScrubError::SymlinkRejected("input"));
        assert_error_has_no_path_leak(&err_in);

        let err_out = scrub_png_file(&real_png, &link_png, 1.0, &profile, &cfg).unwrap_err();
        assert_eq!(err_out, ScrubError::SymlinkRejected("output"));
        assert_error_has_no_path_leak(&err_out);
    }

    // Real OS symlinked parent directory check when permitted
    let real_subdir = dir.path().join("real_sub");
    fs::create_dir_all(&real_subdir).unwrap();
    let link_subdir = dir.path().join("link_sub");
    #[cfg(unix)]
    let dir_link_ok = std::os::unix::fs::symlink(&real_subdir, &link_subdir).is_ok();
    #[cfg(windows)]
    let dir_link_ok = std::os::windows::fs::symlink_dir(&real_subdir, &link_subdir).is_ok();

    if dir_link_ok {
        let nested_out = link_subdir.join("scrubbed.png");
        let err_parent = scrub_png_file(&real_png, &nested_out, 1.0, &profile, &cfg).unwrap_err();
        assert_eq!(err_parent, ScrubError::SymlinkRejected("output"));
        assert_error_has_no_path_leak(&err_parent);
    }

    // Invalid DPI scales
    for bad_dpi in [f32::NAN, 0.0, -1.0, f32::INFINITY] {
        let err = scrub_png_file(&real_png, &out_ok, bad_dpi, &profile, &cfg).unwrap_err();
        assert_eq!(err, ScrubError::InvalidDpiScale);
        assert_error_has_no_path_leak(&err);
    }

    // Oversized file (> MAX_SCRUB_PNG_BYTES = 32 MiB)
    let huge_path = dir.path().join("oversized.png");
    {
        let mut f = File::create(&huge_path).unwrap();
        let chunk = vec![0u8; 1024 * 1024];
        for _ in 0..32 {
            f.write_all(&chunk).unwrap();
        }
        f.write_all(&[1u8; 16]).unwrap();
    }
    let huge_err = scrub_png_file(&huge_path, &out_ok, 1.0, &profile, &cfg).unwrap_err();
    assert_eq!(
        huge_err,
        ScrubError::FileTooLarge {
            max_bytes: MAX_SCRUB_PNG_BYTES,
        }
    );
    assert_error_has_no_path_leak(&huge_err);

    // Pre-decode PNG dimension bomb (> MAX_SCRUB_IMAGE_DIMENSION = 8192)
    let bomb_path = dir.path().join("bomb.png");
    let bomb_bytes = build_minimal_png_ihdr_bytes(
        MAX_SCRUB_IMAGE_DIMENSION + 808,
        MAX_SCRUB_IMAGE_DIMENSION + 808,
    );
    fs::write(&bomb_path, bomb_bytes).unwrap();
    let bomb_err = scrub_png_file(&bomb_path, &out_ok, 1.0, &profile, &cfg).unwrap_err();
    assert_eq!(
        bomb_err,
        ScrubError::ImageDimensionsTooLarge {
            width: MAX_SCRUB_IMAGE_DIMENSION + 808,
            height: MAX_SCRUB_IMAGE_DIMENSION + 808,
            max_dimension: MAX_SCRUB_IMAGE_DIMENSION,
        }
    );
    assert_error_has_no_path_leak(&bomb_err);
}

#[test]
fn scrub_png_file_writes_atomically_and_passes_roundtrip_pii_verification() {
    let profile = VisionProfile::embedded_default().unwrap();
    let mapper = ViewportMapper::new(&profile);
    let cfg = ScrubConfig::default();
    let dir = TempDir::new().unwrap();

    let (w, h, dpi) = (1280u32, 720u32, 1.25f32);
    let raw_chat = mapper.resolve_proportional_roi(w, h, dpi, RoiId::ChatOverlay);
    let raw_lb = mapper.resolve_proportional_roi(w, h, dpi, RoiId::LeaderboardOverlay);

    let mut raw_img = RgbaImage::from_pixel(w, h, Rgba(CENTER_SAFE_RGBA));
    fill_rgba_rect(&mut raw_img, raw_chat, SENTINEL_RGBA);
    fill_rgba_rect(&mut raw_img, raw_lb, SENTINEL_RGBA);

    let input_path = dir.path().join("raw_capture.png");
    let output_path = dir.path().join("scrubbed_capture.png");
    encode_rgba_png(&input_path, &raw_img);

    let report = scrub_png_file(&input_path, &output_path, dpi, &profile, &cfg).unwrap();
    assert_eq!(report.width, w);
    assert_eq!(report.height, h);
    assert_eq!(report.dpi_scale_milli, 1250);
    assert!(report.masked_pixel_count > 0);

    // Zero leftover temporary files in TempDir
    let entries: Vec<_> = fs::read_dir(dir.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(
        entries.len(),
        2,
        "expected only input + output PNGs with zero leftover temp files, found {entries:?}"
    );

    // Decode written PNG and mechanically verify 100% opaque masking and untouched non-PII center
    let decoded = image::open(&output_path).unwrap().to_rgba8();
    assert!(verify_rgba_pii_zones_masked(&decoded, dpi, &profile, &cfg).unwrap());
    assert_eq!(decoded.get_pixel(w / 2, h / 2).0, CENTER_SAFE_RGBA);

    for rect in [report.chat_rect, report.leaderboard_rect] {
        for y in rect.y..rect.bottom() {
            for x in rect.x..rect.right() {
                assert_ne!(decoded.get_pixel(x, y).0, SENTINEL_RGBA);
                assert_eq!(decoded.get_pixel(x, y).0[3], 255);
            }
        }
    }
}

#[test]
fn seeded_perturbations_preserve_default_vision_pipeline_accuracy_and_trigger_overlay_hygiene() {
    let profile = VisionProfile::embedded_default().unwrap();
    let mapper = ViewportMapper::new(&profile);
    let (w, h, dpi) = (1920u32, 1080u32, 1.0f32);

    let mut base = make_solid_frame(w, h, dpi, 50_000, DAY_SKY);
    let topbar_roi = mapper.resolve_proportional_roi(w, h, dpi, RoiId::Topbar);
    let pollen_roi = mapper.resolve_proportional_roi(w, h, dpi, RoiId::PollenBar);
    let prompt_roi = mapper.resolve_roi(
        &base,
        &HudAnchors {
            topbar: Some(topbar_roi),
            pollen_bar: Some(pollen_roi),
            quest_panel: None,
        },
        RoiId::HivePrompt,
    );
    draw_topbar(&mut base, topbar_roi);
    draw_pollen_bar(&mut base, pollen_roi, 60.0);
    draw_claim_hive_prompt(&mut base, prompt_roi);

    let mut pipeline =
        DefaultVisionPipeline::with_profile_and_recognizer(profile.clone(), StubTextRecognizer::new());

    let baseline = pipeline.analyze(&base).unwrap();
    assert!(
        (baseline.bag_fill_pct - 60.0).abs() <= 5.0,
        "baseline bag_fill_pct expected ~60%, got {}",
        baseline.bag_fill_pct
    );
    assert_eq!(baseline.hive_prompt, HivePromptKind::ClaimHive);
    assert!(!baseline.is_disconnected);
    assert!(!baseline.chat_open);
    assert!(!baseline.leaderboard_open);
    assert_eq!(pipeline.recognizer().call_count(), 0);

    let specs =
        generate_seeded_perturbations(DEFAULT_PERTURB_SEED, PerturbationPresetConfig::default());
    assert_eq!(specs.len(), 7);

    for spec in &specs {
        let perturbed = apply_perturbation(&base, &profile, spec).unwrap();
        let facts = pipeline.analyze(&perturbed).unwrap();

        assert!(
            !facts.is_disconnected,
            "perturbation {} must not false-trigger disconnect",
            spec.label
        );
        assert_eq!(
            pipeline.recognizer().call_count(),
            0,
            "perturbation {} must not invoke OCR on non-modal frame",
            spec.label
        );

        match spec.label.as_str() {
            "brightness_contrast"
            | "night_tint"
            | "positional_jitter"
            | "lighting_and_jitter" => {
                assert!(
                    (facts.bag_fill_pct - 60.0).abs() <= 10.0,
                    "perturbation {} drifted bag_fill_pct to {} (expected ~60%)",
                    spec.label,
                    facts.bag_fill_pct
                );
            }
            "chat_occlusion" => {
                assert!(
                    facts.chat_open,
                    "chat_occlusion perturbation must trigger chat_open == true"
                );
            }
            "leaderboard_occlusion" => {
                assert!(
                    facts.leaderboard_open,
                    "leaderboard_occlusion perturbation must trigger leaderboard_open == true"
                );
            }
            "top_banner_occlusion" => {
                // TopBanner occludes the top-center notification area without crashing or disconnecting
                assert_eq!(facts.frame_timestamp_ms, base.captured_at_ms);
            }
            other => panic!("unexpected perturbation label: {other}"),
        }
    }
}
