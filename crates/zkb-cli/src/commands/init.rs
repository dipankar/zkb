//! Init command

use std::path::Path;

use anyhow::Result;

use zkb_lib::zkb_storage::{Vault, VaultConfig};

use crate::output::Output;

pub fn run(path: &Path, output: &Output) -> Result<()> {
    let config = VaultConfig::default();

    match Vault::init(path, config) {
        Ok(_) => {
            if output.is_json() {
                output.data(&serde_json::json!({
                    "path": path.display().to_string()
                }));
            } else {
                output.success(&format!(
                    "Initialized knowledge base at {}",
                    path.display()
                ));
            }
            Ok(())
        }
        Err(e) => {
            output.error(&e.to_string());
            Err(anyhow::anyhow!(e))
        }
    }
}
