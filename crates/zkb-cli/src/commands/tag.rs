//! `zkb -T <tenant> tag …` — thin adapter over `actions::tag_*`.
//!
//! `Notes` and `Delete` don't have action equivalents yet (notes-by-tag is
//! covered by `note_list --tag`; tag delete is rare); they fall back to the
//! Vault accessor.

use anyhow::Result;

use zkb_lib::actions::{self, TagListArgs, TagRenameArgs};
use zkb_lib::zkb_notes::crud::NoteService;
use zkb_lib::zkb_storage::Vault;

use crate::cli::TagCommands;
use crate::output::Output;

pub fn run(vault: &Vault, action: TagCommands, output: &Output) -> Result<()> {
    match action {
        TagCommands::List { by_count } => {
            let tags = actions::tag_list(
                vault,
                TagListArgs {
                    with_counts: by_count,
                },
            )?
            .tags;
            if output.is_json() {
                output.data(&tags);
            } else {
                println!("Tags:\n");
                if tags.is_empty() {
                    println!("  No tags found.");
                } else {
                    for t in &tags {
                        if by_count {
                            println!("  #{} ({})", t.name, t.note_count);
                        } else {
                            println!("  #{}", t.name);
                        }
                    }
                }
            }
        }

        TagCommands::Notes { tag } => {
            // No action equivalent; query the vault directly via the accessor.
            let note_ids = vault.db().tags().get_notes(&tag)?;
            let service = NoteService::new(vault);

            if output.is_json() {
                let mut notes = Vec::new();
                for id in &note_ids {
                    if let Some(note) = service.get(id)? {
                        notes.push(serde_json::json!({
                            "id": note.meta.id.to_string(),
                            "title": note.meta.title,
                            "slug": note.meta.slug.to_string()
                        }));
                    }
                }
                output.data(&notes);
            } else {
                println!("Notes with #{}:\n", tag);
                if note_ids.is_empty() {
                    println!("  No notes found with this tag.");
                } else {
                    for id in &note_ids {
                        if let Some(note) = service.get(id)? {
                            println!("  {} - {}", note.meta.slug, note.meta.title);
                        }
                    }
                }
            }
        }

        TagCommands::Rename { old, new } => {
            let result = actions::tag_rename(
                vault,
                TagRenameArgs {
                    old: old.clone(),
                    new: new.clone(),
                },
            )?;
            if result.renamed {
                output.success(&format!("Renamed tag #{} to #{}", old, new));
            } else {
                return Err(crate::error::CliError::not_found("tag", &format!("#{}", old)).into());
            }
        }

        TagCommands::Delete { tag } => {
            // No action; direct accessor. Take the vault write lock like
            // every other mutation.
            let _guard = vault.lock_for_write()?;
            if vault.db().tags().delete(&tag)? {
                output.success(&format!("Deleted tag #{}", tag));
            } else {
                return Err(crate::error::CliError::not_found("tag", &format!("#{}", tag)).into());
            }
        }
    }

    Ok(())
}
