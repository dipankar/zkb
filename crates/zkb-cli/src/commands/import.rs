//! Import command

use std::path::Path;

use anyhow::Result;
use indicatif::{ProgressBar, ProgressStyle};

use zkb_lib::zkb_notes::import::ImportService;
use zkb_lib::zkb_storage::Vault;

use crate::output::Output;

pub fn run(
    vault: &Vault,
    path: &Path,
    pattern: &str,
    dry_run: bool,
    output: &Output,
) -> Result<()> {
    let service = ImportService::new(vault);

    if !output.is_json() {
        if dry_run {
            println!("Dry run - no changes will be made\n");
        }
        println!(
            "Importing from {} with pattern {}\n",
            path.display(),
            pattern
        );
    }

    let report = service.import_directory(path, pattern, dry_run)?;

    if output.is_json() {
        let imported: Vec<_> = report
            .imported
            .iter()
            .map(|i| {
                serde_json::json!({
                    "path": i.path,
                    "title": i.title,
                    "slug": i.slug,
                    "tags": i.tags,
                    "link_count": i.link_count,
                    "note_id": i.note_id
                })
            })
            .collect();

        let errors: Vec<_> = report
            .errors
            .iter()
            .map(|e| {
                serde_json::json!({
                    "path": e.path,
                    "error": e.error
                })
            })
            .collect();

        output.data(&serde_json::json!({
            "dry_run": dry_run,
            "imported_count": report.success_count(),
            "error_count": report.error_count(),
            "imported": imported,
            "errors": errors
        }));
    } else {
        println!("Imported {} notes:", report.success_count());

        for note in &report.imported {
            println!(
                "  {} -> {}",
                note.path,
                note.slug.as_deref().unwrap_or(&note.title)
            );
        }

        if !report.errors.is_empty() {
            println!("\nErrors ({}):", report.error_count());
            for error in &report.errors {
                println!("  {} - {}", error.path, error.error);
            }
        }
    }

    Ok(())
}
