//! `zkb -T <tenant> stats` — thin adapter over `zkb_lib::actions::stats`.

use anyhow::Result;

use zkb_lib::actions;
use zkb_lib::zkb_storage::Vault;

use crate::output::{HumanOutput, Output};

pub fn run(vault: &Vault, output: &Output) -> Result<()> {
    let result = actions::stats(vault)?;
    let s = &result.stats;

    if output.is_json() {
        output.data(&result);
    } else {
        println!("Vault Statistics:\n");
        HumanOutput::stat("Notes", s.note_count);
        HumanOutput::stat("Links", s.link_count);
        HumanOutput::stat("Tags", s.tag_count);
        HumanOutput::stat("Templates", s.template_count);
        HumanOutput::stat("Sequences", s.sequence_count);
        HumanOutput::stat("Storage", format_bytes(s.storage_bytes));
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
