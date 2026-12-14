//! Error contract for the CLI: stable error codes and exit codes.
//!
//! Every failure ends the process through [`report`]. In JSON mode it prints a
//! single object on stderr:
//!
//! ```json
//! {"success": false, "error": {"code": "note_not_found", "message": "...", "hint": "..."}}
//! ```
//!
//! and exits with one of the [`Exit`] codes. Nothing is written to stdout on
//! failure, so stdout only ever carries a successful result.

use std::fmt;

use zkb_lib::Error as LibError;
use zkb_lib::zkb_backup::{BackupError, object_store};
use zkb_lib::zkb_core::CoreError;
use zkb_lib::zkb_git::GitError;
use zkb_lib::zkb_notes::NotesError;
use zkb_lib::zkb_search::SearchError;
use zkb_lib::zkb_storage::StorageError;
use zkb_lib::zkb_storage::rusqlite;
use zkb_lib::zkb_synthesis::SynthesisError;

/// Process exit codes. Documented in `documentation/docs/cli/index.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exit {
    /// General / unexpected error (database, I/O, conflicts).
    General = 1,
    /// Invalid arguments or input (bad flag value, invalid slug, ...).
    Usage = 2,
    /// Setup or configuration problem: no tenant given, unknown tenant,
    /// uninitialised vault, S3 credentials/configuration.
    Config = 3,
    /// The note, template, tag, attachment or backup does not exist.
    NotFound = 4,
    /// The vault is busy: another process holds the write lock or the
    /// database lock. Safe to retry after a short wait.
    Busy = 5,
    /// Network or remote-storage failure (S3 backup/restore), after retries.
    Network = 6,
}

/// A classified error, ready to print.
#[derive(Debug, Clone)]
pub struct CliError {
    pub exit: Exit,
    pub code: &'static str,
    pub message: String,
    pub hint: Option<String>,
}

impl CliError {
    pub fn new(exit: Exit, code: &'static str, message: impl Into<String>) -> Self {
        Self {
            exit,
            code,
            message: message.into(),
            hint: None,
        }
    }

    pub fn with_hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    pub fn not_found(what: &str, id: &str) -> Self {
        let code = match what {
            "note" => "note_not_found",
            "template" => "template_not_found",
            "tag" => "tag_not_found",
            "attachment" => "attachment_not_found",
            _ => "not_found",
        };
        let mut cap = what.to_string();
        if let Some(first) = cap.get_mut(0..1) {
            first.make_ascii_uppercase();
        }
        Self::new(Exit::NotFound, code, format!("{cap} not found: {id}"))
    }

    pub fn usage(message: impl Into<String>) -> Self {
        Self::new(Exit::Usage, "invalid_input", message)
    }

    pub fn to_json(&self) -> serde_json::Value {
        let mut error = serde_json::json!({
            "code": self.code,
            "message": self.message,
        });
        if let Some(hint) = &self.hint {
            error["hint"] = serde_json::Value::String(hint.clone());
        }
        serde_json::json!({ "success": false, "error": error })
    }
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for CliError {}

/// Classify an error returned by a command into the CLI contract.
///
/// Walks the `anyhow` context chain looking for the first typed error it
/// recognises; the message keeps the full chain (`context: cause`).
pub fn classify(err: &anyhow::Error) -> CliError {
    let message = chain_message(err);
    for cause in err.chain() {
        if let Some(e) = cause.downcast_ref::<CliError>() {
            return e.clone();
        }
        let found = if let Some(e) = cause.downcast_ref::<LibError>() {
            Some(lib(e))
        } else if let Some(e) = cause.downcast_ref::<StorageError>() {
            Some(storage(e))
        } else if let Some(e) = cause.downcast_ref::<NotesError>() {
            Some(notes(e))
        } else if let Some(e) = cause.downcast_ref::<SearchError>() {
            Some(search(e))
        } else if let Some(e) = cause.downcast_ref::<SynthesisError>() {
            Some(synthesis(e))
        } else if let Some(e) = cause.downcast_ref::<CoreError>() {
            Some(core(e))
        } else if let Some(e) = cause.downcast_ref::<GitError>() {
            Some(git(e))
        } else if let Some(e) = cause.downcast_ref::<BackupError>() {
            Some(backup(e))
        } else if let Some(e) = cause.downcast_ref::<object_store::Error>() {
            Some(remote(e))
        } else if let Some(e) = cause.downcast_ref::<rusqlite::Error>() {
            Some(sqlite(e))
        } else {
            cause
                .downcast_ref::<std::io::Error>()
                .map(|_| Kind(Exit::General, "io_error", None))
        };
        if let Some(Kind(exit, code, hint)) = found {
            return CliError {
                exit,
                code,
                message,
                hint: hint.map(str::to_string),
            };
        }
    }
    CliError::new(Exit::General, "error", message)
}

/// `context: cause: cause...`, skipping causes whose text the previous
/// message already includes (many error types embed their source in their
/// own `Display`, which would otherwise repeat the same text several times).
fn chain_message(err: &anyhow::Error) -> String {
    let mut message = String::new();
    for cause in err.chain() {
        let text = cause.to_string();
        if message.contains(&text) {
            continue;
        }
        if !message.is_empty() {
            message.push_str(": ");
        }
        message.push_str(&text);
    }
    message
}

struct Kind(Exit, &'static str, Option<&'static str>);

const HINT_TENANT: &str = "list tenants with `zkb tenant list`, create one with `zkb tenant create <name>`, then pass `-T <name>` or set ZKB_TENANT";
const HINT_LOCKED: &str = "another zkb process is writing to this vault; retry in a moment";
const HINT_DRIFT: &str = "inspect with `zkb sync-mirror`, then reconcile with `--strategy overwrite` or `--strategy import`";

fn lib(e: &LibError) -> Kind {
    match e {
        LibError::VaultRequired => Kind(Exit::Config, "tenant_required", Some(HINT_TENANT)),
        LibError::NoteNotFound { .. } => Kind(Exit::NotFound, "note_not_found", None),
        LibError::TemplateNotFound { .. } => Kind(Exit::NotFound, "template_not_found", None),
        LibError::Core(e) => core(e),
        LibError::Storage(e) => storage(e),
        LibError::Notes(e) => notes(e),
        LibError::Search(e) => search(e),
        LibError::Synthesis(e) => synthesis(e),
        LibError::Git(e) => git(e),
        LibError::Io(_) => Kind(Exit::General, "io_error", None),
        LibError::Serde(_) => Kind(Exit::General, "serialization_error", None),
        LibError::Skills(_) | LibError::Templates(_) => Kind(Exit::General, "error", None),
    }
}

fn storage(e: &StorageError) -> Kind {
    match e {
        StorageError::NoteNotFound(_) => Kind(Exit::NotFound, "note_not_found", None),
        StorageError::ContentNotFound(_) => Kind(Exit::NotFound, "not_found", None),
        StorageError::TenantNotFound(_) => {
            Kind(Exit::Config, "tenant_not_found", Some(HINT_TENANT))
        }
        StorageError::NotInitialized => Kind(
            Exit::Config,
            "vault_not_initialized",
            Some("create the tenant with `zkb tenant create <name>`"),
        ),
        StorageError::VaultLocked { .. } => Kind(Exit::Busy, "vault_locked", Some(HINT_LOCKED)),
        StorageError::MirrorDrift { .. } => Kind(Exit::General, "mirror_drift", Some(HINT_DRIFT)),
        StorageError::DuplicateSlug(_) => Kind(
            Exit::General,
            "already_exists",
            Some("pick a different title or pass an explicit slug"),
        ),
        StorageError::AlreadyExists(_) | StorageError::TenantAlreadyExists(_) => {
            Kind(Exit::General, "already_exists", None)
        }
        StorageError::InvalidTenantName(_) | StorageError::InvalidPath(_) => {
            Kind(Exit::Usage, "invalid_input", None)
        }
        StorageError::Migration(_) => Kind(Exit::Config, "migration_error", None),
        StorageError::Database(e) => sqlite(e),
        StorageError::Io(_) => Kind(Exit::General, "io_error", None),
        StorageError::Serialization(_) => Kind(Exit::General, "serialization_error", None),
    }
}

fn notes(e: &NotesError) -> Kind {
    match e {
        NotesError::Storage(e) => storage(e),
        NotesError::NoteNotFound(_) => Kind(Exit::NotFound, "note_not_found", None),
        NotesError::TemplateNotFound(_) => Kind(Exit::NotFound, "template_not_found", None),
        NotesError::SequenceNotFound(_) | NotesError::NotFound(_) => {
            Kind(Exit::NotFound, "not_found", None)
        }
        NotesError::DuplicateSlug(_) => Kind(
            Exit::General,
            "already_exists",
            Some("pick a different title or pass an explicit slug"),
        ),
        NotesError::InvalidInput(_) => Kind(Exit::Usage, "invalid_input", None),
        NotesError::Database(e) => sqlite(e),
        NotesError::Io(_) => Kind(Exit::General, "io_error", None),
        NotesError::Serialization(_) => Kind(Exit::General, "serialization_error", None),
    }
}

fn search(e: &SearchError) -> Kind {
    match e {
        SearchError::Storage(e) => storage(e),
        SearchError::NoteNotFound(_) => Kind(Exit::NotFound, "note_not_found", None),
        SearchError::Database(e) => sqlite(e),
    }
}

fn synthesis(e: &SynthesisError) -> Kind {
    match e {
        SynthesisError::Storage(e) => storage(e),
        SynthesisError::NoteNotFound(_) => Kind(Exit::NotFound, "note_not_found", None),
        SynthesisError::Database(e) => sqlite(e),
    }
}

fn core(e: &CoreError) -> Kind {
    match e {
        CoreError::NoteNotFound(_) => Kind(Exit::NotFound, "note_not_found", None),
        CoreError::InvalidNoteId(_)
        | CoreError::InvalidSlug(_)
        | CoreError::InvalidContentHash(_)
        | CoreError::ParseError(_) => Kind(Exit::Usage, "invalid_input", None),
        CoreError::SerializationError(_) => Kind(Exit::General, "serialization_error", None),
        CoreError::Backend(_) => Kind(Exit::General, "database_error", None),
    }
}

fn git(e: &GitError) -> Kind {
    match e {
        GitError::Storage(e) => storage(e),
        GitError::Notes(e) => notes(e),
        GitError::NotAGitRepo(_) => Kind(
            Exit::Config,
            "not_a_git_repo",
            Some("run `git init` in the vault directory first"),
        ),
        GitError::ConflictMarkers { .. } | GitError::ConflictsAborted { .. } => Kind(
            Exit::General,
            "git_conflict",
            Some("resolve the conflict markers in the listed files, then rerun"),
        ),
        GitError::InvalidStrategy(_) => Kind(Exit::Usage, "invalid_input", None),
        GitError::Git2(_) => Kind(Exit::General, "git_error", None),
        GitError::Io(_) => Kind(Exit::General, "io_error", None),
        GitError::Serialization(_) => Kind(Exit::General, "serialization_error", None),
    }
}

fn backup(e: &BackupError) -> Kind {
    match e {
        BackupError::Storage(e) => storage(e),
        BackupError::Database(e) => sqlite(e),
        BackupError::ObjectStore(e) => remote(e),
        BackupError::Config(_) => Kind(
            Exit::Config,
            "backup_config_error",
            Some("check the bucket, region, endpoint and AWS_* credential environment variables"),
        ),
        BackupError::Integrity(_) => Kind(Exit::General, "backup_integrity_error", None),
        BackupError::Io(_) => Kind(Exit::General, "io_error", None),
        BackupError::Backup(_) | BackupError::Restore(_) => {
            Kind(Exit::General, "backup_error", None)
        }
        BackupError::Serialization(_) => Kind(Exit::General, "serialization_error", None),
    }
}

fn remote(e: &object_store::Error) -> Kind {
    use object_store::Error as O;
    match e {
        O::NotFound { .. } => Kind(Exit::NotFound, "backup_not_found", None),
        O::PermissionDenied { .. } | O::Unauthenticated { .. } => Kind(
            Exit::Config,
            "remote_auth_error",
            Some("check AWS_ACCESS_KEY_ID / AWS_SECRET_ACCESS_KEY and bucket permissions"),
        ),
        O::UnknownConfigurationKey { .. } => Kind(Exit::Config, "backup_config_error", None),
        // Transport failures, timeouts and 5xx responses surface as `Generic`
        // after object_store's own retries are exhausted.
        O::Generic { .. } => Kind(
            Exit::Network,
            "remote_error",
            Some("check the endpoint and network; transient failures were already retried"),
        ),
        _ => Kind(Exit::General, "remote_error", None),
    }
}

fn sqlite(e: &rusqlite::Error) -> Kind {
    use rusqlite::ErrorCode as C;
    match e.sqlite_error_code() {
        Some(C::DatabaseBusy) | Some(C::DatabaseLocked) => {
            Kind(Exit::Busy, "database_busy", Some(HINT_LOCKED))
        }
        _ => Kind(Exit::General, "database_error", None),
    }
}

/// Print `err` according to the output mode and return its exit code.
pub fn report(err: &CliError, json: bool) -> i32 {
    if json {
        eprintln!("{}", err.to_json());
    } else {
        eprintln!("Error: {}", err.message);
        if let Some(hint) = &err.hint {
            eprintln!("Hint: {hint}");
        }
    }
    err.exit as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_errors_map_to_documented_exit_codes() {
        let cases: Vec<(anyhow::Error, Exit, &str)> = vec![
            (
                StorageError::TenantNotFound("x".into()).into(),
                Exit::Config,
                "tenant_not_found",
            ),
            (
                StorageError::VaultLocked {
                    path: "/v/.zkb/vault.lock".into(),
                }
                .into(),
                Exit::Busy,
                "vault_locked",
            ),
            (
                NotesError::NoteNotFound("n".into()).into(),
                Exit::NotFound,
                "note_not_found",
            ),
            (
                NotesError::InvalidInput("bad".into()).into(),
                Exit::Usage,
                "invalid_input",
            ),
            (
                LibError::Notes(NotesError::Storage(StorageError::VaultLocked {
                    path: "/v".into(),
                }))
                .into(),
                Exit::Busy,
                "vault_locked",
            ),
            (
                LibError::NoteNotFound { slug: "n".into() }.into(),
                Exit::NotFound,
                "note_not_found",
            ),
            (
                BackupError::Config("no region".into()).into(),
                Exit::Config,
                "backup_config_error",
            ),
            (anyhow::anyhow!("something odd"), Exit::General, "error"),
        ];
        for (err, exit, code) in cases {
            let c = classify(&err);
            assert_eq!((c.exit, c.code), (exit, code), "{err:#}");
        }
    }

    #[test]
    fn context_is_kept_in_message_and_type_still_found() {
        use anyhow::Context;
        let err = Err::<(), _>(StorageError::TenantNotFound("acme".into()))
            .context("opening tenant 'acme'")
            .unwrap_err();
        let c = classify(&err);
        assert_eq!(c.exit, Exit::Config);
        assert!(
            c.message.starts_with("opening tenant 'acme': "),
            "{}",
            c.message
        );
        assert!(c.hint.is_some());
    }

    #[test]
    fn sqlite_busy_is_retryable() {
        let busy = rusqlite::Error::SqliteFailure(
            rusqlite::ffi::Error::new(5), // SQLITE_BUSY
            Some("database is locked".into()),
        );
        let c = classify(&StorageError::Database(busy).into());
        assert_eq!(c.exit, Exit::Busy);
    }

    #[test]
    fn json_shape_is_stable() {
        let e = CliError::not_found("note", "abc").with_hint("h");
        assert_eq!(
            e.to_json(),
            serde_json::json!({
                "success": false,
                "error": {"code": "note_not_found", "message": "Note not found: abc", "hint": "h"}
            })
        );
        let e = CliError::usage("bad");
        assert!(e.to_json()["error"].get("hint").is_none());
        assert_eq!(e.exit as i32, 2);
    }
}
