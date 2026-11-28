//! `zkb -T <tenant> note …` — thin adapter over the `actions::note_*` family.
//!
//! `Edit` is the only subcommand that doesn't have a direct action equivalent
//! (it spawns `$EDITOR` interactively); it composes `note_get` + `note_update`.

use std::io::{self, Read};
use std::path::PathBuf;

use anyhow::Result;

use zkb_lib::actions::{
    self, NoteCreateArgs, NoteDeleteArgs, NoteGetArgs, NoteListArgs, NoteUpdateArgs,
};
use zkb_lib::zkb_storage::Vault;

use crate::cli::NoteCommands;
use crate::output::{HumanOutput, Output};

pub fn run(vault: &Vault, action: NoteCommands, output: &Output) -> Result<()> {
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
                .map(|s| zkb_lib::zkb_core::SourceMetadata::parse_authors(&s))
                .unwrap_or_default();

            let result = actions::note_create(
                vault,
                NoteCreateArgs {
                    title,
                    content,
                    tags: tag,
                    note_type: Some(note_type),
                    source_url,
                    source_authors: authors,
                    ..Default::default()
                },
            )?;

            if output.is_json() {
                output.data(&result);
            } else {
                output.success(&format!("Created note: {} ({})", result.title, result.slug));
                for w in &result.warnings {
                    eprintln!("  warning: {}", w);
                }
            }
        }

        NoteCommands::Show { note, meta } => {
            match actions::note_get(
                vault,
                NoteGetArgs {
                    identifier: note.clone(),
                },
            ) {
                Ok(n) => {
                    if output.is_json() {
                        output.data(&n);
                    } else {
                        HumanOutput::note_header(&n.title, &n.slug);
                        if meta {
                            HumanOutput::stat("Type", n.note_type);
                            HumanOutput::stat("Created", &n.created_at);
                            HumanOutput::stat("Updated", &n.updated_at);
                            println!();
                        }
                        HumanOutput::tags(&n.tags);
                        if !n.tags.is_empty() {
                            println!();
                        }
                        println!("{}", n.content);
                    }
                }
                Err(_) => output.error(&format!("Note not found: {}", note)),
            }
        }

        NoteCommands::Edit { note } => {
            let n = match actions::note_get(
                vault,
                NoteGetArgs {
                    identifier: note.clone(),
                },
            ) {
                Ok(n) => n,
                Err(_) => {
                    output.error(&format!("Note not found: {}", note));
                    return Ok(());
                }
            };

            let editor = resolve_editor()?;
            let temp_path = std::env::temp_dir().join(format!("zkb-{}.md", n.slug));
            std::fs::write(&temp_path, &n.content)?;

            let status = std::process::Command::new(&editor)
                .arg(&temp_path)
                .status()?;

            if status.success() {
                let new_content = std::fs::read_to_string(&temp_path)?;
                if new_content != n.content {
                    actions::note_update(
                        vault,
                        NoteUpdateArgs {
                            identifier: note,
                            content: Some(new_content),
                            ..Default::default()
                        },
                    )?;
                    output.success("Note updated");
                } else {
                    output.success("No changes made");
                }
            }

            std::fs::remove_file(&temp_path).ok();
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

            let result = actions::note_delete(
                vault,
                NoteDeleteArgs {
                    identifier: note.clone(),
                },
            )?;
            if result.deleted {
                output.success(&format!("Deleted note: {}", note));
            } else {
                output.error(&format!("Note not found: {}", note));
            }
        }

        NoteCommands::List {
            note_type,
            tag,
            sort: _sort,
            limit,
            offset,
        } => {
            // Note: action layer applies a single sort order today (UpdatedDesc).
            // CLI-only sort variants stay TODO; common case covered.
            let result = actions::note_list(
                vault,
                NoteListArgs {
                    note_type,
                    tag,
                    limit,
                    offset,
                },
            )?;

            if output.is_json() {
                output.paginated(&result.notes, result.total, limit, offset);
            } else {
                println!("Notes ({} total):\n", result.total);
                for note in &result.notes {
                    println!("  {} - {}", note.slug, note.title);
                    if !note.tags.is_empty() {
                        let tags: Vec<String> =
                            note.tags.iter().map(|t| format!("#{}", t)).collect();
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
            let result = actions::note_update(
                vault,
                NoteUpdateArgs {
                    identifier: note,
                    title,
                    content,
                    note_type,
                    add_tags: add_tag,
                    remove_tags: remove_tag,
                },
            )?;
            if output.is_json() {
                output.data(&result);
            } else {
                output.success(&format!("Updated note: {}", result.slug));
            }
        }
    }

    Ok(())
}

fn get_content(inline: Option<String>, stdin: bool, file: Option<PathBuf>) -> Result<String> {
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
    Ok(String::new())
}

/// Resolve and validate the `$EDITOR` environment variable.
///
/// Rejects path traversal and shell metacharacters to mitigate
/// command-injection risks from a compromised environment.
fn resolve_editor() -> Result<std::path::PathBuf> {
    let editor = std::env::var("EDITOR").unwrap_or_else(|_| "vim".to_string());

    // Reject path traversal
    if editor.contains("..") {
        anyhow::bail!("EDITOR contains path traversal (..)");
    }

    // Reject common shell metacharacters
    const FORBIDDEN: &[char] = &[';', '|', '&', '$', '`', '\n', '\r'];
    if editor.chars().any(|c| FORBIDDEN.contains(&c)) {
        anyhow::bail!("EDITOR contains forbidden shell metacharacters");
    }

    let path = std::path::PathBuf::from(&editor);

    // If it looks like an absolute or relative path, verify it exists.
    if editor.contains('/') || editor.contains('\\') {
        if !path.exists() {
            anyhow::bail!("EDITOR executable not found: {}", editor);
        }
        return Ok(path);
    }

    // Bare name (e.g. "vim", "nano") — let the OS resolve it via PATH.
    Ok(path)
}
