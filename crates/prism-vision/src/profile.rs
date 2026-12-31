//! Declarative versioned vision profile schema (`D-09`) with bounded, symlink-safe override loading.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::VisionError;

/// Current supported schema version for `data/vision/*.toml` profiles.
pub const VISION_PROFILE_SCHEMA_VERSION: u32 = 1;

/// Maximum profile TOML payload size read into memory (`256 KiB`, `T-02-02`).
pub const MAX_VISION_TOML_BYTES: u64 = 256 * 1024;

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

impl VisionProfile {
    /// Parses and validates the embedded default `data/vision/default_profile.toml`.
    pub fn embedded_default() -> Result<Self, VisionError> {
        Err(VisionError::InvalidProfile("unimplemented"))
    }

    /// Parses and validates a UTF-8 TOML profile string within [`MAX_VISION_TOML_BYTES`].
    pub fn from_toml_str(_raw: &str) -> Result<Self, VisionError> {
        Err(VisionError::InvalidProfile("unimplemented"))
    }

    /// Loads a runtime override profile from disk with symlink rejection and bounded read (`T-02-02`).
    pub fn load_from_path(_path: &Path) -> Result<Self, VisionError> {
        Err(VisionError::InvalidProfile("unimplemented"))
    }

    /// Validates schema version, identifiers, ROI fractions, and numeric threshold bounds.
    pub fn validate(&self) -> Result<(), VisionError> {
        Err(VisionError::InvalidProfile("unimplemented"))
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
        assert!(matches!(
            VisionProfile::load_from_path(&non_utf8_path),
            Err(VisionError::InvalidProfile(_))
        ));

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
            Err(err) if err.kind() == std::io::ErrorKind::PermissionDenied || err.raw_os_error() == Some(1314) => {
                // On Windows without Developer Mode / SeCreateSymbolicLinkPrivilege, verify
                // symlink rejection directly via helper on a synthetic symlink check if needed,
                // or ensure non-regular directory path is rejected cleanly.
                assert!(matches!(
                    VisionProfile::load_from_path(dir.path()),
                    Err(VisionError::InvalidProfile("not_regular_file"))
                ));
            }
            Err(err) => panic!("unexpected error creating symlink for test: {err}"),
        }
    }
}
