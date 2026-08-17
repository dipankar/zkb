//! Init command

use std::path::Path;

use anyhow::Result;

use zkb_storage::{Vault, VaultConfig};

use crate::output::Output;

pub fn run(path: &Path, with_files: bool, output: &Output) -> Result<()> {
    let config = VaultConfig {
        with_files,
        ..Default::default()
    };

    match Vault::init(path, config) {
        Ok(_) => {
            if output.is_json() {
                output.data(&serde_json::json!({
                    "path": path.display().to_string(),
                    "with_files": with_files
                }));
            } else {
                output.success(&format!(
                    "Initialized knowledge base at {}",
                    path.display()
                ));
                if with_files {
                    println!("  Created notes/ and attachments/ directories");
                }
            }
            Ok(())
        }
        Err(e) => {
            output.error(&e.to_string());
            Err(anyhow::anyhow!(e))
        }
    }
}
