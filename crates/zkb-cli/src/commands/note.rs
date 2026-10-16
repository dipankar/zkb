//! Note commands

use std::io::{self, Read};
use std::path::PathBuf;

use anyhow::Result;

use zkb_ops::crud::{CreateNoteRequest, NoteService, UpdateNoteRequest};
use zkb_storage::db::{NoteFilter, SortOrder};
use zkb_storage::Vault;

use crate::cli::NoteCommands;
use crate::output::{HumanOutput, Output};

pub fn run(vault: &Vault, action: NoteCommands, output: &Output) -> Result<()> {
    let service = NoteService::new(vault);

    match action {
        NoteCommands::Create {
            title,
            content,
            stdin,
            file,
            tag,
            note_type,
            source_url,
            source_authors,
            parent: _parent,
            edit: _,
        } => {
            let content = get_content(content, stdin, file)?;

            let authors = source_authors
                .map(|s| zkb_core::SourceMetadata::parse_authors(&s))
                .unwrap_or_default();

            let result = service.create(CreateNoteRequest {
                title,
                content,
                tags: tag,
                note_type: note_type.parse().unwrap_or_default(),
                source_url,
                source_authors: authors,
                ..Default::default()
            })?;
            let note = result.note;

            if output.is_json() {
                output.data(&serde_json::json!({
                    "id": note.meta.id.to_string(),
                    "title": note.meta.title,
                    "slug": note.meta.slug.to_string(),
                    "tags": note.tags
                }));
            } else {
                output.success(&format!(
                    "Created note: {} ({})",
                    note.meta.title,
                    note.meta.slug
                ));
                // Show quality warnings
                for w in &result.warnings {
                    eprintln!("  {}: {}", w.severity().as_str(), w.message());
                }
            }
        }

        NoteCommands::Show { note, meta } => {
            let found = service.get(&note)?;

            match found {
                Some(n) => {
                    if output.is_json() {
                        output.data(&serde_json::json!({
                            "id": n.meta.id.to_string(),
                            "title": n.meta.title,
                            "slug": n.meta.slug.to_string(),
                            "content": n.content,
                            "tags": n.tags,
                            "note_type": n.meta.note_type.to_string(),
                            "created_at": n.meta.created_at.to_rfc3339(),
                            "updated_at": n.meta.updated_at.to_rfc3339()
                        }));
                    } else {
                        HumanOutput::note_header(&n.meta.title, n.meta.slug.as_str());

                        if meta {
                            HumanOutput::stat("Type", n.meta.note_type);
                            HumanOutput::stat("Created", n.meta.created_at.format("%Y-%m-%d %H:%M"));
                            HumanOutput::stat("Updated", n.meta.updated_at.format("%Y-%m-%d %H:%M"));
                            println!();
                        }

                        HumanOutput::tags(&n.tags);
                        if !n.tags.is_empty() {
                            println!();
                        }

                        println!("{}", n.content);
                    }
                }
                None => {
                    output.error(&format!("Note not found: {}", note));
                }
            }
        }

        NoteCommands::Edit { note } => {
            let found = service.get(&note)?;

            match found {
                Some(n) => {
                    // Get editor from environment
                    let editor = std::env::var("EDITOR").unwrap_or_else(|_| "vim".to_string());

                    // Create temp file
                    let temp_path = std::env::temp_dir().join(format!("zkb-{}.md", n.meta.slug));
                    std::fs::write(&temp_path, &n.content)?;

                    // Open editor
                    let status = std::process::Command::new(&editor)
                        .arg(&temp_path)
                        .status()?;

                    if status.success() {
                        let new_content = std::fs::read_to_string(&temp_path)?;

                        if new_content != n.content {
                            service.update(
                                &note,
                                UpdateNoteRequest {
                                    content: Some(new_content),
                                    ..Default::default()
                                },
                            )?;
                            output.success("Note updated");
                        } else {
                            output.success("No changes made");
                        }
                    }

                    // Clean up
                    std::fs::remove_file(&temp_path).ok();
                }
                None => {
                    output.error(&format!("Note not found: {}", note));
                }
            }
        }

        NoteCommands::Delete { note, force } => {
            if !force && !output.is_json() {
                print!("Delete note '{}'? [y/N] ", note);
                use std::io::Write;
                std::io::stdout().flush()?;

                let mut input = String::new();
                std::io::stdin().read_line(&mut input)?;

                if !input.trim().eq_ignore_ascii_case("y") {
                    output.success("Cancelled");
                    return Ok(());
                }
            }

            if service.delete(&note)? {
                output.success(&format!("Deleted note: {}", note));
            } else {
                output.error(&format!("Note not found: {}", note));
            }
        }

        NoteCommands::List {
            note_type,
            tag,
            sort,
            limit,
            offset,
        } => {
            let filter = NoteFilter {
                note_type,
                tag,
                ..Default::default()
            };

            let sort_order = match sort.as_str() {
                "created" => SortOrder::CreatedDesc,
                "title" => SortOrder::TitleAsc,
                _ => SortOrder::UpdatedDesc,
            };

            let result = service.list(filter, sort_order, limit, offset)?;

            if output.is_json() {
                output.paginated(&result.notes, result.total, limit, offset);
            } else {
                println!("Notes ({} total):\n", result.total);

                for note in &result.notes {
                    println!(
                        "  {} - {}",
                        note.slug,
                        note.title
                    );
                    if !note.tags.is_empty() {
                        let tags: Vec<String> = note.tags.iter().map(|t| format!("#{}", t)).collect();
                        println!("    {}", tags.join(" "));
                    }
                }
            }
        }

        NoteCommands::Update {
            note,
            title,
            content,
            note_type,
            add_tag,
            remove_tag,
        } => {
            let request = UpdateNoteRequest {
                title,
                content,
                note_type: note_type.and_then(|t| t.parse().ok()),
                add_tags: add_tag,
                remove_tags: remove_tag,
            };

            let updated = service.update(&note, request)?;

            if output.is_json() {
                output.data(&serde_json::json!({
                    "id": updated.meta.id.to_string(),
                    "title": updated.meta.title,
                    "slug": updated.meta.slug.to_string()
                }));
            } else {
                output.success(&format!("Updated note: {}", updated.meta.slug));
            }
        }
    }

    Ok(())
}

fn get_content(
    inline: Option<String>,
    stdin: bool,
    file: Option<PathBuf>,
) -> Result<String> {
    if let Some(content) = inline {
        return Ok(content);
    }

    if stdin {
        let mut content = String::new();
        io::stdin().read_to_string(&mut content)?;
        return Ok(content);
    }

    if let Some(path) = file {
        return Ok(std::fs::read_to_string(path)?);
    }

    // Default empty content
    Ok(String::new())
}
