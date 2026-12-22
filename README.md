# yomitan-api-rs

A typed, async Rust client for the [Yomitan Browser API](https://github.com/yomidevs/yomitan-api).

Yomitan is usually driven through its browser extension; this crate talks to the optional
native-messaging API it exposes (by default on `http://127.0.0.1:19633`) so desktop apps can
reuse a user's installed Yomitan dictionaries, frequencies, pitch accents and Anki setups.

## Usage

```toml
[dependencies]
yomitan-api = "0.3"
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
without a leading slash, e.g. `client.post::<Lenient<KanjiEntry>>("kanjiEntries", &json!({ "character": "分" }))`.

## Behavior

Yomitan makes no guarantees about its response shapes, so the models are tolerant:

- Most missing fields fall back to defaults and unknown fields are ignored.
- In term, kanji and dictionary lists, an entry that can't be read is skipped rather than
  failing the response. `Lenient::skipped` says which and why.
- A definition's glossary stays the JSON text Yomitan sent, so large responses stay cheap.
  Pass it on with `as_str()`, or read it with `parse()`:

```rust
let content: Vec<serde_json::Value> = definition.entries.parse()?;
```

By default, requests time out after 60 seconds, bypass proxies and don't follow redirects.
`Client::with_http_client` replaces the HTTP client along with those defaults, which is also
how to add TLS for `https` URLs. `Client::with_max_response_bytes` limits the response size, which is unlimited by default.
The base URL is not restricted to loopback; check it yourself if it comes from untrusted input.

## License

MIT
