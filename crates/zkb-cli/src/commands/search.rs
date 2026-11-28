//! `zkb -T <tenant> search` — thin adapter over `zkb_lib::actions::search`.

use anyhow::Result;

use zkb_lib::actions::{self, SearchArgs};
use zkb_lib::zkb_storage::Vault;

use crate::output::Output;

pub fn run(
    vault: &Vault,
    query: &str,
    title_only: bool,
    tag: Option<&str>,
    limit: usize,
    output: &Output,
) -> Result<()> {
    let result = actions::search(
        vault,
        SearchArgs {
            query: query.to_string(),
            title_only,
            tag: tag.map(String::from),
            limit,
            offset: 0,
        },
    )?;

    if output.is_json() {
        output.paginated(&result.hits, result.total, limit, 0);
    } else {
        println!(
            "Search results for '{}' ({} found):\n",
            result.query, result.total
        );
        for hit in &result.hits {
            println!("  {} - {}", hit.slug, hit.title);
            if !hit.snippet.is_empty() {
                println!("    {}", hit.snippet);
            }
            println!();
        }
        if result.hits.is_empty() {
            println!("  No results found.");
        }
    }

    Ok(())
}
