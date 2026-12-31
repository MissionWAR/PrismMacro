//! Declarative versioned vision profile schema (`D-09`) with bounded, symlink-safe override loading.

use std::fs::{self, File};
use std::io::{ErrorKind, Read};
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::VisionError;

/// Current supported schema version for `data/vision/*.toml` profiles.
pub const VISION_PROFILE_SCHEMA_VERSION: u32 = 1;

/// Maximum profile TOML payload size read into memory (`256 KiB`, `T-02-02`).
pub const MAX_VISION_TOML_BYTES: u64 = 256 * 1024;

const EMBEDDED_DEFAULT_PROFILE_TOML: &str = include_str!("../../../data/vision/default_profile.toml");

/// Reference anchor corner/edge for resolving a [`NormalizedRoi`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AnchorKind {
    TopLeft,
    TopCenter,
    TopRight,
    LeftCenter,
    Center,
    BottomLeft,
    BottomCenter,
}

/// Named regions of interest resolved by [`crate::ViewportMapper`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RoiId {
    Topbar,
    PollenBar,
    PollenFillBand,
    HivePrompt,
    HiveBalloon,
    BuffStrip,
    HealthBar,
    DeathVignette,
    DisconnectModal,
    DisconnectModalText,
    QuestPanel,
    ChatOverlay,
    LeaderboardOverlay,
}

impl RoiId {
    /// Complete list of all 13 defined vision ROIs.
    pub const ALL: [RoiId; 13] = [
        Self::Topbar,
        Self::PollenBar,
        Self::PollenFillBand,
        Self::HivePrompt,
        Self::HiveBalloon,
        Self::BuffStrip,
        Self::HealthBar,
        Self::DeathVignette,
        Self::DisconnectModal,
        Self::DisconnectModalText,
        Self::QuestPanel,
        Self::ChatOverlay,
        Self::LeaderboardOverlay,
    ];
}

/// Declarative normalized + DPI-scaled ROI specification.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct NormalizedRoi {
    pub anchor: AnchorKind,
    pub x_frac: f32,
    pub y_frac: f32,
    pub w_frac: f32,
    pub h_frac: f32,
    pub dx_logical_px: f32,
    pub dy_logical_px: f32,
    pub min_width_px: u32,
    pub min_height_px: u32,
    pub scale_height_with_dpi: bool,
}

/// Inclusive HSV hue range in degrees (`0.0..360.0`), supporting wrap-around when `min_deg > max_deg`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct HueRange {
    pub min_deg: f32,
    pub max_deg: f32,
}

/// All 13 declarative ROI entries defined in a [`VisionProfile`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VisionRois {
    pub topbar: NormalizedRoi,
    pub pollen_bar: NormalizedRoi,
    pub pollen_fill_band: NormalizedRoi,
    pub hive_prompt: NormalizedRoi,
    pub hive_balloon: NormalizedRoi,
    pub buff_strip: NormalizedRoi,
    pub health_bar: NormalizedRoi,
    pub death_vignette: NormalizedRoi,
    pub disconnect_modal: NormalizedRoi,
    pub disconnect_modal_text: NormalizedRoi,
    pub quest_panel: NormalizedRoi,
    pub chat_overlay: NormalizedRoi,
    pub leaderboard_overlay: NormalizedRoi,
}

/// Declarative HSV/luminance thresholds for backpack pollen bar detection.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PollenThresholds {
    pub hue_min_deg: f32,
    pub hue_max_deg: f32,
    pub wrap_hue_min_deg: f32,
    pub min_saturation: f32,
    pub min_value: f32,
    pub unfilled_max_value: f32,
    pub unfilled_max_saturation: f32,
    pub max_text_gap_frac: f32,
}

/// Declarative thresholds for `[E]` hive prompts and hive balloon presence.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HiveThresholds {
    pub prompt_keycap_min_ncc: f32,
    pub claim_hue_min_deg: f32,
    pub claim_hue_max_deg: f32,
    pub honey_hue_min_deg: f32,
    pub honey_hue_max_deg: f32,
    pub balloon_min_saturation: f32,
    pub balloon_min_value: f32,
    pub balloon_min_area_frac: f32,
}

/// Declarative thresholds for Haste buff icon and stack digit matching.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HasteThresholds {
    pub icon_min_ncc: f32,
    pub digit_min_ncc: f32,
    pub yellow_hue_min_deg: f32,
    pub yellow_hue_max_deg: f32,
    pub yellow_min_saturation: f32,
    pub yellow_min_value: f32,
}

/// Declarative thresholds for character death vignette and empty health bar detection.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeathThresholds {
    pub vignette_red_dominance_min: u8,
    pub vignette_min_coverage: f32,
    pub health_empty_max_green_ratio: f32,
}

/// Declarative thresholds for Roblox disconnect modal detection.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DisconnectThresholds {
    pub modal_dark_luma_min: u8,
    pub modal_dark_luma_max: u8,
    pub modal_max_saturation: f32,
    pub modal_min_uniform_coverage: f32,
    pub button_min_luma: u8,
    pub backdrop_max_mean_luma: u8,
}

/// Declarative thresholds for HUD hygiene (chat, leaderboard, and Roblox topbar).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HygieneThresholds {
    pub chat_dark_panel_min_coverage: f32,
    pub leaderboard_dark_panel_min_coverage: f32,
    pub topbar_min_dark_coverage: f32,
}

/// Declarative thresholds for Quest Log scroll stitching and green-bar completion cues.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QuestLogThresholds {
    pub scrollbar_margin_frac: f32,
    pub ncc_seam_min_score: f32,
    pub plateau_max_mad: f32,
    pub plateau_consecutive_frames: u32,
    pub green_bar_hue_min_deg: f32,
    pub green_bar_hue_max_deg: f32,
    pub green_bar_min_saturation: f32,
    pub green_bar_min_value: f32,
    pub green_complete_ratio: f32,
    pub max_stitched_strip_height_px: u32,
}

/// Aggregated declarative detector thresholds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VisionThresholds {
    pub pollen: PollenThresholds,
    pub hive: HiveThresholds,
    pub haste: HasteThresholds,
    pub death: DeathThresholds,
    pub disconnect: DisconnectThresholds,
    pub hygiene: HygieneThresholds,
    pub quest_log: QuestLogThresholds,
}

/// Versioned declarative vision profile defining HUD ROIs and detector thresholds (`D-09`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VisionProfile {
    pub schema_version: u32,
    pub profile_id: String,
    pub anchor_loss_confidence_scale: f32,
    pub topbar_logical_height_px: f32,
    pub rois: VisionRois,
    pub thresholds: VisionThresholds,
}

fn is_unit_ratio(value: f32) -> bool {
    value.is_finite() && (0.0..=1.0).contains(&value)
}

fn is_positive_unit_ratio(value: f32) -> bool {
    value.is_finite() && value > 0.0 && value <= 1.0
}

fn is_hue_deg(value: f32) -> bool {
    value.is_finite() && (0.0..=360.0).contains(&value)
}

impl VisionProfile {
    /// Parses and validates the embedded default `data/vision/default_profile.toml`.
    pub fn embedded_default() -> Result<Self, VisionError> {
        Self::from_toml_str(EMBEDDED_DEFAULT_PROFILE_TOML)
    }

    /// Parses and validates a UTF-8 TOML profile string within [`MAX_VISION_TOML_BYTES`].
    pub fn from_toml_str(raw: &str) -> Result<Self, VisionError> {
        if raw.len() as u64 > MAX_VISION_TOML_BYTES {
            return Err(VisionError::InvalidProfile("file_too_large"));
        }

        let profile: Self =
            toml::from_str(raw).map_err(|_| VisionError::InvalidProfile("toml_parse"))?;
        profile.validate()?;
        Ok(profile)
    }

    /// Loads a runtime override profile from disk with symlink rejection and bounded read (`T-02-02`).
    pub fn load_from_path(path: &Path) -> Result<Self, VisionError> {
        let meta = fs::symlink_metadata(path).map_err(|err| {
            if err.kind() == ErrorKind::NotFound {
                VisionError::InvalidProfile("not_found")
            } else {
                VisionError::InvalidProfile("metadata_failed")
            }
        })?;

        if meta.file_type().is_symlink() {
            return Err(VisionError::InvalidProfile("symlink_rejected"));
        }
        if !meta.is_file() {
            return Err(VisionError::InvalidProfile("not_regular_file"));
        }
        if meta.len() > MAX_VISION_TOML_BYTES {
            return Err(VisionError::InvalidProfile("file_too_large"));
        }

        let file = File::open(path).map_err(|_| VisionError::InvalidProfile("read_failed"))?;
        let mut bytes = Vec::new();
        file.take(MAX_VISION_TOML_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| VisionError::InvalidProfile("read_failed"))?;

        if bytes.len() as u64 > MAX_VISION_TOML_BYTES {
            return Err(VisionError::InvalidProfile("file_too_large"));
        }

        let raw =
            String::from_utf8(bytes).map_err(|_| VisionError::InvalidProfile("invalid_utf8"))?;
        Self::from_toml_str(&raw)
    }

    /// Validates schema version, identifiers, ROI fractions, and numeric threshold bounds.
    pub fn validate(&self) -> Result<(), VisionError> {
        if self.schema_version != VISION_PROFILE_SCHEMA_VERSION {
            return Err(VisionError::InvalidProfile("unsupported_schema_version"));
        }

        let trimmed_id = self.profile_id.trim();
        if trimmed_id.is_empty() || trimmed_id.len() > 64 {
            return Err(VisionError::InvalidProfile("invalid_profile_id"));
        }

        if !is_unit_ratio(self.anchor_loss_confidence_scale) {
            return Err(VisionError::InvalidProfile("invalid_confidence_scale"));
        }

        if !self.topbar_logical_height_px.is_finite() || self.topbar_logical_height_px <= 0.0 {
            return Err(VisionError::InvalidProfile("invalid_topbar_height"));
        }

        for id in RoiId::ALL {
            let roi = self.roi(id);
            if !is_unit_ratio(roi.x_frac)
                || !is_unit_ratio(roi.y_frac)
                || !is_positive_unit_ratio(roi.w_frac)
                || !is_positive_unit_ratio(roi.h_frac)
                || !roi.dx_logical_px.is_finite()
                || !roi.dy_logical_px.is_finite()
            {
                return Err(VisionError::InvalidProfile("invalid_roi_bounds"));
            }
        }

        let t = &self.thresholds;
        let pollen_ok = is_hue_deg(t.pollen.hue_min_deg)
            && is_hue_deg(t.pollen.hue_max_deg)
            && is_hue_deg(t.pollen.wrap_hue_min_deg)
            && is_unit_ratio(t.pollen.min_saturation)
            && is_unit_ratio(t.pollen.min_value)
            && is_unit_ratio(t.pollen.unfilled_max_value)
            && is_unit_ratio(t.pollen.unfilled_max_saturation)
            && is_unit_ratio(t.pollen.max_text_gap_frac);

        let hive_ok = is_unit_ratio(t.hive.prompt_keycap_min_ncc)
            && is_hue_deg(t.hive.claim_hue_min_deg)
            && is_hue_deg(t.hive.claim_hue_max_deg)
            && is_hue_deg(t.hive.honey_hue_min_deg)
            && is_hue_deg(t.hive.honey_hue_max_deg)
            && is_unit_ratio(t.hive.balloon_min_saturation)
            && is_unit_ratio(t.hive.balloon_min_value)
            && is_unit_ratio(t.hive.balloon_min_area_frac);

        let haste_ok = is_unit_ratio(t.haste.icon_min_ncc)
            && is_unit_ratio(t.haste.digit_min_ncc)
            && is_hue_deg(t.haste.yellow_hue_min_deg)
            && is_hue_deg(t.haste.yellow_hue_max_deg)
            && is_unit_ratio(t.haste.yellow_min_saturation)
            && is_unit_ratio(t.haste.yellow_min_value);

        let death_ok = is_unit_ratio(t.death.vignette_min_coverage)
            && is_unit_ratio(t.death.health_empty_max_green_ratio);

        let disconnect_ok = t.disconnect.modal_dark_luma_min <= t.disconnect.modal_dark_luma_max
            && is_unit_ratio(t.disconnect.modal_max_saturation)
            && is_unit_ratio(t.disconnect.modal_min_uniform_coverage);

        let hygiene_ok = is_unit_ratio(t.hygiene.chat_dark_panel_min_coverage)
            && is_unit_ratio(t.hygiene.leaderboard_dark_panel_min_coverage)
            && is_unit_ratio(t.hygiene.topbar_min_dark_coverage);

        let quest_log_ok = is_unit_ratio(t.quest_log.scrollbar_margin_frac)
            && is_unit_ratio(t.quest_log.ncc_seam_min_score)
            && t.quest_log.plateau_max_mad.is_finite()
            && t.quest_log.plateau_max_mad >= 0.0
            && t.quest_log.plateau_consecutive_frames >= 1
            && is_hue_deg(t.quest_log.green_bar_hue_min_deg)
            && is_hue_deg(t.quest_log.green_bar_hue_max_deg)
            && is_unit_ratio(t.quest_log.green_bar_min_saturation)
            && is_unit_ratio(t.quest_log.green_bar_min_value)
            && is_unit_ratio(t.quest_log.green_complete_ratio)
            && t.quest_log.max_stitched_strip_height_px >= 64;

        if !(pollen_ok
            && hive_ok
            && haste_ok
            && death_ok
            && disconnect_ok
            && hygiene_ok
            && quest_log_ok)
        {
            return Err(VisionError::InvalidProfile("invalid_thresholds"));
        }

        Ok(())
    }

    /// Looks up the declarative [`NormalizedRoi`] for `id`.
    pub fn roi(&self, id: RoiId) -> &NormalizedRoi {
        match id {
            RoiId::Topbar => &self.rois.topbar,
            RoiId::PollenBar => &self.rois.pollen_bar,
            RoiId::PollenFillBand => &self.rois.pollen_fill_band,
            RoiId::HivePrompt => &self.rois.hive_prompt,
            RoiId::HiveBalloon => &self.rois.hive_balloon,
            RoiId::BuffStrip => &self.rois.buff_strip,
            RoiId::HealthBar => &self.rois.health_bar,
            RoiId::DeathVignette => &self.rois.death_vignette,
            RoiId::DisconnectModal => &self.rois.disconnect_modal,
            RoiId::DisconnectModalText => &self.rois.disconnect_modal_text,
            RoiId::QuestPanel => &self.rois.quest_panel,
            RoiId::ChatOverlay => &self.rois.chat_overlay,
            RoiId::LeaderboardOverlay => &self.rois.leaderboard_overlay,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use tempfile::tempdir;

    use super::*;

    #[test]
    fn embedded_default_profile_loads_with_schema_v1_and_all_13_valid_rois() {
        let profile = VisionProfile::embedded_default().unwrap();
        assert_eq!(profile.schema_version, VISION_PROFILE_SCHEMA_VERSION);
        assert_eq!(profile.profile_id, "bss-default-v1");
        assert!((0.0..=1.0).contains(&profile.anchor_loss_confidence_scale));
        assert!(profile.topbar_logical_height_px > 0.0);

        for id in RoiId::ALL {
            let roi = profile.roi(id);
            assert!(roi.x_frac.is_finite() && (0.0..=1.0).contains(&roi.x_frac));
            assert!(roi.y_frac.is_finite() && (0.0..=1.0).contains(&roi.y_frac));
            assert!(roi.w_frac.is_finite() && roi.w_frac > 0.0 && roi.w_frac <= 1.0);
            assert!(roi.h_frac.is_finite() && roi.h_frac > 0.0 && roi.h_frac <= 1.0);
            assert!(roi.dx_logical_px.is_finite());
            assert!(roi.dy_logical_px.is_finite());
        }
    }

    #[test]
    fn runtime_override_rejects_oversized_malformed_wrong_schema_bad_bounds_and_accepts_valid() {
        let dir = tempdir().unwrap();

        // Valid custom override
        let mut custom = VisionProfile::embedded_default().unwrap();
        custom.profile_id = "custom-calibrated-v1".to_owned();
        let valid_toml = toml::to_string_pretty(&custom).unwrap();
        let valid_path = dir.path().join("valid.toml");
        fs::write(&valid_path, &valid_toml).unwrap();
        let loaded = VisionProfile::load_from_path(&valid_path).unwrap();
        assert_eq!(loaded.profile_id, "custom-calibrated-v1");

        // Oversized (> 256 KiB)
        let oversized_path = dir.path().join("oversized.toml");
        let huge = vec![b'#'; (MAX_VISION_TOML_BYTES as usize) + 64];
        fs::write(&oversized_path, &huge).unwrap();
        assert_eq!(
            VisionProfile::load_from_path(&oversized_path),
            Err(VisionError::InvalidProfile("file_too_large"))
        );

        // Invalid UTF-8
        let non_utf8_path = dir.path().join("non_utf8.toml");
        fs::write(&non_utf8_path, [0xFFu8, 0xFE, 0xFD]).unwrap();
        assert_eq!(
            VisionProfile::load_from_path(&non_utf8_path),
            Err(VisionError::InvalidProfile("invalid_utf8"))
        );

        // Malformed TOML
        let bad_toml_path = dir.path().join("malformed.toml");
        fs::write(&bad_toml_path, "schema_version = [unclosed").unwrap();
        assert_eq!(
            VisionProfile::load_from_path(&bad_toml_path),
            Err(VisionError::InvalidProfile("toml_parse"))
        );

        // Wrong schema version
        let wrong_schema = valid_toml.replace("schema_version = 1", "schema_version = 99");
        assert_eq!(
            VisionProfile::from_toml_str(&wrong_schema),
            Err(VisionError::InvalidProfile("unsupported_schema_version"))
        );

        // Out-of-range ROI fraction (> 1.0, < 0.0, NaN)
        let mut bad_roi = custom.clone();
        bad_roi.rois.topbar.w_frac = 1.5;
        assert_eq!(
            bad_roi.validate(),
            Err(VisionError::InvalidProfile("invalid_roi_bounds"))
        );
        bad_roi.rois.topbar.w_frac = -0.1;
        assert_eq!(
            bad_roi.validate(),
            Err(VisionError::InvalidProfile("invalid_roi_bounds"))
        );
        bad_roi.rois.topbar.w_frac = f32::NAN;
        assert_eq!(
            bad_roi.validate(),
            Err(VisionError::InvalidProfile("invalid_roi_bounds"))
        );
    }

    #[test]
    fn runtime_override_rejects_symlinks() {
        let dir = tempdir().unwrap();
        let target = dir.path().join("target.toml");
        let default = VisionProfile::embedded_default().unwrap();
        fs::write(&target, toml::to_string_pretty(&default).unwrap()).unwrap();
        let link = dir.path().join("link.toml");

        #[cfg(unix)]
        let link_result = std::os::unix::fs::symlink(&target, &link);

        #[cfg(windows)]
        let link_result = std::os::windows::fs::symlink_file(&target, &link);

        match link_result {
            Ok(()) => {
                assert_eq!(
                    VisionProfile::load_from_path(&link),
                    Err(VisionError::InvalidProfile("symlink_rejected"))
                );
            }
            Err(err)
                if err.kind() == std::io::ErrorKind::PermissionDenied
                    || err.raw_os_error() == Some(1314) =>
            {
                assert_eq!(
                    VisionProfile::load_from_path(dir.path()),
                    Err(VisionError::InvalidProfile("not_regular_file"))
                );
            }
            Err(err) => panic!("unexpected error creating symlink for test: {err}"),
        }
    }
}
