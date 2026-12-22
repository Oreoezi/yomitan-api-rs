use serde_json::json;
use yomitan_api::*;

#[test]
fn server_version() {
    let version: ServerVersion = serde_json::from_value(json!({ "version": 1 })).unwrap();
    assert_eq!(version.version, 1);
}

#[test]
fn dictionary_info() {
    let dictionaries: Vec<DictionaryInfo> = serde_json::from_value(json!([
        {
            "title": "Jitendex.org [2026-10-03]",
            "revision": "2026.10.03.0",
            "sequenced": true,
            "version": 3,
            "importDate": 1794740076720_i64,
            "prefixWildcardsSupported": false,
            "counts": { "terms": { "total": 436555 }, "termMeta": { "total": 0, "freq": 0 }, "media": { "total": 236 } },
            "styles": "span[title] { cursor: help; }",
            "importSuccess": true,
            "author": "Stephen Kraus",
            "frequencyMode": "rank-based",
            "options": { "alias": "Jitendex", "enabled": true, "definitionsCollapsible": "not-collapsible" },
            "unknownFutureField": { "ignored": true }
        },
        {
            "title": "Unlisted Dictionary",
            "styles": "",
            "options": null
        }
    ]))
    .unwrap();

    assert_eq!(dictionaries[0].counts.terms.total, 436555);
    assert_eq!(dictionaries[0].counts.term_meta.freq, 0);
    assert_eq!(dictionaries[0].options.as_ref().unwrap().alias, "Jitendex");
    assert!(dictionaries[1].options.is_none());
}

#[test]
fn term_entries() {
    let entries: TermEntries = serde_json::from_value(json!({
        "index": 0,
        "originalTextLength": 3,
        "dictionaryEntries": [{
            "type": "term",
            "isPrimary": true,
            "textProcessorRuleChainCandidates": [[]],
            "inflectionRuleChainCandidates": [{
                "source": "algorithm",
                "inflectionRules": [{ "name": "v5r", "description": "godan verb" }]
            }],
            "score": 200,
            "frequencyOrder": 0,
            "dictionaryIndex": 0,
            "dictionaryAlias": "Jitendex",
            "sourceTermExactMatchCount": 1,
            "matchPrimaryReading": false,
            "maxOriginalTextLength": 3,
            "headwords": [{
                "index": 0,
                "headwordIndex": 0,
                "term": "分かる",
                "reading": "わかる",
                "sources": [{
                    "originalText": "分かる",
                    "transformedText": "分かる",
                    "deinflectedText": "分かる",
                    "matchType": "exact",
                    "matchSource": "term",
                    "isPrimary": true
                }],
                "tags": [{ "name": "priority form", "category": "frequent", "order": 1, "score": 1, "content": ["high priority"], "dictionaries": ["Jitendex"], "redundant": false }],
                "wordClasses": ["v5r"]
            }],
            "definitions": [{
                "index": 0,
                "headwordIndices": [0],
                "dictionary": "Jitendex",
                "dictionaryIndex": 0,
                "dictionaryAlias": "Jitendex",
                "id": 137394,
                "score": 200,
                "frequencyOrder": 0,
                "sequences": [1606560],
                "isPrimary": true,
                "tags": [],
                "entries": [{ "type": "structured-content", "content": "to understand" }]
            }],
            "frequencies": [{
                "index": 0,
                "headwordIndex": 0,
                "dictionary": "JPDBv2",
                "dictionaryIndex": 2,
                "dictionaryAlias": "JPDBv2",
                "hasReading": true,
                "frequencyMode": null,
                "frequency": 455,
                "displayValue": "455㋕",
                "displayValueParsed": false
            }],
            "pronunciations": [{
                "index": 0,
                "headwordIndex": 0,
                "dictionary": "アクセント辞典",
                "dictionaryIndex": 15,
                "dictionaryAlias": "アクセント辞典",
                "pronunciations": [
                    { "type": "pitch-accent", "positions": 2, "nasalPositions": [1], "devoicePositions": [], "tags": [{ "name": "katakana" }] },
                    { "type": "pitch-accent", "positions": "LHHL" },
                    { "type": "phonetic-transcription", "ipa": "ka̠ɾɯ̟ᵝ" },
                    { "type": "future-pronunciation-type", "whatever": true }
                ]
            }]
        }]
    }))
    .unwrap();

    assert_eq!(entries.original_text_length, 3);
    let entry = &entries.dictionary_entries[0];
    assert_eq!(entry.headwords[0].term, "分かる");
    let glossary = &entry.definitions[0].entries;
    assert_eq!(
        glossary.parse::<serde_json::Value>().unwrap(),
        json!([{ "type": "structured-content", "content": "to understand" }])
    );
    assert_eq!(entry.frequencies[0].frequency, Some(455.0));
    assert!(entry.frequencies[0].frequency_mode.is_none());
    assert_eq!(
        entry.inflection_rule_chain_candidates[0].inflection_rules[0].name,
        "v5r"
    );
    match &entry.pronunciations[0].pronunciations[..] {
        [
            Pronunciation::PitchAccent {
                positions: PitchPosition::Downstep(2),
                nasal_positions,
                tags,
                ..
            },
            Pronunciation::PitchAccent {
                positions: PitchPosition::Pattern(pattern),
                ..
            },
            Pronunciation::PhoneticTranscription { ipa, .. },
            Pronunciation::Other,
        ] => {
            assert_eq!(nasal_positions, &[1]);
            assert_eq!(tags[0].name, "katakana");
            assert_eq!(pattern, "LHHL");
            assert_eq!(ipa, "ka̠ɾɯ̟ᵝ");
        }
        pronunciations => panic!("unexpected pronunciations: {pronunciations:?}"),
    }
}

#[test]
fn skips_malformed_entries() {
    let response = r#"{ "dictionaryEntries": [
        { "score": 1, "frequencyOrder": -12.5, "definitions": [{ "entries": ["a",  {"tag": "br"}] }] },
        { "score": "not a number" },
        null,
        { "score": 3, "definitions": [{}] }
    ] }"#;
    let entries = serde_json::from_str::<TermEntries>(response)
        .unwrap()
        .dictionary_entries;

    assert_eq!(
        entries.iter().map(|e| e.score).collect::<Vec<_>>(),
        [1.0, 3.0]
    );
    assert_eq!(entries.skipped.len(), 2);
    assert!(entries.skipped[0].starts_with("item 1: "));
    // The glossary text is passed through byte for byte.
    assert_eq!(
        entries[0].definitions[0].entries.as_str(),
        r#"["a",  {"tag": "br"}]"#
    );
    assert_eq!(entries[1].definitions[0].entries.as_str(), "[]");
}

#[test]
fn kanji_entries() {
    let entries: Vec<KanjiEntry> = serde_json::from_value(json!([{
        "type": "kanji",
        "character": "分",
        "dictionary": "KANJIDIC",
        "dictionaryIndex": 1,
        "dictionaryAlias": "KANJIDIC",
        "onyomi": ["ブン", "フン"],
        "kunyomi": ["わ.ける"],
        "tags": [],
        "stats": {
            "index": [
                { "name": "gakken", "category": "index", "content": "A New Dictionary of Kanji Usage", "order": 0, "score": 0, "dictionary": "KANJIDIC", "value": "35" },
                { "name": "busy_people", "category": "index", "content": "Japanese For Busy People", "order": 0, "score": 0, "dictionary": "KANJIDIC", "value": 2.2 }
            ],
            "class": [
                { "name": "grade", "category": "class", "content": "Jōyō Kanji", "order": 0, "score": 0, "dictionary": "KANJIDIC", "value": 2 }
            ],
            "misc": [],
            "code": []
        },
        "definitions": ["part", "minute of time"],
        "frequencies": [{
            "index": 0,
            "dictionary": "KANJIDIC",
            "dictionaryIndex": 1,
            "dictionaryAlias": "KANJIDIC",
            "character": "分",
            "frequency": 85,
            "displayValue": null,
            "displayValueParsed": false,
            "frequencyMode": null
        }]
    }]))
    .unwrap();

    let entry = &entries[0];
    assert_eq!(entry.stats["index"][0].value, "35");
    assert_eq!(entry.stats["index"][1].value, "2.2");
    assert_eq!(entry.stats["class"][0].value, "2");
    assert_eq!(entry.frequencies[0].frequency, 85.0);
    assert!(entry.frequencies[0].frequency_mode.is_none());
    assert_eq!(entry.definitions.len(), 2);
}

#[test]
fn tokenize() {
    let results: Vec<TokenizedText> = serde_json::from_value(json!([{
        "id": "scan",
        "source": "mecab",
        "dictionary": null,
        "index": 0,
        "content": [
            [{ "text": "大き", "reading": "おお", "lemma": "大きい", "lemmaReading": "おおきい" }],
            [{
                "text": "い",
                "reading": "い",
                "headwords": [[{
                    "term": "大きい",
                    "reading": "おおきい",
                    "sources": [{ "originalText": "大きい", "isPrimary": true, "matchType": "exact" }],
                    "frequencies": [],
                    "pronunciations": []
                }]]
            }]
        ]
    }]))
    .unwrap();

    let first = &results[0].content[0][0];
    assert!(first.headwords.is_empty());
    assert_eq!(first.text, "大き");
    assert_eq!(first.lemma.as_deref(), Some("大きい"));
    assert_eq!(first.lemma_reading.as_deref(), Some("おおきい"));
    assert_eq!(results[0].content[1][0].headwords[0][0].term, "大きい");
}

#[test]
fn display_options_accepts_string_or_number_line_height() {
    let options: DisplayOptions = serde_json::from_value(json!({
        "general": { "fontSize": 14, "lineHeight": "1.5", "popupScalingFactor": 1.0, "compactTags": false },
        "scanning": { "enableSearchTags": false }
    }))
    .unwrap();
    assert_eq!(options.general.line_height, "1.5");

    let options: DisplayOptions =
        serde_json::from_value(json!({ "general": { "lineHeight": 1.5 } })).unwrap();
    assert_eq!(options.general.line_height, "1.5");
}

#[test]
fn anki_fields_and_media() {
    let fields: AnkiFields = serde_json::from_value(json!({
        "fields": [{ "expression": "分かる", "glossary": "<div>...</div>" }],
        "dictionaryMedia": [{
            "dictionary": "Example Dictionary",
            "path": "assets/logo.png",
            "mediaType": "image/png",
            "width": 180,
            "height": 180,
            "content": "aGVsbG8=",
            "ankiFilename": "yomitan_dictionary_media_0.png"
        }],
        "audioMedia": [{
            "term": "分かる",
            "reading": "わかる",
            "mediaType": "audio/mpeg",
            "content": "aGVsbG8=",
            "ankiFilename": "yomitan_audio.mp3"
        }]
    }))
    .unwrap();

    assert_eq!(fields.fields[0]["expression"], "分かる");
    let media = &fields.dictionary_media[0];
    assert_eq!(media.media_type, "image/png");
    assert_eq!(media.bytes().unwrap(), b"hello");
}

#[test]
fn anki_fields_request_serialization() {
    let request = AnkiFieldsRequest {
        text: "わかる".to_string(),
        kind: EntryType::Term,
        markers: vec!["expression".to_string(), "glossary".to_string()],
        max_entries: 2,
        include_media: true,
    };
    assert_eq!(
        serde_json::to_value(&request).unwrap(),
        json!({
            "text": "わかる",
            "type": "term",
            "markers": ["expression", "glossary"],
            "maxEntries": 2,
            "includeMedia": true
        })
    );
}

#[test]
fn client_validates_base_url() {
    assert!(Client::new("http://127.0.0.1:19633").is_ok());
    assert_eq!(
        Client::new("http://127.0.0.1:19633/").unwrap().base_url(),
        "http://127.0.0.1:19633"
    );
    assert!(Client::new("ftp://127.0.0.1").is_err());
    assert!(Client::new("127.0.0.1:19633").is_err());
    assert!(Client::new("http://127.0.0.1:19633/?a=b").is_err());
}
