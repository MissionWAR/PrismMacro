//! Declarative canonical BSS quest vocabulary dictionary (`D-16`), fuzzy `strsim` matching,
//! and ReDoS-free UTF-8-safe numeric progress sanitization (`D-08`, `T-02-08`, `T-02-09`).

use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{ErrorKind, Read};
use std::path::Path;

use serde::{Deserialize, Serialize};
use strsim::normalized_damerau_levenshtein;

use crate::VisionError;

/// Current supported schema version for `data/dictionaries/bss_quests.toml`.
pub const DICTIONARY_SCHEMA_VERSION: u32 = 1;

/// Hard upper bound (`256 KiB`) for any runtime TOML quest dictionary file (`T-02-08`).
pub const MAX_DICTIONARY_TOML_BYTES: u64 = 256 * 1024;

/// Hard character-count cap on a single numeric OCR token (`T-02-09`).
pub const MAX_NUMERIC_TOKEN_CHARS: usize = 32;

const MAX_WORDS_PER_LINE: usize = 64;
const EMBEDDED_QUEST_DICTIONARY_TOML: &str =
    include_str!("../../../../data/dictionaries/bss_quests.toml");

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NumericCharKind {
    Digit(char),
    Lookalike(char),
    Separator,
    Invalid,
}

fn is_valid_threshold(value: f64) -> bool {
    value.is_finite() && (0.0..=1.0).contains(&value)
}

fn is_edge_decoration(ch: char) -> bool {
    matches!(
        ch,
        '•' | '·' | '▪' | '▸' | '>' | '|' | '[' | ']' | '-' | '*'
    )
}

fn trim_word_punctuation(word: &str) -> &str {
    word.trim_matches(|ch: char| {
        matches!(
            ch,
            '.' | ',' | ':' | ';' | '!' | '?' | '(' | ')' | '[' | ']' | '{' | '}' | '"' | '\''
        )
    })
}

fn tokenized_lower_words(text: &str) -> Vec<String> {
    text.split_whitespace()
        .take(MAX_WORDS_PER_LINE)
        .map(trim_word_punctuation)
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect()
}

fn single_char_list_valid(items: &[String]) -> bool {
    items.iter().all(|s| s.chars().count() == 1)
}

fn contains_char(list: &[String], ch: char) -> bool {
    list.iter()
        .any(|s| s.starts_with(ch) && s.chars().count() == 1)
}

impl QuestDictionary {
    /// Parses and validates the embedded default `data/dictionaries/bss_quests.toml`.
    pub fn embedded_default() -> Result<Self, VisionError> {
        Self::from_toml_str(EMBEDDED_QUEST_DICTIONARY_TOML)
    }

    /// Parses and validates a UTF-8 TOML dictionary string within [`MAX_DICTIONARY_TOML_BYTES`].
    pub fn from_toml_str(raw: &str) -> Result<Self, VisionError> {
        if raw.len() as u64 > MAX_DICTIONARY_TOML_BYTES {
            return Err(VisionError::InvalidDictionary("file_too_large"));
        }

        let dict: Self =
            toml::from_str(raw).map_err(|_| VisionError::InvalidDictionary("toml_parse"))?;
        dict.validate()?;
        Ok(dict)
    }

    /// Loads a runtime override dictionary from disk with symlink rejection and bounded read (`T-02-08`).
    pub fn load_from_path(path: &Path) -> Result<Self, VisionError> {
        let meta = fs::symlink_metadata(path).map_err(|err| {
            if err.kind() == ErrorKind::NotFound {
                VisionError::InvalidDictionary("not_found")
            } else {
                VisionError::InvalidDictionary("metadata_failed")
            }
        })?;

        if meta.file_type().is_symlink() {
            return Err(VisionError::InvalidDictionary("symlink_rejected"));
        }
        if !meta.is_file() {
            return Err(VisionError::InvalidDictionary("not_regular_file"));
        }
        if meta.len() > MAX_DICTIONARY_TOML_BYTES {
            return Err(VisionError::InvalidDictionary("file_too_large"));
        }

        let file =
            File::open(path).map_err(|_| VisionError::InvalidDictionary("read_failed"))?;
        let mut bytes = Vec::new();
        file.take(MAX_DICTIONARY_TOML_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| VisionError::InvalidDictionary("read_failed"))?;

        if bytes.len() as u64 > MAX_DICTIONARY_TOML_BYTES {
            return Err(VisionError::InvalidDictionary("file_too_large"));
        }

        let raw =
            String::from_utf8(bytes).map_err(|_| VisionError::InvalidDictionary("invalid_utf8"))?;
        Self::from_toml_str(&raw)
    }

    /// Validates dictionary schema version, unique IDs, thresholds, and substitution entries.
    pub fn validate(&self) -> Result<(), VisionError> {
        if self.schema_version != DICTIONARY_SCHEMA_VERSION {
            return Err(VisionError::InvalidDictionary(
                "unsupported_schema_version",
            ));
        }

        if self.v1_bears.len() != 8 {
            return Err(VisionError::InvalidDictionary("invalid_v1_bears"));
        }
        let mut seen_v1 = HashSet::with_capacity(8);
        for entry in &self.v1_bears {
            let Some(bear) = V1Bear::from_id(&entry.id) else {
                return Err(VisionError::InvalidDictionary("invalid_v1_bears"));
            };
            if !seen_v1.insert(bear)
                || entry.canonical.trim().is_empty()
                || entry.aliases.is_empty()
                || entry.aliases.iter().any(|a| a.trim().is_empty())
            {
                return Err(VisionError::InvalidDictionary("invalid_v1_bears"));
            }
        }

        if self.fields.len() != 17 {
            return Err(VisionError::InvalidDictionary("invalid_fields"));
        }
        let mut seen_fields = HashSet::with_capacity(17);
        for field in &self.fields {
            if field.id.trim().is_empty()
                || !seen_fields.insert(field.id.as_str())
                || field.canonical.trim().is_empty()
                || field.aliases.is_empty()
                || field.aliases.iter().any(|a| a.trim().is_empty())
            {
                return Err(VisionError::InvalidDictionary("invalid_fields"));
            }
        }

        if self.known_other_bears.is_empty()
            || self.mobs.is_empty()
            || self.token_families.is_empty()
            || self.pollen_colors.is_empty()
        {
            return Err(VisionError::InvalidDictionary("invalid_entries"));
        }

        for list in [&self.known_other_bears, &self.token_families, &self.pollen_colors] {
            let mut seen = HashSet::with_capacity(list.len());
            for entry in list {
                if entry.id.trim().is_empty()
                    || !seen.insert(entry.id.as_str())
                    || entry.canonical.trim().is_empty()
                    || entry.aliases.is_empty()
                    || entry.aliases.iter().any(|a| a.trim().is_empty())
                {
                    return Err(VisionError::InvalidDictionary("invalid_entries"));
                }
            }
        }

        let mut seen_mobs = HashSet::with_capacity(self.mobs.len());
        for mob in &self.mobs {
            if mob.id.trim().is_empty()
                || !seen_mobs.insert(mob.id.as_str())
                || mob.canonical.trim().is_empty()
                || mob.plural.trim().is_empty()
                || mob.aliases.is_empty()
                || mob.aliases.iter().any(|a| a.trim().is_empty())
            {
                return Err(VisionError::InvalidDictionary("invalid_entries"));
            }
        }

        if self.keywords.completion_markers.is_empty()
            || self.keywords.quarantine_keywords.is_empty()
        {
            return Err(VisionError::InvalidDictionary("invalid_keywords"));
        }

        let t = &self.fuzzy_thresholds;
        if !(is_valid_threshold(t.bear_min_similarity)
            && is_valid_threshold(t.field_min_similarity)
            && is_valid_threshold(t.mob_min_similarity)
            && is_valid_threshold(t.token_min_similarity)
            && is_valid_threshold(t.line_dedup_min_similarity))
        {
            return Err(VisionError::InvalidDictionary("invalid_thresholds"));
        }

        let s = &self.ocr_numeric_substitutions;
        if !(single_char_list_valid(&s.zero_chars)
            && single_char_list_valid(&s.one_chars)
            && single_char_list_valid(&s.five_chars)
            && single_char_list_valid(&s.strip_separators))
        {
            return Err(VisionError::InvalidDictionary(
                "invalid_numeric_substitutions",
            ));
        }

        Ok(())
    }

    /// Performs UTF-8 scalar-safe whitespace collapsing and edge decoration cleanup (`VISN-03`).
    pub fn clean_ocr_text(raw: &str) -> String {
        let mut collapsed = String::with_capacity(raw.len());
        let mut pending_space = false;

        for ch in raw.chars() {
            if ch.is_control() && !ch.is_whitespace() {
                continue;
            }
            if ch.is_whitespace() {
                if !collapsed.is_empty() {
                    pending_space = true;
                }
            } else {
                if pending_space {
                    collapsed.push(' ');
                    pending_space = false;
                }
                collapsed.push(ch);
            }
        }

        collapsed
            .trim_matches(|ch: char| ch.is_whitespace() || is_edge_decoration(ch))
            .trim()
            .to_owned()
    }

    /// Normalizes a non-v1 bear header string safely, returning `None` for empty/blank text.
    pub fn normalize_other_bear_name(raw: &str) -> Option<String> {
        let cleaned = Self::clean_ocr_text(raw);
        let without_colons: String = cleaned.chars().filter(|&ch| ch != ':').collect();
        let final_clean = Self::clean_ocr_text(&without_colons);
        if final_clean.is_empty() {
            None
        } else {
            Some(final_clean)
        }
    }

    /// Classifies a quest header into `KnownV1(V1Bear)` or `Other(canonical)` without coercing non-v1 bears.
    pub fn match_bear_header(&self, raw: &str) -> Option<BearMatch> {
        let cleaned = Self::clean_ocr_text(raw);
        let query = cleaned
            .trim_matches(|ch: char| {
                ch.is_whitespace()
                    || matches!(
                        ch,
                        ':' | '.' | '!' | '-' | '—' | '–' | '\'' | '"' | '“' | '”'
                    )
            })
            .to_lowercase();
        if query.is_empty() {
            return None;
        }

        let min_sim = self.fuzzy_thresholds.bear_min_similarity;

        let mut best_v1: Option<(V1Bear, &str, f64)> = None;
        for entry in &self.v1_bears {
            let Some(bear) = V1Bear::from_id(&entry.id) else {
                continue;
            };
            let mut best_for_entry =
                normalized_damerau_levenshtein(&query, &entry.canonical.to_lowercase());
            for alias in &entry.aliases {
                let sim = normalized_damerau_levenshtein(&query, &alias.to_lowercase());
                if sim > best_for_entry {
                    best_for_entry = sim;
                }
            }
            if best_for_entry >= min_sim
                && best_v1.is_none_or(|(_, _, prev)| best_for_entry > prev)
            {
                best_v1 = Some((bear, entry.canonical.as_str(), best_for_entry));
            }
        }

        let mut best_other: Option<(&str, f64)> = None;
        for entry in &self.known_other_bears {
            let mut best_for_entry =
                normalized_damerau_levenshtein(&query, &entry.canonical.to_lowercase());
            for alias in &entry.aliases {
                let sim = normalized_damerau_levenshtein(&query, &alias.to_lowercase());
                if sim > best_for_entry {
                    best_for_entry = sim;
                }
            }
            if best_for_entry >= min_sim
                && best_other.is_none_or(|(_, prev)| best_for_entry > prev)
            {
                best_other = Some((entry.canonical.as_str(), best_for_entry));
            }
        }

        match (best_v1, best_other) {
            (Some((v1_bear, v1_name, v1_sim)), Some((other_name, other_sim))) => {
                // Ties break toward Other so non-core bears are never coerced into V1Bear (D-15).
                if other_sim >= v1_sim {
                    Some(BearMatch {
                        bear_id: QuestBearId::Other(other_name.to_owned()),
                        canonical_name: other_name.to_owned(),
                        similarity: other_sim,
                    })
                } else {
                    Some(BearMatch {
                        bear_id: QuestBearId::KnownV1(v1_bear),
                        canonical_name: v1_name.to_owned(),
                        similarity: v1_sim,
                    })
                }
            }
            (Some((v1_bear, v1_name, v1_sim)), None) => Some(BearMatch {
                bear_id: QuestBearId::KnownV1(v1_bear),
                canonical_name: v1_name.to_owned(),
                similarity: v1_sim,
            }),
            (None, Some((other_name, other_sim))) => Some(BearMatch {
                bear_id: QuestBearId::Other(other_name.to_owned()),
                canonical_name: other_name.to_owned(),
                similarity: other_sim,
            }),
            (None, None) => None,
        }
    }

    fn best_window_match<'a, I>(
        text: &str,
        min_similarity: f64,
        candidates: I,
    ) -> Option<DictionaryMatch>
    where
        I: Iterator<Item = (&'a str, &'a str, Vec<&'a str>)>,
    {
        let words = tokenized_lower_words(text);
        if words.is_empty() {
            return None;
        }

        let mut windows: Vec<(String, usize)> = Vec::new();
        for start in 0..words.len() {
            let max_len = (words.len() - start).min(4);
            let mut phrase = String::new();
            for len in 1..=max_len {
                if len > 1 {
                    phrase.push(' ');
                }
                phrase.push_str(&words[start + len - 1]);
                windows.push((phrase.clone(), len));
            }
        }

        let mut best: Option<(DictionaryMatch, usize, usize)> = None;
        for (id, canonical, aliases) in candidates {
            for alias in aliases {
                let alias_lower = alias.to_lowercase();
                for (window, word_count) in &windows {
                    let sim = normalized_damerau_levenshtein(window, &alias_lower);
                    if sim < min_similarity {
                        continue;
                    }
                    let canon_len = canonical.len();
                    let replace = match &best {
                        None => true,
                        Some((prev, prev_words, prev_canon_len)) => {
                            sim > prev.similarity + 0.02
                                || ((sim - prev.similarity).abs() <= 0.02
                                    && (*word_count, canon_len) > (*prev_words, *prev_canon_len))
                        }
                    };
                    if replace {
                        best = Some((
                            DictionaryMatch {
                                id: id.to_owned(),
                                canonical: canonical.to_owned(),
                                similarity: sim,
                            },
                            *word_count,
                            canon_len,
                        ));
                    }
                }
            }
        }

        best.map(|(m, _, _)| m)
    }

    /// Fuzzy-matches a canonical BSS field inside `text`.
    pub fn match_field(&self, text: &str) -> Option<DictionaryMatch> {
        let candidates = self.fields.iter().map(|f| {
            let mut names: Vec<&str> = Vec::with_capacity(f.aliases.len() + 1);
            names.push(f.canonical.as_str());
            names.extend(f.aliases.iter().map(String::as_str));
            (f.id.as_str(), f.canonical.as_str(), names)
        });
        Self::best_window_match(text, self.fuzzy_thresholds.field_min_similarity, candidates)
    }

    /// Fuzzy-matches a canonical BSS mob inside `text`.
    pub fn match_mob(&self, text: &str) -> Option<DictionaryMatch> {
        let candidates = self.mobs.iter().map(|m| {
            let mut names: Vec<&str> = Vec::with_capacity(m.aliases.len() + 2);
            names.push(m.canonical.as_str());
            names.push(m.plural.as_str());
            names.extend(m.aliases.iter().map(String::as_str));
            (m.id.as_str(), m.canonical.as_str(), names)
        });
        Self::best_window_match(text, self.fuzzy_thresholds.mob_min_similarity, candidates)
    }

    /// Fuzzy-matches a canonical BSS ability/reward token family inside `text`.
    pub fn match_token_family(&self, text: &str) -> Option<DictionaryMatch> {
        let candidates = self.token_families.iter().map(|t| {
            let mut names: Vec<&str> = Vec::with_capacity(t.aliases.len() + 1);
            names.push(t.canonical.as_str());
            names.extend(t.aliases.iter().map(String::as_str));
            (t.id.as_str(), t.canonical.as_str(), names)
        });
        Self::best_window_match(text, self.fuzzy_thresholds.token_min_similarity, candidates)
    }

    /// Fuzzy-matches a canonical BSS pollen color inside `text`.
    pub fn match_pollen_color(&self, text: &str) -> Option<DictionaryMatch> {
        let candidates = self.pollen_colors.iter().map(|c| {
            let mut names: Vec<&str> = Vec::with_capacity(c.aliases.len() + 1);
            names.push(c.canonical.as_str());
            names.extend(c.aliases.iter().map(String::as_str));
            (c.id.as_str(), c.canonical.as_str(), names)
        });
        Self::best_window_match(text, self.fuzzy_thresholds.token_min_similarity, candidates)
    }

    fn contains_keyword_from_list(text: &str, list: &[String], min_sim: f64) -> bool {
        let words = tokenized_lower_words(text);
        if words.is_empty() {
            return false;
        }

        for kw in list {
            let kw_words: Vec<String> = tokenized_lower_words(kw);
            if kw_words.is_empty() || kw_words.len() > words.len() {
                continue;
            }
            let kw_joined = kw_words.join(" ");
            let window_len = kw_words.len();
            for start in 0..=(words.len() - window_len) {
                let candidate = words[start..start + window_len].join(" ");
                if normalized_damerau_levenshtein(&candidate, &kw_joined) >= min_sim {
                    return true;
                }
            }
        }
        false
    }

    /// Returns `true` if `text` contains a configured quest completion marker (e.g., `"Complete!"`).
    pub fn is_completion_marker(&self, text: &str) -> bool {
        Self::contains_keyword_from_list(text, &self.keywords.completion_markers, 0.88)
    }

    /// Returns `true` if `text` contains a configured quarantine keyword (e.g., `"Royal Jelly"`).
    pub fn contains_quarantine_keyword(&self, text: &str) -> bool {
        Self::contains_keyword_from_list(text, &self.keywords.quarantine_keywords, 0.90)
    }

    /// Returns `true` if two cleaned OCR lines are fuzzy duplicates (`>= line_dedup_min_similarity`).
    pub fn is_duplicate_line(&self, a: &str, b: &str) -> bool {
        let na = Self::clean_ocr_text(a).to_lowercase();
        let nb = Self::clean_ocr_text(b).to_lowercase();
        if na.is_empty() && nb.is_empty() {
            return true;
        }
        if na.is_empty() || nb.is_empty() {
            return false;
        }
        normalized_damerau_levenshtein(&na, &nb) >= self.fuzzy_thresholds.line_dedup_min_similarity
    }

    fn classify_numeric_char(&self, ch: char) -> NumericCharKind {
        if ch.is_ascii_digit() {
            NumericCharKind::Digit(ch)
        } else if contains_char(&self.ocr_numeric_substitutions.zero_chars, ch) {
            NumericCharKind::Lookalike('0')
        } else if contains_char(&self.ocr_numeric_substitutions.one_chars, ch) {
            NumericCharKind::Lookalike('1')
        } else if contains_char(&self.ocr_numeric_substitutions.five_chars, ch) {
            NumericCharKind::Lookalike('5')
        } else if contains_char(&self.ocr_numeric_substitutions.strip_separators, ch) {
            NumericCharKind::Separator
        } else {
            NumericCharKind::Invalid
        }
    }

    fn is_non_ws_numeric_candidate(&self, ch: char) -> bool {
        if ch.is_whitespace() {
            return false;
        }
        !matches!(self.classify_numeric_char(ch), NumericCharKind::Invalid)
    }

    fn parse_numeric_token_inner(&self, token: &str) -> Option<(u64, bool, usize)> {
        let trimmed = token.trim().trim_matches(|ch: char| {
            matches!(ch, '(' | ')' | '[' | ']')
        });
        if trimmed.is_empty() || trimmed.chars().count() > MAX_NUMERIC_TOKEN_CHARS {
            return None;
        }

        let mut value = 0u64;
        let mut digit_count = 0usize;
        let mut has_ascii_digit = false;
        for ch in trimmed.chars() {
            match self.classify_numeric_char(ch) {
                NumericCharKind::Digit(d) => {
                    has_ascii_digit = true;
                    value = value
                        .checked_mul(10)?
                        .checked_add(u64::from((d as u8).saturating_sub(b'0')))?;
                    digit_count += 1;
                }
                NumericCharKind::Lookalike(d) => {
                    value = value
                        .checked_mul(10)?
                        .checked_add(u64::from((d as u8).saturating_sub(b'0')))?;
                    digit_count += 1;
                }
                NumericCharKind::Separator => {}
                NumericCharKind::Invalid => return None,
            }
        }

        if digit_count == 0 {
            return None;
        }

        Some((value, has_ascii_digit, digit_count))
    }

    /// Sanitizes an OCR numeric token (`0/O/o/D`, `1/I/l/|`, `5/S/s`, `,`/`.`) without overflow panics.
    pub fn sanitize_numeric_token(&self, token: &str) -> Option<u64> {
        let (value, has_ascii_digit, _) = self.parse_numeric_token_inner(token)?;
        if has_ascii_digit {
            Some(value)
        } else {
            None
        }
    }

    /// Extracts the rightmost valid `<current> / <target>` progress span in linear `O(N)` time (`T-02-09`).
    pub fn parse_progress_counts(&self, line: &str) -> Option<ProgressCounts> {
        // Every valid `<current> / <target>` pair requires at least one ASCII digit (`0..=9`).
        if line.is_empty() || !line.bytes().any(|b| b.is_ascii_digit()) {
            return None;
        }

        let slash_positions: Vec<usize> = line
            .char_indices()
            .filter_map(|(idx, ch)| (ch == '/').then_some(idx))
            .collect();

        for &slash_idx in slash_positions.iter().rev() {
            // Walk backward across optional spaces (at most 2) to find left token end.
            let prefix = &line[..slash_idx];
            let mut left_end = slash_idx;
            let mut ws_skipped = 0usize;
            for (idx, ch) in prefix.char_indices().rev() {
                if ch.is_whitespace() && ws_skipped < 2 {
                    left_end = idx;
                    ws_skipped += 1;
                } else {
                    break;
                }
            }

            // Walk backward over bounded non-whitespace numeric candidate characters.
            let mut span_start = left_end;
            let mut chars_walked = 0usize;
            for (idx, ch) in line[..left_end].char_indices().rev() {
                if chars_walked >= MAX_NUMERIC_TOKEN_CHARS + 2 {
                    break;
                }
                if self.is_non_ws_numeric_candidate(ch) || matches!(ch, '(' | '[') {
                    span_start = idx;
                    chars_walked += 1;
                    if matches!(ch, '(' | '[') {
                        break;
                    }
                } else {
                    break;
                }
            }

            // Walk forward across optional spaces (at most 2) after '/' to find right token start.
            let after_slash = slash_idx + '/'.len_utf8();
            let suffix = &line[after_slash..];
            let mut right_start = after_slash;
            let mut ws_after = 0usize;
            for (rel_idx, ch) in suffix.char_indices() {
                if ch.is_whitespace() && ws_after < 2 {
                    right_start = after_slash + rel_idx + ch.len_utf8();
                    ws_after += 1;
                } else {
                    break;
                }
            }

            // Walk forward over bounded non-whitespace numeric candidate characters.
            let mut span_end = right_start;
            let mut right_walked = 0usize;
            for (rel_idx, ch) in line[right_start..].char_indices() {
                if right_walked >= MAX_NUMERIC_TOKEN_CHARS + 2 {
                    break;
                }
                if self.is_non_ws_numeric_candidate(ch) || matches!(ch, ')' | ']') {
                    span_end = right_start + rel_idx + ch.len_utf8();
                    right_walked += 1;
                    if matches!(ch, ')' | ']') {
                        break;
                    }
                } else {
                    break;
                }
            }

            if span_start >= left_end || right_start >= span_end {
                continue;
            }

            let left_tok = &line[span_start..left_end];
            let right_tok = &line[right_start..span_end];

            let (Some((current, left_has_digit, left_digits)), Some((target, right_has_digit, right_digits))) = (
                self.parse_numeric_token_inner(left_tok),
                self.parse_numeric_token_inner(right_tok),
            ) else {
                continue;
            };

            if target == 0 {
                continue;
            }
            if !left_has_digit && !right_has_digit {
                continue;
            }
            if (!left_has_digit && left_digits != 1) || (!right_has_digit && right_digits != 1) {
                continue;
            }

            return Some(ProgressCounts {
                current,
                target,
                span_start,
                span_end,
            });
        }

        None
    }

    /// Losslessly normalizes an OCR objective line into structured domain matches and progress counts.
    pub fn normalize_objective_line(&self, raw: &str) -> NormalizedObjective {
        let cleaned = Self::clean_ocr_text(raw);
        if cleaned.is_empty() {
            return NormalizedObjective {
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
            };
        }

        let progress = self.parse_progress_counts(&cleaned);
        let desc_source = if let Some(p) = progress {
            let mut stripped = String::with_capacity(cleaned.len());
            if let Some(before) = cleaned.get(..p.span_start) {
                stripped.push_str(before);
            }
            stripped.push(' ');
            if let Some(after) = cleaned.get(p.span_end..) {
                stripped.push_str(after);
            }
            let cleaned_desc = Self::clean_ocr_text(&stripped);
            if cleaned_desc.is_empty() {
                cleaned.clone()
            } else {
                cleaned_desc
            }
        } else {
            cleaned.clone()
        };

        let field_match = self.match_field(&desc_source);
        let mob_match = self.match_mob(&desc_source);
        let token_match = self.match_token_family(&desc_source);
        let pollen_match = self.match_pollen_color(&desc_source);

        let has_completion_marker = self.is_completion_marker(&cleaned);
        let has_quarantine_keyword = self.contains_quarantine_keyword(&cleaned);
        let matches_treat_goo_booster =
            Self::contains_keyword_from_list(&cleaned, &self.keywords.treat_keywords, 0.90)
                || Self::contains_keyword_from_list(&cleaned, &self.keywords.goo_keywords, 0.90)
                || Self::contains_keyword_from_list(
                    &cleaned,
                    &self.keywords.booster_keywords,
                    0.90,
                );

        let mut sims = Vec::with_capacity(4);
        if let Some(m) = &field_match {
            sims.push(m.similarity);
        }
        if let Some(m) = &mob_match {
            sims.push(m.similarity);
        }
        if let Some(m) = &token_match {
            sims.push(m.similarity);
        }
        if let Some(m) = &pollen_match {
            sims.push(m.similarity);
        }

        let unrecognized = field_match.is_none()
            && mob_match.is_none()
            && token_match.is_none()
            && pollen_match.is_none()
            && !has_completion_marker
            && !has_quarantine_keyword
            && !matches_treat_goo_booster;

        let confidence = if !sims.is_empty() {
            let mean = sims.iter().sum::<f64>() / (sims.len() as f64);
            (mean as f32).clamp(0.0, 1.0)
        } else if has_completion_marker || has_quarantine_keyword || matches_treat_goo_booster {
            0.95
        } else {
            0.25
        };

        NormalizedObjective {
            raw_text: raw.to_owned(),
            normalized_description: desc_source,
            progress,
            matched_field: field_match.map(|m| m.canonical),
            matched_mob: mob_match.map(|m| m.canonical),
            matched_token: token_match.map(|m| m.canonical),
            matched_pollen_color: pollen_match.map(|m| m.canonical),
            has_completion_marker,
            has_quarantine_keyword,
            unrecognized,
            confidence,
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
