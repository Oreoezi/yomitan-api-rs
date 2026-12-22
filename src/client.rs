//! The HTTP client for the Yomitan API.

use std::collections::BTreeMap;
use std::time::Duration;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::json;

use crate::json::Lenient;
use crate::types::*;

// Long enough for `ankiFields`, which can download audio for every entry.
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(60);

/// An error returned by [`Client`].
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// The base URL is not a plain `http`/`https` URL.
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
    #[error("`{endpoint}` returned HTTP {status}: {body}")]
    Status {
        endpoint: String,
        status: reqwest::StatusCode,
        /// The response body, which usually explains the error.
        body: String,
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
    ///
    /// # Panics
    ///
    /// Panics if the default HTTP client can't be built. That takes another
    /// crate enabling a TLS feature of `reqwest` without a working TLS setup.
    pub fn new(base_url: impl AsRef<str>) -> Result<Self> {
        let base_url = base_url.as_ref().trim().trim_end_matches('/').to_string();
        let url =
            reqwest::Url::parse(&base_url).map_err(|_| Error::InvalidBaseUrl(base_url.clone()))?;
        if !matches!(url.scheme(), "http" | "https")
            || url.query().is_some()
            || url.fragment().is_some()
        {
            return Err(Error::InvalidBaseUrl(base_url));
        }
        Ok(Self {
            base_url,
            http: reqwest::Client::builder()
                .timeout(DEFAULT_TIMEOUT)
                .no_proxy()
                .redirect(reqwest::redirect::Policy::none())
                .build()
                .expect("the default HTTP client should build"),
            max_response_bytes: usize::MAX,
        })
    }

    /// Replaces the underlying HTTP client, e.g. to enable TLS.
    ///
    /// This also replaces the default timeout, proxy and redirect settings, so
    /// set the ones you need on `http`.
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

    /// Sends a request to any endpoint, e.g. one this crate does not model.
    ///
    /// Endpoints without parameters take an empty object, `&json!({})`.
    pub async fn post<T: DeserializeOwned>(
        &self,
        endpoint: &str,
        body: &(impl Serialize + ?Sized),
    ) -> Result<T> {
        let request_error = |source| Error::Request {
            endpoint: endpoint.to_string(),
            source,
        };
        let url = format!("{}/{}", self.base_url, endpoint.trim_start_matches('/'));
        let request = self.http.post(url).json(body);
        let mut response = request.send().await.map_err(request_error)?;
        let mut bytes = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(request_error)? {
            if chunk.len() > self.max_response_bytes - bytes.len() {
                return Err(Error::TooLarge {
                    endpoint: endpoint.to_string(),
                });
            }
            bytes.extend_from_slice(&chunk);
        }
        let status = response.status();
        if !status.is_success() {
            return Err(Error::Status {
                endpoint: endpoint.to_string(),
                status,
                body: String::from_utf8_lossy(&bytes).into_owned(),
            });
        }
        serde_json::from_slice(&bytes).map_err(|source| Error::Decode {
            endpoint: endpoint.to_string(),
            source,
        })
    }

    /// `POST /serverVersion`: the version of the native messaging host.
    pub async fn server_version(&self) -> Result<ServerVersion> {
        self.post("serverVersion", &json!({})).await
    }

    /// `POST /yomitanVersion`: the version of the browser extension.
    pub async fn yomitan_version(&self) -> Result<YomitanVersion> {
        self.post("yomitanVersion", &json!({})).await
    }

    /// `POST /dictionaryInfo`: installed dictionaries and profile options.
    pub async fn dictionary_info(&self) -> Result<Lenient<DictionaryInfo>> {
        self.post("dictionaryInfo", &json!({})).await
    }

    /// `POST /displayOptions`: the popup display settings of the active profile.
    pub async fn display_options(&self) -> Result<DisplayOptions> {
        self.post("displayOptions", &json!({})).await
    }

    /// `POST /termEntries`: term dictionary entries for search text.
    pub async fn term_entries(&self, term: &str) -> Result<TermEntries> {
        self.post("termEntries", &json!({ "term": term })).await
    }

    /// `POST /kanjiEntries`: kanji dictionary entries for a character.
    pub async fn kanji_entries(&self, character: &str) -> Result<Lenient<KanjiEntry>> {
        self.post("kanjiEntries", &json!({ "character": character }))
            .await
    }

    /// `POST /tokenize`: tokenized text segments with readings.
    pub async fn tokenize(&self, text: &str, scan_length: u32) -> Result<Vec<TokenizedText>> {
        self.post(
            "tokenize",
            &json!({ "text": text, "scanLength": scan_length }),
        )
        .await
    }

    /// `POST /ankiCardFormats`: all card formats of the active profile.
    pub async fn anki_card_formats(&self) -> Result<Vec<AnkiCardFormat>> {
        self.post("ankiCardFormats", &json!({})).await
    }

    /// `POST /ankiFields`: rendered Anki handlebars, including media.
    pub async fn anki_fields(&self, request: &AnkiFieldsRequest) -> Result<AnkiFields> {
        self.post("ankiFields", request).await
    }

    /// `POST /dictionaryMedia`: media files from dictionaries.
    pub async fn dictionary_media(&self, targets: &[MediaTarget]) -> Result<Vec<DictionaryMedia>> {
        self.post("dictionaryMedia", &BTreeMap::from([("targets", targets)]))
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
