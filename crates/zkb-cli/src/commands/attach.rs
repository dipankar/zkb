//! Attachment command implementations

use std::path::PathBuf;

use anyhow::Result;
use zkb_ops::AttachmentService;
use zkb_storage::Vault;

use crate::cli::AttachCommands;
use crate::output::Output;

pub fn run(vault: &Vault, action: AttachCommands, output: &Output) -> Result<()> {
    let service = AttachmentService::new(vault);

    match action {
        AttachCommands::Upload { file, note, mime_type } => {
            let data = std::fs::read(&file)?;
            let filename = file
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "unnamed".to_string());

            // Auto-detect MIME type if not provided
            let mime = mime_type.or_else(|| {
                mime_guess::from_path(&file)
                    .first()
                    .map(|m| m.to_string())
            });

            let attachment = service.upload(
                &filename,
                &data,
                note.as_deref(),
                mime.as_deref(),
            )?;

            if output.is_json() {
                output.data(&serde_json::json!({
                    "id": attachment.id,
                    "filename": attachment.filename,
                    "mime_type": attachment.mime_type,
                    "size_bytes": attachment.size_bytes,
                    "note_id": attachment.note_id,
                    "created_at": attachment.created_at
                }));
            } else {
                output.success(&format!(
                    "Uploaded {} ({} bytes) as {}",
                    filename,
                    attachment.size_bytes,
                    attachment.id
                ));
            }
        }

        AttachCommands::Download { id, output: out_path } => {
            let (attachment, data) = service.download(&id)?;

            let dest = out_path.unwrap_or_else(|| PathBuf::from(&attachment.filename));
            std::fs::write(&dest, data)?;

            if output.is_json() {
                output.data(&serde_json::json!({
                    "downloaded": true,
                    "filename": attachment.filename,
                    "path": dest.to_string_lossy()
                }));
            } else {
                output.success(&format!(
                    "Downloaded {} to {}",
                    attachment.filename,
                    dest.display()
                ));
            }
        }

        AttachCommands::List { note, limit } => {
            let attachments = if let Some(note_id) = note {
                service.list_for_note(&note_id)?
            } else {
                service.list(limit, 0)?
            };

            if output.is_json() {
                output.data(&attachments);
            } else {
                if attachments.is_empty() {
                    println!("No attachments found");
                } else {
                    println!("Attachments ({}):\n", attachments.len());
                    for att in &attachments {
                        println!(
                            "  {} - {} ({} bytes)",
                            att.id, att.filename, att.size_bytes
                        );
                        if let Some(note_id) = &att.note_id {
                            println!("    Linked to: {}", note_id);
                        }
                    }
                }
            }
        }

        AttachCommands::Link { id, note } => {
            service.link_to_note(&id, &note)?;

            if output.is_json() {
                output.data(&serde_json::json!({
                    "linked": true,
                    "attachment_id": id,
                    "note": note
                }));
            } else {
                output.success(&format!("Linked attachment {} to note {}", id, note));
            }
        }

        AttachCommands::Unlink { id } => {
            service.unlink(&id)?;

            if output.is_json() {
                output.data(&serde_json::json!({
                    "unlinked": true,
                    "attachment_id": id
                }));
            } else {
                output.success(&format!("Unlinked attachment {}", id));
            }
        }

        AttachCommands::Delete { id, force } => {
            if !force && !output.is_json() {
                print!("Delete attachment '{}'? [y/N] ", id);
                use std::io::Write;
                std::io::stdout().flush()?;

                let mut input = String::new();
                std::io::stdin().read_line(&mut input)?;

                if !input.trim().eq_ignore_ascii_case("y") {
                    output.success("Cancelled");
                    return Ok(());
                }
            }

            if service.delete(&id)? {
                if output.is_json() {
                    output.data(&serde_json::json!({
                        "deleted": true,
                        "id": id
                    }));
                } else {
                    output.success(&format!("Deleted attachment {}", id));
                }
            } else {
                output.error(&format!("Attachment not found: {}", id));
            }
        }
    }

    Ok(())
}
