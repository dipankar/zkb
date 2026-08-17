//! Stats command

use anyhow::Result;

use zkb_storage::Vault;

use crate::output::{HumanOutput, Output};

pub fn run(vault: &Vault, output: &Output) -> Result<()> {
    let stats = vault.stats()?;

    if output.is_json() {
        output.data(&serde_json::json!({
            "note_count": stats.note_count,
            "link_count": stats.link_count,
            "tag_count": stats.tag_count,
            "template_count": stats.template_count,
            "sequence_count": stats.sequence_count,
            "storage_bytes": stats.storage_bytes
        }));
    } else {
        println!("Vault Statistics:\n");
        HumanOutput::stat("Notes", stats.note_count);
        HumanOutput::stat("Links", stats.link_count);
        HumanOutput::stat("Tags", stats.tag_count);
        HumanOutput::stat("Templates", stats.template_count);
        HumanOutput::stat("Sequences", stats.sequence_count);
        HumanOutput::stat("Storage", format_bytes(stats.storage_bytes));
    }

    Ok(())
}

fn format_bytes(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;

    if bytes >= GB {
        format!("{:.2} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.2} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.2} KB", bytes as f64 / KB as f64)
    } else {
        format!("{} bytes", bytes)
    }
}
