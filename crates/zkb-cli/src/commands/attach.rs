//! `zkb -T <tenant> attach …` — thin adapter over `actions::attach_*`.
//!
//! `Link` / `Unlink` don't have action equivalents (they're rare, low-leverage
//! operations); they fall back to the underlying `AttachmentService`.

use std::path::PathBuf;

use anyhow::Result;
use zkb_lib::actions::{
    self, AttachDeleteArgs, AttachDownloadArgs, AttachListArgs, AttachUploadArgs,
};
use zkb_lib::zkb_notes::AttachmentService;
use zkb_lib::zkb_storage::Vault;

use crate::cli::AttachCommands;
use crate::output::Output;

pub fn run(vault: &Vault, action: AttachCommands, output: &Output) -> Result<()> {
    match action {
        AttachCommands::Upload {
            file,
            note,
            mime_type,
        } => {
            let data = std::fs::read(&file)?;
            let filename = file
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "unnamed".to_string());
            let mime = mime_type.or_else(|| {
                mime_guess::from_path(&file).first().map(|m| m.to_string())
            });

            let result = actions::attach_upload(
                vault,
                AttachUploadArgs {
                    filename: filename.clone(),
                    data,
                    note_id: note,
                    mime_type: mime,
                },
            )?;
            let att = result.attachment;

            if output.is_json() {
                output.data(&att);
            } else {
                output.success(&format!(
                    "Uploaded {} ({} bytes) as {}",
                    filename, att.size_bytes, att.id
                ));
            }
        }

        AttachCommands::Download { id, dest: out_path } => {
            let result = actions::attach_download(vault, AttachDownloadArgs { id })?;
            let dest = out_path.unwrap_or_else(|| PathBuf::from(&result.attachment.filename));
            std::fs::write(&dest, &result.data)?;

            if output.is_json() {
                output.data(&serde_json::json!({
                    "downloaded": true,
                    "filename": result.attachment.filename,
                    "path": dest.to_string_lossy(),
                }));
            } else {
                output.success(&format!(
                    "Downloaded {} to {}",
                    result.attachment.filename,
                    dest.display()
                ));
            }
        }

        AttachCommands::List { note, limit } => {
            let attachments = actions::attach_list(
                vault,
                AttachListArgs {
                    note_id: note,
                    limit,
                    offset: 0,
                },
            )?
            .attachments;

            if output.is_json() {
                output.data(&attachments);
            } else if attachments.is_empty() {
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

        AttachCommands::Link { id, note } => {
            // No action equivalent; direct service call.
            AttachmentService::new(vault).link_to_note(&id, &note)?;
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
            AttachmentService::new(vault).unlink(&id)?;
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

            let result = actions::attach_delete(vault, AttachDeleteArgs { id: id.clone() })?;
            if result.deleted {
                if output.is_json() {
                    output.data(&serde_json::json!({ "deleted": true, "id": id }));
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
