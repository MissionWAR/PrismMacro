//! Declarative canonical BSS quest vocabulary dictionary (`D-16`), fuzzy `strsim` matching,
//! and ReDoS-free UTF-8-safe numeric progress sanitization (`D-08`, `T-02-08`, `T-02-09`).

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::VisionError;

/// Current supported schema version for `data/dictionaries/bss_quests.toml`.
pub const DICTIONARY_SCHEMA_VERSION: u32 = 1;

/// Hard upper bound (`256 KiB`) for any runtime TOML quest dictionary file (`T-02-08`).
pub const MAX_DICTIONARY_TOML_BYTES: u64 = 256 * 1024;

/// Hard character-count cap on a single numeric OCR token (`T-02-09`).
pub const MAX_NUMERIC_TOKEN_CHARS: usize = 32;

/// The 8 core v1 automated quest bears (`D-15`, `D-16`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum V1Bear {
    BlackBear,
    MotherBear,
    BrownBear,
    PandaBear,
    ScienceBear,
    PolarBear,
    GiftedBuckoBee,
    GiftedRileyBee,
}

impl V1Bear {
    /// Parses a canonical lowercase `snake_case` dictionary ID into a [`V1Bear`].
    pub fn from_id(id: &str) -> Option<Self> {
        match id {
            "black_bear" => Some(Self::BlackBear),
            "mother_bear" => Some(Self::MotherBear),
            "brown_bear" => Some(Self::BrownBear),
            "panda_bear" => Some(Self::PandaBear),
            "science_bear" => Some(Self::ScienceBear),
            "polar_bear" => Some(Self::PolarBear),
            "gifted_bucko_bee" => Some(Self::GiftedBuckoBee),
            "gifted_riley_bee" => Some(Self::GiftedRileyBee),
            _ => None,
        }
    }

    /// Returns the canonical lowercase `snake_case` dictionary ID.
    pub const fn id(self) -> &'static str {
        match self {
            Self::BlackBear => "black_bear",
            Self::MotherBear => "mother_bear",
            Self::BrownBear => "brown_bear",
            Self::PandaBear => "panda_bear",
            Self::ScienceBear => "science_bear",
            Self::PolarBear => "polar_bear",
            Self::GiftedBuckoBee => "gifted_bucko_bee",
            Self::GiftedRileyBee => "gifted_riley_bee",
        }
    }

    /// Returns the canonical display name in Bee Swarm Simulator.
    pub const fn canonical_name(self) -> &'static str {
        match self {
            Self::BlackBear => "Black Bear",
            Self::MotherBear => "Mother Bear",
            Self::BrownBear => "Brown Bear",
            Self::PandaBear => "Panda Bear",
            Self::ScienceBear => "Science Bear",
            Self::PolarBear => "Polar Bear",
            Self::GiftedBuckoBee => "Gifted Bucko Bee",
            Self::GiftedRileyBee => "Gifted Riley Bee",
        }
    }
}

/// Lossless quest giver classification separating the 8 v1 bears from other NPCs (`D-15`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum QuestBearId {
    KnownV1(V1Bear),
    Other(String),
}

/// Generic canonical vocabulary entry with OCR aliases.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DictionaryEntry {
    pub id: String,
    pub canonical: String,
    pub aliases: Vec<String>,
}

/// Canonical BSS field entry with bee gate requirement.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FieldEntry {
    pub id: String,
    pub canonical: String,
    pub gate_bees: u8,
    pub aliases: Vec<String>,
}

/// Canonical BSS mob entry with singular/plural names and OCR aliases.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobEntry {
    pub id: String,
    pub canonical: String,
    pub plural: String,
    pub aliases: Vec<String>,
}

/// Objective keyword groups for treats, goo, boosters, completion markers, and quarantine cues.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuestKeywords {
    pub treat_keywords: Vec<String>,
    pub goo_keywords: Vec<String>,
    pub booster_keywords: Vec<String>,
    pub completion_markers: Vec<String>,
    pub quarantine_keywords: Vec<String>,
}

/// Configured `strsim::normalized_damerau_levenshtein` similarity thresholds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FuzzyThresholds {
    pub bear_min_similarity: f64,
    pub field_min_similarity: f64,
    pub mob_min_similarity: f64,
    pub token_min_similarity: f64,
    pub line_dedup_min_similarity: f64,
}

/// OCR lookalike character substitution tables applied strictly inside numeric spans (`D-08`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NumericSubstitutions {
    pub zero_chars: Vec<String>,
    pub one_chars: Vec<String>,
    pub five_chars: Vec<String>,
    pub strip_separators: Vec<String>,
}

/// Result of classifying a quest bear header line.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BearMatch {
    pub bear_id: QuestBearId,
    pub canonical_name: String,
    pub similarity: f64,
}

/// Result of fuzzy-matching a canonical field, mob, token family, or pollen color.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DictionaryMatch {
    pub id: String,
    pub canonical: String,
    pub similarity: f64,
}

/// Parsed `<current> / <target>` numeric progress pair and its UTF-8 byte span in the cleaned line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProgressCounts {
    pub current: u64,
    pub target: u64,
    pub span_start: usize,
    pub span_end: usize,
}

/// Losslessly normalized quest objective line (`D-15`, `D-16`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NormalizedObjective {
    pub raw_text: String,
    pub normalized_description: String,
    pub progress: Option<ProgressCounts>,
    pub matched_field: Option<String>,
    pub matched_mob: Option<String>,
    pub matched_token: Option<String>,
    pub matched_pollen_color: Option<String>,
    pub has_completion_marker: bool,
    pub has_quarantine_keyword: bool,
    pub unrecognized: bool,
    pub confidence: f32,
}

/// Declarative BSS quest dictionary loaded from `data/dictionaries/bss_quests.toml` (`D-16`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QuestDictionary {
    pub schema_version: u32,
    pub game: String,
    pub locale: String,
    pub v1_bears: Vec<DictionaryEntry>,
    pub known_other_bears: Vec<DictionaryEntry>,
    pub fields: Vec<FieldEntry>,
    pub mobs: Vec<MobEntry>,
    pub token_families: Vec<DictionaryEntry>,
    pub pollen_colors: Vec<DictionaryEntry>,
    pub keywords: QuestKeywords,
    pub fuzzy_thresholds: FuzzyThresholds,
    pub ocr_numeric_substitutions: NumericSubstitutions,
}

impl QuestDictionary {
    /// Parses and validates the embedded default `data/dictionaries/bss_quests.toml`.
    pub fn embedded_default() -> Result<Self, VisionError> {
        Err(VisionError::InvalidDictionary("unimplemented"))
    }

    /// Parses and validates a UTF-8 TOML dictionary string within [`MAX_DICTIONARY_TOML_BYTES`].
    pub fn from_toml_str(_raw: &str) -> Result<Self, VisionError> {
        Err(VisionError::InvalidDictionary("unimplemented"))
    }

    /// Loads a runtime override dictionary from disk with symlink rejection and bounded read (`T-02-08`).
    pub fn load_from_path(_path: &Path) -> Result<Self, VisionError> {
        Err(VisionError::InvalidDictionary("unimplemented"))
    }

    /// Validates dictionary schema version, unique IDs, thresholds, and substitution entries.
    pub fn validate(&self) -> Result<(), VisionError> {
        Err(VisionError::InvalidDictionary("unimplemented"))
    }

    /// Performs UTF-8 scalar-safe whitespace collapsing and edge decoration cleanup (`VISN-03`).
    pub fn clean_ocr_text(_raw: &str) -> String {
        String::new()
    }

    /// Normalizes a non-v1 bear header string safely, returning `None` for empty/blank text.
    pub fn normalize_other_bear_name(_raw: &str) -> Option<String> {
        None
    }

    /// Classifies a quest header into `KnownV1(V1Bear)` or `Other(canonical)` without coercing non-v1 bears.
    pub fn match_bear_header(&self, _raw: &str) -> Option<BearMatch> {
        None
    }

    /// Fuzzy-matches a canonical BSS field inside `text`.
    pub fn match_field(&self, _text: &str) -> Option<DictionaryMatch> {
        None
    }

    /// Fuzzy-matches a canonical BSS mob inside `text`.
    pub fn match_mob(&self, _text: &str) -> Option<DictionaryMatch> {
        None
    }

    /// Fuzzy-matches a canonical BSS ability/reward token family inside `text`.
    pub fn match_token_family(&self, _text: &str) -> Option<DictionaryMatch> {
        None
    }

    /// Fuzzy-matches a canonical BSS pollen color inside `text`.
    pub fn match_pollen_color(&self, _text: &str) -> Option<DictionaryMatch> {
        None
    }

    /// Returns `true` if `text` contains a configured quest completion marker (e.g., `"Complete!"`).
    pub fn is_completion_marker(&self, _text: &str) -> bool {
        false
    }

    /// Returns `true` if `text` contains a configured quarantine keyword (e.g., `"Royal Jelly"`).
    pub fn contains_quarantine_keyword(&self, _text: &str) -> bool {
        false
    }

    /// Returns `true` if two cleaned OCR lines are fuzzy duplicates (`>= line_dedup_min_similarity`).
    pub fn is_duplicate_line(&self, _a: &str, _b: &str) -> bool {
        false
    }

    /// Sanitizes an OCR numeric token (`0/O/o/D`, `1/I/l/|`, `5/S/s`, `,`/`.`) without overflow panics.
    pub fn sanitize_numeric_token(&self, _token: &str) -> Option<u64> {
        None
    }

    /// Extracts the rightmost valid `<current> / <target>` progress span in linear `O(N)` time (`T-02-09`).
    pub fn parse_progress_counts(&self, _line: &str) -> Option<ProgressCounts> {
        None
    }

    /// Losslessly normalizes an OCR objective line into structured domain matches and progress counts.
    pub fn normalize_objective_line(&self, raw: &str) -> NormalizedObjective {
        NormalizedObjective {
            raw_text: raw.to_owned(),
            normalized_description: String::new(),
            progress: None,
            matched_field: None,
            matched_mob: None,
            matched_token: None,
            matched_pollen_color: None,
            has_completion_marker: false,
            has_quarantine_keyword: false,
            unrecognized: true,
            confidence: 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::time::Instant;

    use tempfile::tempdir;

    use super::*;

    #[test]
    fn embedded_dictionary_loads_and_runtime_override_enforces_security_and_schema_bounds() {
        let dict = QuestDictionary::embedded_default().unwrap();
        assert_eq!(dict.schema_version, DICTIONARY_SCHEMA_VERSION);
        assert_eq!(dict.v1_bears.len(), 8);
        assert_eq!(dict.fields.len(), 17);
        assert!(!dict.known_other_bears.is_empty());
        assert!(!dict.mobs.is_empty());
        assert!(!dict.token_families.is_empty());
        assert!(!dict.pollen_colors.is_empty());
        assert!(!dict.keywords.completion_markers.is_empty());
        assert!(!dict.keywords.quarantine_keywords.is_empty());

        let dir = tempdir().unwrap();

        // Valid runtime override roundtrip
        let valid_toml = toml::to_string_pretty(&dict).unwrap();
        let valid_path = dir.path().join("valid_dict.toml");
        fs::write(&valid_path, &valid_toml).unwrap();
        let loaded = QuestDictionary::load_from_path(&valid_path).unwrap();
        assert_eq!(loaded.fields.len(), 17);

        // Oversized (> 256 KiB)
        let oversized_path = dir.path().join("huge.toml");
        fs::write(&oversized_path, vec![b'#'; (MAX_DICTIONARY_TOML_BYTES as usize) + 64]).unwrap();
        assert_eq!(
            QuestDictionary::load_from_path(&oversized_path),
            Err(VisionError::InvalidDictionary("file_too_large"))
        );

        // Malformed TOML
        let malformed_path = dir.path().join("malformed.toml");
        fs::write(&malformed_path, "schema_version = [broken").unwrap();
        assert_eq!(
            QuestDictionary::load_from_path(&malformed_path),
            Err(VisionError::InvalidDictionary("toml_parse"))
        );

        // Wrong schema version
        let wrong_schema = valid_toml.replace("schema_version = 1", "schema_version = 7");
        assert!(QuestDictionary::from_toml_str(&wrong_schema).is_err());

        // Missing bears / fields
        let mut missing_bear = dict.clone();
        missing_bear.v1_bears.pop();
        assert!(missing_bear.validate().is_err());

        let mut missing_field = dict.clone();
        missing_field.fields.pop();
        assert!(missing_field.validate().is_err());

        // Out-of-range fuzzy thresholds (< 0.0, > 1.0, NaN)
        for bad_val in [-0.1, 1.05, f64::NAN] {
            let mut bad = dict.clone();
            bad.fuzzy_thresholds.bear_min_similarity = bad_val;
            assert!(bad.validate().is_err());
        }

        // Symlink rejection (or directory fallback on non-elevated Windows)
        let link = dir.path().join("link_dict.toml");
        #[cfg(unix)]
        let link_res = std::os::unix::fs::symlink(&valid_path, &link);
        #[cfg(windows)]
        let link_res = std::os::windows::fs::symlink_file(&valid_path, &link);

        match link_res {
            Ok(()) => {
                assert_eq!(
                    QuestDictionary::load_from_path(&link),
                    Err(VisionError::InvalidDictionary("symlink_rejected"))
                );
            }
            Err(err)
                if err.kind() == std::io::ErrorKind::PermissionDenied
                    || err.raw_os_error() == Some(1314) =>
            {
                assert_eq!(
                    QuestDictionary::load_from_path(dir.path()),
                    Err(VisionError::InvalidDictionary("not_regular_file"))
                );
            }
            Err(err) => panic!("unexpected symlink error: {err}"),
        }
    }

    #[test]
    fn match_bear_header_classifies_all_8_v1_bears_and_never_coerces_other_bears() {
        let dict = QuestDictionary::embedded_default().unwrap();

        let v1_cases = [
            ("B1ack Bear", V1Bear::BlackBear),
            ("M0ther Bear", V1Bear::MotherBear),
            ("Br0wn Bear", V1Bear::BrownBear),
            ("Panda Bear", V1Bear::PandaBear),
            ("Sc1ence Bear", V1Bear::ScienceBear),
            ("P0lar Bear", V1Bear::PolarBear),
            ("Gifted Buck0 Bee", V1Bear::GiftedBuckoBee),
            ("R1ley Bee", V1Bear::GiftedRileyBee),
        ];
        for (raw, expected) in v1_cases {
            let matched = dict.match_bear_header(raw).unwrap();
            assert_eq!(
                matched.bear_id,
                QuestBearId::KnownV1(expected),
                "raw={raw}"
            );
        }

        let other_cases = [
            ("Spirit Bear", "Spirit Bear"),
            ("Onett", "Onett"),
            ("Dapper Bear", "Dapper Bear"),
            ("Robo Bear", "Robo Bear"),
            ("Gummy Bear", "Gummy Bear"),
        ];
        for (raw, expected_name) in other_cases {
            let matched = dict.match_bear_header(raw).unwrap();
            assert_eq!(
                matched.bear_id,
                QuestBearId::Other(expected_name.to_owned()),
                "non-v1 bear must NEVER be coerced into V1Bear: raw={raw}"
            );
        }

        // Empty / whitespace / unrelated text
        assert_eq!(dict.match_bear_header(""), None);
        assert_eq!(dict.match_bear_header("   \t\n  "), None);
        assert_eq!(dict.match_bear_header("Collect 50,000 Pollen"), None);

        // UTF-8 safe normalization for arbitrary other bear names
        assert_eq!(QuestDictionary::normalize_other_bear_name("   "), None);
        assert_eq!(
            QuestDictionary::normalize_other_bear_name("  “Spirit\u{00A0}\u{00A0}Bear:”  "),
            Some("“Spirit Bear”".to_owned())
        );
    }

    #[test]
    fn parse_progress_counts_sanitizes_ocr_digits_handles_utf8_and_prevents_redos_or_overflow() {
        let dict = QuestDictionary::embedded_default().unwrap();

        let p1 = dict
            .parse_progress_counts("Collect 49,999 / 50,000 Pollen from Sunflower Field")
            .unwrap();
        assert_eq!((p1.current, p1.target), (49_999, 50_000));

        let p2 = dict.parse_progress_counts("1O,OOO / 5O,OOO").unwrap();
        assert_eq!((p2.current, p2.target), (10_000, 50_000));

        let p3 = dict.parse_progress_counts("l2 / I5").unwrap();
        assert_eq!((p3.current, p3.target), (12, 15));

        let p4 = dict.parse_progress_counts("S00 / 1,000").unwrap();
        assert_eq!((p4.current, p4.target), (500, 1_000));

        // Edge cases returning None cleanly
        assert_eq!(dict.parse_progress_counts(""), None);
        assert_eq!(dict.parse_progress_counts("No slash here 50,000"), None);
        assert_eq!(dict.parse_progress_counts("0 / 0"), None);
        assert_eq!(
            dict.parse_progress_counts("99999999999999999999999999 / 10"),
            None
        );
        assert_eq!(dict.parse_progress_counts("I / O"), None);
        assert_eq!(dict.parse_progress_counts("SO / OIL"), None);

        // Multi-byte UTF-8 boundary safety (em-dash, flower emoji)
        assert_eq!(
            dict.parse_progress_counts("Collect 1,000 — 2,000 🌸 / 5,000"),
            None
        );
        let p_utf8 = dict
            .parse_progress_counts("Collect 1,000 — 🌸 2,000 / 5,000")
            .unwrap();
        assert_eq!((p_utf8.current, p_utf8.target), (2_000, 5_000));

        // Adversarial ReDoS/quadratic check: 10,000 repeated slash/punctuation chars finish in < 5ms
        let adversarial = "/,".repeat(5_000);
        let start = Instant::now();
        assert_eq!(dict.parse_progress_counts(&adversarial), None);
        assert!(
            start.elapsed().as_millis() < 50,
            "adversarial progress scan took too long: {:?}",
            start.elapsed()
        );
    }

    #[test]
    fn normalize_objective_line_matches_fields_mobs_tokens_markers_and_preserves_unknowns() {
        let dict = QuestDictionary::embedded_default().unwrap();

        // Empty input edge case
        let empty = dict.normalize_objective_line("");
        assert!(empty.unrecognized);
        assert_eq!(empty.progress, None);

        // Noisy field + progress line
        let field_obj = dict
            .normalize_objective_line("Co11ect 5O,OOO / 100,000 P0llen from Sunf1ower Fie1d");
        assert_eq!(field_obj.matched_field.as_deref(), Some("Sunflower Field"));
        assert_eq!(
            field_obj.progress.map(|p| (p.current, p.target)),
            Some((50_000, 100_000))
        );
        assert!(!field_obj.unrecognized);

        // Noisy mob line
        let mob_obj = dict.normalize_objective_line("Defeat 5 Rhino Beeltes 2/5");
        assert_eq!(mob_obj.matched_mob.as_deref(), Some("Rhino Beetle"));
        assert_eq!(mob_obj.progress.map(|p| (p.current, p.target)), Some((2, 5)));
        assert!(!mob_obj.unrecognized);

        // Token family line
        let token_obj = dict.normalize_objective_line("Collect 25 Red Boost Tokens 10/25");
        assert_eq!(token_obj.matched_token.as_deref(), Some("Red Boost"));
        assert!(!token_obj.unrecognized);

        // Completion marker
        let complete_obj = dict.normalize_objective_line("Complete!");
        assert!(complete_obj.has_completion_marker);

        // Quarantine keyword
        let quarantine_obj = dict.normalize_objective_line("Use 1 Royal Jelly");
        assert!(quarantine_obj.has_quarantine_keyword);

        // Unknown future BSS update task preserved losslessly
        let unknown_obj = dict.normalize_objective_line("Harvest 10 Winter Blooms");
        assert!(unknown_obj.unrecognized);
        assert_eq!(unknown_obj.raw_text, "Harvest 10 Winter Blooms");

        // Duplicate line fuzzy helper
        assert!(dict.is_duplicate_line(
            "Collect 50,000 Pollen from Sunflower Field",
            "Collect 50,000 Po11en from Sunf1ower Field"
        ));
        assert!(!dict.is_duplicate_line(
            "Collect 50,000 Pollen from Sunflower Field",
            "Defeat 5 Rhino Beetles"
        ));
    }
}
