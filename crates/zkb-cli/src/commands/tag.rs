//! Tag commands

use anyhow::Result;

use zkb_ops::crud::NoteService;
use zkb_storage::Vault;

use crate::cli::TagCommands;
use crate::output::Output;

pub fn run(vault: &Vault, action: TagCommands, output: &Output) -> Result<()> {
    match action {
        TagCommands::List { by_count } => {
            let tags = if by_count {
                vault.db().tags().list_with_counts()?
            } else {
                vault
                    .db()
                    .tags()
                    .list()?
                    .into_iter()
                    .map(|t| zkb_storage::db::TagWithCount {
                        id: t.id,
                        name: t.name,
                        count: 0,
                    })
                    .collect()
            };

            if output.is_json() {
                let data: Vec<_> = tags
                    .iter()
                    .map(|t| {
                        serde_json::json!({
                            "name": t.name,
                            "count": t.count
                        })
                    })
                    .collect();

                output.data(&data);
            } else {
                println!("Tags:\n");

                if tags.is_empty() {
                    println!("  No tags found.");
                } else {
                    for tag in &tags {
                        if by_count {
                            println!("  #{} ({})", tag.name, tag.count);
                        } else {
                            println!("  #{}", tag.name);
                        }
                    }
                }
            }
        }

        TagCommands::Notes { tag } => {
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
            if vault.db().tags().rename(&old, &new)? {
                output.success(&format!("Renamed tag #{} to #{}", old, new));
            } else {
                output.error(&format!("Tag not found: #{}", old));
            }
        }

        TagCommands::Delete { tag } => {
            if vault.db().tags().delete(&tag)? {
                output.success(&format!("Deleted tag #{}", tag));
            } else {
                output.error(&format!("Tag not found: #{}", tag));
            }
        }
    }

    Ok(())
}
