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
//! internal types. The models here are deliberately tolerant: most missing fields
//! fall back to defaults, unknown fields are ignored, and a malformed entry is
//! skipped and reported in [`Lenient::skipped`] without failing the others.
//! Glossaries stay JSON text until [`Glossary::parse`] is called.
//! [`Client::post`] reaches endpoints and fields this crate does not model.

mod client;
mod json;
mod types;

pub use client::{Client, Error, Result};
pub use json::{Glossary, Lenient};
pub use types::*;

/// The error type of [`DictionaryMedia::bytes`].
pub use base64::DecodeError;
/// For [`Client::with_http_client`].
pub use reqwest;
