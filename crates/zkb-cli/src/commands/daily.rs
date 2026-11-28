//! `zkb -T <tenant> daily` — thin adapter over `zkb_lib::actions::daily`.

use anyhow::Result;

use zkb_lib::actions::{self, DailyArgs};
use zkb_lib::zkb_storage::Vault;

use crate::output::Output;

pub fn run(
    vault: &Vault,
    date: Option<&str>,
    create: bool,
    template: Option<&str>,
    output: &Output,
) -> Result<()> {
    let result = actions::daily(
        vault,
        DailyArgs {
            date: date.map(String::from),
            template: template.map(String::from),
            create,
        },
    )?;

    match result.daily {
        Some(daily) => {
            if output.is_json() {
                output.data(&daily);
            } else {
                println!("Daily note for {}:", daily.date);
                println!("  Title: {}", daily.title);
                println!("  Slug: {}", daily.slug);
            }
        }
        None => {
            if output.is_json() {
                output.data(&serde_json::Value::Null);
            } else {
                let date_str = date.unwrap_or("today");
                println!(
                    "No daily note for {}. Use --create to create one.",
                    date_str
                );
            }
        }
    }

    Ok(())
}
