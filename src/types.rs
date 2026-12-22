//! Typed models for the [Yomitan Browser API](https://github.com/yomidevs/yomitan-api).
//!
//! Yomitan documents its API with JSON samples, not a schema, and the response
//! shapes mirror Yomitan's internal TypeScript types. These structs follow
//! those shapes with a tolerant attitude: missing fields generally fall back to
//! defaults, unknown fields are ignored, and nullable values are `Option`s.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::json::{Glossary, Lenient};

mod de {
    use serde::{Deserialize, Deserializer};

    /// Accepts either a JSON string or a number and converts it to a string.
    pub fn string_or_number<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<String, D::Error> {
        Ok(match serde_json::Value::deserialize(deserializer)? {
            serde_json::Value::String(value) => value,
            serde_json::Value::Number(value) => value.to_string(),
            _ => String::new(),
        })
    }
}

/// `POST /serverVersion`: the version of the Yomitan native messaging host.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ServerVersion {
    pub version: u32,
}

/// `POST /yomitanVersion`: the version of the Yomitan browser extension.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct YomitanVersion {
    pub version: String,
}

/// A dictionary installed in Yomitan, plus the active profile's options for it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
#[non_exhaustive]
pub struct DictionaryInfo {
    pub title: String,
    pub revision: String,
    pub sequenced: bool,
    pub version: u32,
    pub import_date: Option<i64>,
    pub prefix_wildcards_supported: bool,
    pub counts: DictionaryCounts,
    /// The dictionary's CSS, unscoped. Yomitan applies it only within the
    /// dictionary's own entries.
    pub styles: String,
    pub import_success: Option<bool>,
    pub author: Option<String>,
    pub url: Option<String>,
    pub description: Option<String>,
    pub attribution: Option<String>,
    pub source_language: Option<String>,
    pub target_language: Option<String>,
    pub is_updatable: Option<bool>,
    pub index_url: Option<String>,
    pub download_url: Option<String>,
    pub frequency_mode: Option<String>,
    /// `None` when the dictionary is installed but not listed in the profile yet.
    pub options: Option<DictionaryProfileOptions>,
}

/// Entry counts per dictionary data type.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
#[non_exhaustive]
pub struct DictionaryCounts {
    pub terms: DictionaryCount,
    pub term_meta: DictionaryCount,
    pub kanji: DictionaryCount,
    pub kanji_meta: DictionaryCount,
    pub tag_meta: DictionaryCount,
    pub media: DictionaryCount,
}

/// A single entry count. Only metadata counts are broken down by type.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct DictionaryCount {
    pub total: u64,
    pub freq: u64,
    pub pitch: u64,
    pub ipa: u64,
}

/// The active profile's options for a dictionary.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
#[non_exhaustive]
pub struct DictionaryProfileOptions {
    /// The name Yomitan shows for the dictionary, used as `dictionaryAlias` in lookups.
    pub alias: String,
    pub enabled: bool,
    /// One of `not-collapsible`, `expanded`, `collapsed`, `force-collapsed`, `force-expanded`.
    pub definitions_collapsible: String,
}

/// `POST /termEntries` response for a single term.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
#[non_exhaustive]
pub struct TermEntries {
    pub index: u32,
    pub dictionary_entries: Lenient<TermDictionaryEntry>,
    /// Length of the searched text that Yomitan scanned past.
    pub original_text_length: u64,
}

/// A term entry from one dictionary.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
#[non_exhaustive]
pub struct TermDictionaryEntry {
    #[serde(rename = "type")]
    pub kind: String,
    pub is_primary: bool,
    /// The text processors (e.g. kana conversion) that could have led to this entry.
    pub text_processor_rule_chain_candidates: Vec<Vec<String>>,
    pub inflection_rule_chain_candidates: Vec<InflectionRuleChainCandidate>,
    pub score: f64,
    pub frequency_order: f64,
    pub dictionary_index: i64,
    pub dictionary_alias: String,
    pub source_term_exact_match_count: u64,
    pub match_primary_reading: bool,
    pub max_original_text_length: u64,
    pub headwords: Vec<TermHeadword>,
    pub definitions: Vec<TermDefinition>,
    pub pronunciations: Vec<TermPronunciationGroup>,
    pub frequencies: Vec<TermFrequency>,
}

/// A deinflection trace: the rules that turned the matched text into this entry.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
#[non_exhaustive]
pub struct InflectionRuleChainCandidate {
    pub source: String,
    pub inflection_rules: Vec<InflectionRule>,
}

/// A single deinflection rule.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct InflectionRule {
    pub name: String,
    pub description: String,
}

/// One headword (spelling/reading pair) of a term entry.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
#[non_exhaustive]
pub struct TermHeadword {
    pub index: u32,
    pub headword_index: Option<u32>,
    pub term: String,
    pub reading: String,
    pub sources: Vec<TermSource>,
    pub tags: Vec<Tag>,
    pub word_classes: Vec<String>,
}

/// How the searched text matched a headword.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
#[non_exhaustive]
pub struct TermSource {
    pub original_text: String,
    pub transformed_text: String,
    pub deinflected_text: String,
    pub match_type: String,
    pub match_source: String,
    pub is_primary: bool,
}

/// A dictionary tag, e.g. `v5` or `priority form`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
#[non_exhaustive]
pub struct Tag {
    pub name: String,
    pub category: String,
    pub order: f64,
    pub score: f64,
    pub content: Vec<String>,
    pub dictionaries: Vec<String>,
    pub redundant: bool,
}

/// One definition of a term entry.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
#[non_exhaustive]
pub struct TermDefinition {
    pub index: u64,
    /// Indices into the entry's `headwords` this definition applies to.
    pub headword_indices: Vec<u64>,
    pub dictionary: String,
    pub dictionary_index: i64,
    pub dictionary_alias: String,
    pub id: u64,
    pub score: f64,
    pub frequency_order: f64,
    pub sequences: Vec<i64>,
    pub is_primary: bool,
    pub tags: Vec<Tag>,
    /// The glossary, as unparsed structured content.
    pub entries: Glossary,
}

/// A frequency value with its dictionary metadata.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
#[non_exhaustive]
pub struct TermFrequency {
    pub index: u64,
    pub headword_index: u64,
    pub dictionary: String,
    pub dictionary_index: i64,
    pub dictionary_alias: String,
    pub has_reading: bool,
    /// `None` for dictionaries that do not declare a frequency mode.
    pub frequency_mode: Option<String>,
    pub frequency: Option<f64>,
    pub display_value: Option<String>,
    pub display_value_parsed: bool,
}

/// The pitch accents and IPA transcriptions of a term entry from one dictionary.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
#[non_exhaustive]
pub struct TermPronunciationGroup {
    pub index: u64,
    pub headword_index: u64,
    pub dictionary: String,
    pub dictionary_index: i64,
    pub dictionary_alias: String,
    pub pronunciations: Vec<Pronunciation>,
}

/// A pitch accent is either a downstep position or an `L`/`H` mora pattern.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PitchPosition {
    Downstep(i32),
    Pattern(String),
}

/// A single pronunciation of a term entry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase"
)]
#[non_exhaustive]
pub enum Pronunciation {
    #[non_exhaustive]
    PitchAccent {
        positions: PitchPosition,
        #[serde(default)]
        nasal_positions: Vec<i32>,
        #[serde(default)]
        devoice_positions: Vec<i32>,
        #[serde(default)]
        tags: Vec<Tag>,
    },
    #[non_exhaustive]
    PhoneticTranscription {
        #[serde(default)]
        ipa: String,
        #[serde(default)]
        tags: Vec<Tag>,
    },
    /// A pronunciation type this crate does not model yet. Its data is not kept.
    #[serde(other)]
    Other,
}

/// A kanji entry from one dictionary.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
#[non_exhaustive]
pub struct KanjiEntry {
    #[serde(rename = "type")]
    pub kind: String,
    pub character: String,
    pub dictionary: String,
    pub dictionary_index: i64,
    pub dictionary_alias: String,
    pub onyomi: Vec<String>,
    pub kunyomi: Vec<String>,
    pub tags: Vec<Tag>,
    /// Stats grouped by type; keys include `index`, `class`, `misc` and `code`.
    pub stats: HashMap<String, Vec<KanjiStat>>,
    pub definitions: Vec<String>,
    pub frequencies: Vec<KanjiFrequency>,
}

/// A single kanji statistic, e.g. a school grade or newspaper ranking.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
#[non_exhaustive]
pub struct KanjiStat {
    pub name: String,
    pub category: String,
    pub content: String,
    pub order: f64,
    pub score: f64,
    pub dictionary: String,
    #[serde(deserialize_with = "de::string_or_number")]
    pub value: String,
}

/// A kanji frequency value with its dictionary metadata.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
#[non_exhaustive]
pub struct KanjiFrequency {
    pub index: u64,
    pub dictionary: String,
    pub dictionary_index: i64,
    pub dictionary_alias: String,
    pub character: String,
    pub frequency: f64,
    pub display_value: Option<String>,
    pub display_value_parsed: bool,
    /// `None` for dictionaries that do not declare a frequency mode.
    pub frequency_mode: Option<String>,
}

/// `POST /tokenize` result for a single input text.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
#[non_exhaustive]
pub struct TokenizedText {
    pub id: String,
    pub source: String,
    pub dictionary: Option<String>,
    pub index: u32,
    /// Parsed segments; each inner array is the ja reading representations of one segment.
    pub content: Vec<Vec<TokenSegment>>,
}

/// A parsed text segment.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
#[non_exhaustive]
pub struct TokenSegment {
    pub text: String,
    pub reading: String,
    /// Only set by the `mecab` parser.
    pub lemma: Option<String>,
    /// Only set by the `mecab` parser.
    pub lemma_reading: Option<String>,
    /// Present on the first segment of a parsed entry when dictionaries match.
    pub headwords: Vec<Vec<TokenHeadword>>,
}

/// A filtered headword summary attached to a token segment.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
#[non_exhaustive]
pub struct TokenHeadword {
    pub term: String,
    pub reading: String,
    pub sources: Vec<TermSource>,
    pub frequencies: Vec<TermFrequency>,
    pub pronunciations: Vec<TermPronunciationGroup>,
}

/// `POST /displayOptions`: the popup display settings of the active profile.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct DisplayOptions {
    pub general: GeneralDisplayOptions,
    pub scanning: ScanningDisplayOptions,
}

/// General display settings.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
#[non_exhaustive]
pub struct GeneralDisplayOptions {
    pub language: String,
    pub result_output_mode: String,
    pub glossary_layout_mode: String,
    pub compact_tags: bool,
    pub average_frequency: bool,
    pub frequency_display_mode: String,
    pub term_display_mode: String,
    pub show_pitch_accent_downstep_notation: bool,
    pub show_pitch_accent_position_notation: bool,
    pub show_pitch_accent_graph: bool,
    pub popup_display_mode: String,
    pub popup_theme: String,
    pub popup_outer_theme: String,
    pub font_family: String,
    pub font_size: f64,
    /// Documented as `"1.5"` in some response samples and `1.5` in others.
    #[serde(deserialize_with = "de::string_or_number")]
    pub line_height: String,
    pub popup_scaling_factor: f64,
    pub custom_popup_css: String,
    pub custom_popup_outer_css: String,
    pub popup_current_indicator_mode: String,
    pub popup_action_bar_visibility: String,
    pub popup_action_bar_location: String,
}

/// Scanning display settings.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
#[non_exhaustive]
pub struct ScanningDisplayOptions {
    pub enable_search_tags: bool,
}

/// One configured Anki card format.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
#[non_exhaustive]
pub struct AnkiCardFormat {
    pub name: String,
    pub icon: Option<String>,
    pub deck: String,
    pub model: String,
    pub fields: HashMap<String, AnkiField>,
    #[serde(rename = "type")]
    pub kind: String,
}

/// An Anki field with its field template.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
#[non_exhaustive]
pub struct AnkiField {
    pub value: String,
    pub overwrite_mode: String,
}

/// Which kind of dictionary entry to look up.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EntryType {
    #[default]
    Term,
    Kanji,
}

/// Request body of `POST /ankiFields`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AnkiFieldsRequest {
    pub text: String,
    #[serde(rename = "type")]
    pub kind: EntryType,
    /// Marker names without braces, e.g. `["expression", "glossary"]`.
    pub markers: Vec<String>,
    /// How many entries to render. 0 renders all of them.
    pub max_entries: u32,
    pub include_media: bool,
}

/// Response of `POST /ankiFields`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
#[non_exhaustive]
pub struct AnkiFields {
    /// Rendered fields per entry from all dictionaries.
    pub fields: Vec<HashMap<String, String>>,
    pub dictionary_media: Vec<DictionaryMedia>,
    pub audio_media: Vec<AudioMedia>,
}

/// A dictionary media file requested from `POST /dictionaryMedia`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct MediaTarget {
    pub dictionary: String,
    pub path: String,
}

/// A dictionary media file returned by `POST /dictionaryMedia` or `/ankiFields`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
#[non_exhaustive]
pub struct DictionaryMedia {
    pub content: String,
    pub dictionary: String,
    pub path: String,
    pub media_type: String,
    pub width: u32,
    pub height: u32,
    /// Set in `/ankiFields` responses.
    pub anki_filename: Option<String>,
}

impl DictionaryMedia {
    /// Decodes the base64 `content` into bytes.
    pub fn bytes(&self) -> Result<Vec<u8>, base64::DecodeError> {
        use base64::Engine as _;

        base64::engine::general_purpose::STANDARD.decode(&self.content)
    }
}

/// An audio file returned by `POST /ankiFields`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
#[non_exhaustive]
pub struct AudioMedia {
    pub term: String,
    pub reading: String,
    pub media_type: String,
    pub content: String,
    pub anki_filename: String,
}
