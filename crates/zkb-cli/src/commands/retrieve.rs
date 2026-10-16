//! Retrieve command -- multi-hop context retrieval

use anyhow::Result;

use zkb_ops::SynthesisService;
use zkb_storage::Vault;

use crate::output::Output;

pub fn run(vault: &Vault, query: &str, limit: usize, output: &Output) -> Result<()> {
    let service = SynthesisService::new(vault);
    let result = service.retrieve_context(query, limit)?;

    if output.is_json() {
        println!("{}", serde_json::to_string_pretty(&result)?);
        return Ok(());
    }

    if result.primary.is_empty() {
        println!("No results found for: {}", query);
        return Ok(());
    }

    println!("=== Context Retrieval: \"{}\" ===\n", query);
    println!("Primary matches ({}):", result.primary.len());
    for note in &result.primary {
        println!("  [{}] {} ({})", note.retrieval_method, note.note.title, note.note.slug);
        // Show first 200 chars of content
        let preview: String = note.content.chars().take(200).collect();
        if !preview.is_empty() {
            println!("    {}", preview.replace('\n', " "));
        }
        println!();
    }

    if !result.supporting.is_empty() {
        println!("Supporting context ({}):", result.supporting.len());
        for note in &result.supporting {
            println!("  [{}] {} ({})", note.retrieval_method, note.note.title, note.note.slug);
        }
    }

    println!("\nTotal notes considered: {}", result.total_considered);

    Ok(())
}
