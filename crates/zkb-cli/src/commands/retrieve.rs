//! `zkb -T <tenant> retrieve` — thin adapter over `zkb_lib::actions::retrieve`.

use anyhow::Result;

use zkb_lib::actions::{self, RetrieveArgs};
use zkb_lib::zkb_storage::Vault;

use crate::output::Output;

pub fn run(vault: &Vault, query: &str, limit: usize, output: &Output) -> Result<()> {
    let result = actions::retrieve(
        vault,
        RetrieveArgs {
            query: query.to_string(),
            max_notes: limit,
        },
    )?;
    let r = result.result;

    if output.is_json() {
        output.data(&r);
        return Ok(());
    }

    if r.primary.is_empty() {
        println!("No results found for: {}", query);
        return Ok(());
    }

    println!("=== Context Retrieval: \"{}\" ===\n", query);
    println!("Primary matches ({}):", r.primary.len());
    for note in &r.primary {
        println!(
            "  [{}] {} ({})",
            note.retrieval_method, note.note.title, note.note.slug
        );
        let preview: String = note.content.chars().take(200).collect();
        if !preview.is_empty() {
            println!("    {}", preview.replace('\n', " "));
        }
        println!();
    }

    if !r.supporting.is_empty() {
        println!("Supporting context ({}):", r.supporting.len());
        for note in &r.supporting {
            println!(
                "  [{}] {} ({})",
                note.retrieval_method, note.note.title, note.note.slug
            );
        }
    }

    println!("\nTotal notes considered: {}", r.total_considered);
    Ok(())
}
