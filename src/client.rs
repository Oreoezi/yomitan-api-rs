//! The HTTP client for the Yomitan API.

use std::collections::BTreeMap;
use std::time::Duration;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::json::Lenient;
use crate::types::*;

// Long enough for `ankiFields`, which can download audio for every entry.
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(60);

/// An error returned by [`Client`].
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// The base URL is not a valid `http`/`https` URL.
    #[error("invalid Yomitan API base URL: {0}")]
    InvalidBaseUrl(String),
    /// The request could not be sent or the response could not be read.
    #[error("`{endpoint}` request failed")]
    Request {
        endpoint: String,
        #[source]
        source: reqwest::Error,
    },
    /// The API answered with a non-success status.
    #[error("`{endpoint}` returned HTTP {status}")]
    Status {
        endpoint: String,
        status: reqwest::StatusCode,
    },
    /// The response body exceeded [`Client::with_max_response_bytes`].
    #[error("`{endpoint}` response is too large")]
    TooLarge { endpoint: String },
    /// The response body was not valid JSON for this endpoint.
    #[error("could not decode `{endpoint}` response")]
    Decode {
        endpoint: String,
        #[source]
        source: serde_json::Error,
    },
}

/// The result type of this crate.
pub type Result<T> = std::result::Result<T, Error>;

/// An async client for a locally running Yomitan Browser API.
///
/// ```no_run
/// # async fn run() -> Result<(), yomitan_api::Error> {
/// let client = yomitan_api::Client::new("http://127.0.0.1:19633")?;
/// let entries = client.term_entries("分かる").await?.dictionary_entries;
/// for entry in entries {
///     for headword in &entry.headwords {
///         println!("{} 【{}】", headword.term, headword.reading);
///     }
/// }
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone)]
pub struct Client {
    base_url: String,
    http: reqwest::Client,
    max_response_bytes: usize,
}

impl Client {
    /// Creates a client for a base URL such as `http://127.0.0.1:19633`.
    ///
    /// Requests time out after 60 seconds, bypass proxies and do not follow
    /// redirects. Use [`Client::with_http_client`] to change that, or to supply
    /// a TLS-enabled client for `https` URLs.
    pub fn new(base_url: impl AsRef<str>) -> Result<Self> {
        let base_url = base_url.as_ref().trim().trim_end_matches('/').to_string();
        let url =
            reqwest::Url::parse(&base_url).map_err(|_| Error::InvalidBaseUrl(base_url.clone()))?;
        if !matches!(url.scheme(), "http" | "https") {
            return Err(Error::InvalidBaseUrl(base_url));
        }
        Ok(Self {
            base_url,
            http: reqwest::Client::builder()
                .timeout(DEFAULT_TIMEOUT)
                .no_proxy()
                .redirect(reqwest::redirect::Policy::none())
                .build()
                .expect("a client without TLS always builds"),
            max_response_bytes: usize::MAX,
        })
    }

    /// Replaces the underlying HTTP client, e.g. to set a TLS backend or timeouts.
    pub fn with_http_client(mut self, http: reqwest::Client) -> Self {
        self.http = http;
        self
    }

    /// Rejects response bodies larger than `limit` bytes. Unlimited by default.
    pub fn with_max_response_bytes(mut self, limit: usize) -> Self {
        self.max_response_bytes = limit;
        self
    }

    /// The base URL requests are sent to.
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// Sends a request to any endpoint, for responses this crate does not model.
    ///
    /// The endpoint is given without a leading slash, e.g. `"termEntries"`;
    /// response bodies are buffered in full before decoding.
    pub async fn post<T: DeserializeOwned>(
        &self,
        endpoint: &str,
        body: Option<&Value>,
    ) -> Result<T> {
        let mut request = self.http.post(self.url(endpoint));
        if let Some(body) = body {
            request = request.json(body);
        }
        self.send(endpoint, request).await
    }

    fn url(&self, endpoint: &str) -> String {
        format!("{}/{}", self.base_url, endpoint.trim_start_matches('/'))
    }

    async fn send<T: DeserializeOwned>(
        &self,
        endpoint: &str,
        request: reqwest::RequestBuilder,
    ) -> Result<T> {
        let mut response = request.send().await.map_err(|source| Error::Request {
            endpoint: endpoint.to_string(),
            source,
        })?;
        let status = response.status();
        if !status.is_success() {
            return Err(Error::Status {
                endpoint: endpoint.to_string(),
                status,
            });
        }
        let length = response.content_length().unwrap_or(0);
        if length > self.max_response_bytes as u64 {
            return Err(Error::TooLarge {
                endpoint: endpoint.to_string(),
            });
        }
        let mut bytes = Vec::new();
        // Only an optimization, so a bogus length must not abort the process.
        let _ = bytes.try_reserve_exact(length as usize);
        while let Some(chunk) = response.chunk().await.map_err(|source| Error::Request {
            endpoint: endpoint.to_string(),
            source,
        })? {
            if chunk.len() > self.max_response_bytes - bytes.len() {
                return Err(Error::TooLarge {
                    endpoint: endpoint.to_string(),
                });
            }
            bytes.extend_from_slice(&chunk);
        }
        serde_json::from_slice(&bytes).map_err(|source| Error::Decode {
            endpoint: endpoint.to_string(),
            source,
        })
    }

    async fn request<T: DeserializeOwned, B: Serialize + ?Sized>(
        &self,
        endpoint: &str,
        body: &B,
    ) -> Result<T> {
        self.send(endpoint, self.http.post(self.url(endpoint)).json(body))
            .await
    }

    /// `POST /serverVersion`: the version of the native messaging host.
    pub async fn server_version(&self) -> Result<ServerVersion> {
        self.post("serverVersion", None).await
    }

    /// `POST /yomitanVersion`: the version of the browser extension.
    pub async fn yomitan_version(&self) -> Result<YomitanVersion> {
        self.post("yomitanVersion", None).await
    }

    /// `POST /dictionaryInfo`: installed dictionaries and profile options.
    pub async fn dictionary_info(&self) -> Result<Lenient<DictionaryInfo>> {
        self.post("dictionaryInfo", None).await
    }

    /// `POST /displayOptions`: the popup display settings of the active profile.
    pub async fn display_options(&self) -> Result<DisplayOptions> {
        self.post("displayOptions", None).await
    }

    /// `POST /termEntries`: term dictionary entries for search text.
    pub async fn term_entries(&self, term: &str) -> Result<TermEntries> {
        self.request("termEntries", &json!({ "term": term })).await
    }

    /// `POST /kanjiEntries`: kanji dictionary entries for a character.
    pub async fn kanji_entries(&self, character: &str) -> Result<Lenient<KanjiEntry>> {
        self.request("kanjiEntries", &json!({ "character": character }))
            .await
    }

    /// `POST /tokenize`: tokenized text segments with readings.
    pub async fn tokenize(&self, text: &str, scan_length: u32) -> Result<Vec<TokenizedText>> {
        self.request(
            "tokenize",
            &json!({ "text": text, "scanLength": scan_length }),
        )
        .await
    }

    /// `POST /ankiCardFormats`: all card formats of the active profile.
    pub async fn anki_card_formats(&self) -> Result<Vec<AnkiCardFormat>> {
        self.post("ankiCardFormats", None).await
    }

    /// `POST /ankiFields`: rendered Anki handlebars, including media.
    pub async fn anki_fields(&self, request: &AnkiFieldsRequest) -> Result<AnkiFields> {
        self.request("ankiFields", request).await
    }

    /// `POST /dictionaryMedia`: media files from dictionaries.
    pub async fn dictionary_media(&self, targets: &[MediaTarget]) -> Result<Vec<DictionaryMedia>> {
        self.request("dictionaryMedia", &BTreeMap::from([("targets", targets)]))
            .await
    }

    /// Fetches a single dictionary media file, if it exists.
    pub async fn media(&self, dictionary: &str, path: &str) -> Result<Option<DictionaryMedia>> {
        let mut media = self
            .dictionary_media(&[MediaTarget {
                dictionary: dictionary.to_string(),
                path: path.to_string(),
            }])
            .await?;
        Ok(media.pop())
    }
}
