//! Looks up a term against a locally running Yomitan API.
//!
//! Run with: `cargo run --example lookup -- 分かる`

use yomitan_api::Client;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new("http://127.0.0.1:19633")?;
    let term = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "分かる".to_string());

    let entries = client.term_entries(&term).await?.dictionary_entries;
    for entry in entries {
        let headwords = entry
            .headwords
            .iter()
            .map(|headword| format!("{}【{}】", headword.term, headword.reading))
            .collect::<Vec<_>>()
            .join(", ");
        println!("{headwords}");
        for definition in entry.definitions {
            println!("  {}", definition.dictionary);
        }
    }
    Ok(())
}
