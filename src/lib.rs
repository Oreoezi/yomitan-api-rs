//! A typed, async Rust client for the [Yomitan Browser API](https://github.com/yomidevs/yomitan-api).
//!
//! ```no_run
//! # async fn run() -> Result<(), yomitan_api::Error> {
//! use yomitan_api::Client;
//!
//! let client = Client::new("http://127.0.0.1:19633")?;
//! let entries = client.term_entries("分かる").await?.dictionary_entries;
//! for entry in entries {
//!     for headword in entry.headwords {
//!         println!("{} 【{}】", headword.term, headword.reading);
//!     }
//! }
//! # Ok(())
//! # }
//! ```
//!
//! # Stability
//!
//! Yomitan makes no guarantees about these response shapes; they mirror its
//! internal types. The models here are deliberately tolerant: missing fields
//! fall back to defaults, unknown fields are ignored, and structured content is
//! passed through as [`serde_json::Value`]. A field with an unexpected type
//! fails the response with [`Error::Decode`]; [`Client::post`] can be used for
//! endpoints, fields or partial results this crate does not model.

mod client;
mod types;

pub use client::{Client, Error, Result};
pub use types::*;

/// The error type of [`DictionaryMedia::bytes`].
pub use base64::DecodeError;
