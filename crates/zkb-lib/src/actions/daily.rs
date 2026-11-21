//! Daily-note action — get-or-create today's (or any specific date's) daily note.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use zkb_notes::daily::{DailyNote, DailyService};

use crate::{Error, Result, Zkb};

#[derive(Debug, Clone, Default, Deserialize)]
pub struct DailyArgs {
    /// `YYYY-MM-DD`. Defaults to today (local time).
    pub date: Option<String>,
    /// User template name to apply if the note is being created.
    pub template: Option<String>,
    /// Create the note if it doesn't already exist.
    #[serde(default)]
    pub create: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct DailyOutput {
    pub daily: Option<DailyNote>,
}

pub fn daily(vault: &zkb_storage::Vault, args: DailyArgs) -> Result<DailyOutput> {
    let date = args
        .date
        .as_deref()
        .map(|s| {
            NaiveDate::parse_from_str(s, "%Y-%m-%d").map_err(|e| {
                Error::Notes(zkb_notes::NotesError::InvalidInput(format!(
                    "bad date '{}': {}",
                    s, e
                )))
            })
        })
        .transpose()?;
    let daily = DailyService::new(vault).get_or_create(
        date,
        args.template.as_deref(),
        args.create,
    )?;
    Ok(DailyOutput { daily })
}
