# yomitan-api-rs

A typed, async Rust client for the [Yomitan Browser API](https://github.com/yomidevs/yomitan-api).

Yomitan is usually driven through its browser extension; this crate talks to the optional
native-messaging API it exposes (by default on `http://127.0.0.1:19633`) so desktop apps can
reuse a user's installed Yomitan dictionaries, frequencies, pitch accents and Anki setups.

## Usage

```toml
[dependencies]
yomitan-api = "0.1" # or: { git = "https://github.com/Oreoezi/yomitan-api-rs" } until published
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

```rust
use yomitan_api::Client;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new("http://127.0.0.1:19633")?;

    let entries = client.term_entries("分かる").await?.dictionary_entries;
    for entry in entries {
        for headword in entry.headwords {
            println!("{} 【{}】", headword.term, headword.reading);
        }
    }

    let media = client.media("Jitendex.org [2026-10-03]", "logo.png").await?;
    if let Some(media) = media {
        std::fs::write("logo.png", media.bytes()?)?;
    }
    Ok(())
}
```

See [`examples/lookup.rs`](examples/lookup.rs) for a runnable version.

## Endpoints

| Method | Endpoint | Returns |
| --- | --- | --- |
| `server_version` | `/serverVersion` | native messaging host version |
| `yomitan_version` | `/yomitanVersion` | browser extension version |
| `dictionary_info` | `/dictionaryInfo` | installed dictionaries and profile options |
| `display_options` | `/displayOptions` | popup display settings |
| `term_entries` | `/termEntries` | term entries (glossaries, frequencies, pitch) |
| `kanji_entries` | `/kanjiEntries` | kanji entries |
| `tokenize` | `/tokenize` | tokenized text with readings |
| `anki_card_formats` | `/ankiCardFormats` | configured Anki card formats |
| `anki_fields` | `/ankiFields` | rendered Anki handlebars, including media |
| `dictionary_media` / `media` | `/dictionaryMedia` | base64 dictionary media files |

Anything else can be reached with `Client::post::<T>(endpoint, body)` where the endpoint is given
without a leading slash, e.g. `client.post::<Vec<KanjiEntry>>("kanjiEntries", Some(&json!({ "character": "分" })))`.

## Stability

Yomitan documents its API with JSON samples and makes no guarantees about the response
shapes, which mirror its internal TypeScript types. The models follow those shapes with a
tolerant attitude: missing fields fall back to defaults, unknown fields are ignored,
documented nullable values are `Option`s, and structured content (the `entries` of a term
definition) is passed through as [`serde_json::Value`](https://docs.rs/serde_json/latest/serde_json/enum.Value.html).

The API is plain local HTTP; this crate does not enable a TLS backend (`https` base URLs need
a TLS-enabled `reqwest::Client` via `Client::with_http_client`). The default client has no
timeout — configure one on a custom client if a hung host would hang your app. Response bodies
are buffered in full before decoding (cap them with `Client::with_max_response_bytes`), so peak memory is roughly the wire body plus the parsed
value, both released when the call returns. No policy checks are performed on the base URL;
applications that need to enforce a loopback-only API should validate the URL themselves.

Two things are worth knowing for large dictionaries:

- Structured content is kept as `serde_json::Value`, which is memory-hungry. A multi-thousand
  entry `/termEntries` response with rich glossaries can expand to many hundred MB of live
  memory (roughly 10–20× its wire size), so avoid holding several at once.
- Tolerance covers missing and unknown fields; a field with an unexpected type fails the whole
  response with `Error::Decode`. If you need to salvage partial results, parse the raw shape
  yourself with `Client::post::<serde_json::Value>`.

## License

MIT
