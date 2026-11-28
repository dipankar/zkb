//! Attachment actions — upload/download/list pack-file-stored binary attachments.

use serde::{Deserialize, Serialize};

use zkb_notes::attachment::{AttachmentService, AttachmentSummary};

use crate::{Result, Zkb};

#[derive(Debug, Clone, Deserialize)]
pub struct AttachUploadArgs {
    pub filename: String,
    /// Inline bytes. For programmatic use; the CLI typically passes a file path
    /// and reads it on the caller side.
    pub data: Vec<u8>,
    pub note_id: Option<String>,
    pub mime_type: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AttachUploadOutput {
    pub attachment: AttachmentSummary,
}

pub fn attach_upload(
    vault: &zkb_storage::Vault,
    args: AttachUploadArgs,
) -> Result<AttachUploadOutput> {
    let attachment = AttachmentService::new(vault).upload(
        &args.filename,
        &args.data,
        args.note_id.as_deref(),
        args.mime_type.as_deref(),
    )?;
    Ok(AttachUploadOutput { attachment })
}

#[derive(Debug, Clone, Deserialize)]
pub struct AttachDownloadArgs {
    pub id: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct AttachDownloadOutput {
    pub attachment: AttachmentSummary,
    pub data: Vec<u8>,
}

pub fn attach_download(
    vault: &zkb_storage::Vault,
    args: AttachDownloadArgs,
) -> Result<AttachDownloadOutput> {
    let (attachment, data) = AttachmentService::new(vault).download(&args.id)?;
    Ok(AttachDownloadOutput { attachment, data })
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct AttachListArgs {
    pub note_id: Option<String>,
    #[serde(default = "default_limit")]
    pub limit: usize,
    #[serde(default)]
    pub offset: usize,
}

fn default_limit() -> usize {
    50
}

#[derive(Debug, Clone, Serialize)]
pub struct AttachListOutput {
    pub attachments: Vec<AttachmentSummary>,
}

pub fn attach_list(vault: &zkb_storage::Vault, args: AttachListArgs) -> Result<AttachListOutput> {
    let svc = AttachmentService::new(vault);
    let attachments = match args.note_id.as_deref() {
        Some(id) => svc.list_for_note(id)?,
        None => svc.list(args.limit, args.offset)?,
    };
    Ok(AttachListOutput { attachments })
}

#[derive(Debug, Clone, Deserialize)]
pub struct AttachDeleteArgs {
    pub id: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct AttachDeleteOutput {
    pub deleted: bool,
}

pub fn attach_delete(
    vault: &zkb_storage::Vault,
    args: AttachDeleteArgs,
) -> Result<AttachDeleteOutput> {
    let deleted = AttachmentService::new(vault).delete(&args.id)?;
    Ok(AttachDeleteOutput { deleted })
}
