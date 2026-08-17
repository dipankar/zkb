//! JSON output formatting

use serde::Serialize;

pub struct JsonOutput;

impl JsonOutput {
    /// Output data as JSON
    pub fn print<T: Serialize>(data: &T) {
        if let Ok(json) = serde_json::to_string_pretty(data) {
            println!("{}", json);
        }
    }

    /// Output wrapped response
    pub fn response<T: Serialize>(success: bool, data: Option<&T>, error: Option<&str>) {
        let response = serde_json::json!({
            "success": success,
            "data": data,
            "error": error.map(|e| serde_json::json!({"message": e}))
        });

        if let Ok(json) = serde_json::to_string_pretty(&response) {
            println!("{}", json);
        }
    }
}
