//! Daily notes command

use anyhow::Result;
use chrono::NaiveDate;

use zkb_ops::daily::DailyService;
use zkb_storage::Vault;

use crate::output::Output;

pub fn run(
    vault: &Vault,
    date: Option<&str>,
    create: bool,
    template: Option<&str>,
    output: &Output,
) -> Result<()> {
    let service = DailyService::new(vault);

    let parsed_date = date
        .map(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d"))
        .transpose()?;

    let result = service.get_or_create(parsed_date, template, create)?;

    match result {
        Some(daily) => {
            if output.is_json() {
                output.data(&serde_json::json!({
                    "date": daily.date,
                    "note_id": daily.note_id,
                    "slug": daily.slug,
                    "title": daily.title
                }));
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
                println!("No daily note for {}. Use --create to create one.", date_str);
            }
        }
    }

    Ok(())
}
