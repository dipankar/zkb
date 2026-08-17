//! Search command

use anyhow::Result;

use zkb_ops::search::SearchService;
use zkb_storage::Vault;

use crate::output::Output;

pub fn run(
    vault: &Vault,
    query: &str,
    title_only: bool,
    tag: Option<&str>,
    limit: usize,
    output: &Output,
) -> Result<()> {
    let service = SearchService::new(vault);
    let result = service.search(query, title_only, tag, limit, 0)?;

    if output.is_json() {
        let hits: Vec<_> = result
            .results
            .iter()
            .map(|r| {
                serde_json::json!({
                    "id": r.note_id,
                    "title": r.title,
                    "slug": r.slug,
                    "snippet": r.snippet,
                    "score": r.score,
                    "tags": r.tags
                })
            })
            .collect();

        output.paginated(&hits, result.total, limit, 0);
    } else {
        println!("Search results for '{}' ({} found):\n", query, result.total);

        for hit in &result.results {
            println!("  {} - {}", hit.slug, hit.title);
            if !hit.snippet.is_empty() {
                println!("    {}", hit.snippet);
            }
            println!();
        }

        if result.results.is_empty() {
            println!("  No results found.");
        }
    }

    Ok(())
}
