//! Output formatting

mod human;
mod json;

use crate::cli::OutputFormat;

pub use human::HumanOutput;
pub use json::JsonOutput;

/// Output handler
pub struct Output {
    format: OutputFormat,
}

impl Output {
    pub fn new(format: OutputFormat) -> Self {
        Self { format }
    }

    pub fn is_json(&self) -> bool {
        matches!(self.format, OutputFormat::Json)
    }

    /// Print success message
    pub fn success(&self, message: &str) {
        match self.format {
            OutputFormat::Human => println!("{}", message),
            OutputFormat::Json => {
                println!(
                    "{}",
                    serde_json::json!({
                        "success": true,
                        "message": message
                    })
                );
            }
        }
    }

    /// Print error message
    pub fn error(&self, message: &str) {
        match self.format {
            OutputFormat::Human => eprintln!("Error: {}", message),
            OutputFormat::Json => {
                println!(
                    "{}",
                    serde_json::json!({
                        "success": false,
                        "error": {
                            "message": message
                        }
                    })
                );
            }
        }
    }

    /// Print data as JSON or formatted
    pub fn data<T: serde::Serialize>(&self, data: &T) {
        match self.format {
            OutputFormat::Human => {
                // Human format handled by caller
            }
            OutputFormat::Json => {
                println!(
                    "{}",
                    serde_json::json!({
                        "success": true,
                        "data": data
                    })
                );
            }
        }
    }

    /// Print data with pagination info
    pub fn paginated<T: serde::Serialize>(
        &self,
        data: &T,
        total: u64,
        limit: usize,
        offset: usize,
    ) {
        match self.format {
            OutputFormat::Human => {
                // Human format handled by caller
            }
            OutputFormat::Json => {
                println!(
                    "{}",
                    serde_json::json!({
                        "success": true,
                        "data": data,
                        "meta": {
                            "total": total,
                            "limit": limit,
                            "offset": offset,
                            "has_more": offset + limit < total as usize
                        }
                    })
                );
            }
        }
    }
}
