//! Backup and restore commands

use anyhow::Result;

use zkb_lib::zkb_backup::{BackupService, S3Config, parse_s3_url};
use zkb_lib::zkb_storage::{TenantRegistry, Vault};

use crate::cli::BackupCommands;
use crate::output::Output;

pub async fn run(
    vault: &Vault,
    tenant_name: &str,
    registry: &TenantRegistry,
    action: BackupCommands,
    output: &Output,
) -> Result<()> {
    match action {
        BackupCommands::Create {
            s3_bucket,
            s3_endpoint,
            s3_prefix,
            s3_region,
        } => {
            let config = S3Config {
                bucket: s3_bucket,
                endpoint: s3_endpoint,
                region: s3_region,
                prefix: s3_prefix,
            };

            let service = BackupService::new(&config)?;
            let result = service.backup(vault, tenant_name).await?;

            // Update registry with backup info
            registry.update_backup_metadata(tenant_name, &result.path)?;

            if output.is_json() {
                output.data(&serde_json::json!({
                    "path": result.path,
                    "size_bytes": result.size_bytes,
                    "timestamp": result.timestamp,
                    "note_count": result.note_count,
                    "checksum": result.checksum,
                }));
            } else {
                output.success(&format!("Backup created: {}", result.path));
                println!("  Size: {} bytes (compressed)", result.size_bytes);
                println!("  Notes: {}", result.note_count);
                println!("  Checksum: {}", &result.checksum[..16]);
            }
        }

        BackupCommands::Restore {
            from,
            s3_endpoint,
            s3_region,
        } => {
            let (bucket, key) = parse_s3_url(&from).ok_or_else(|| {
                anyhow::anyhow!("Invalid S3 URL: {}. Expected s3://bucket/key", from)
            })?;

            let config = S3Config {
                bucket,
                endpoint: s3_endpoint,
                region: s3_region,
                prefix: None,
            };

            let service = BackupService::new(&config)?;

            // Get the db path from the vault directory
            let db_path = registry.vault_path(tenant_name).join(".zkb").join("zkb.db");

            // Note: we pass the vault path, not the open vault - restore replaces the file
            service.restore(&db_path, &key).await?;

            output.success(&format!("Restored tenant '{}' from {}", tenant_name, from));
        }

        BackupCommands::List {
            s3_bucket,
            s3_endpoint,
            s3_prefix,
            s3_region,
        } => {
            let config = S3Config {
                bucket: s3_bucket,
                endpoint: s3_endpoint,
                region: s3_region,
                prefix: s3_prefix,
            };

            let service = BackupService::new(&config)?;
            let entries = service.list_backups(tenant_name).await?;

            if output.is_json() {
                output.data(&entries);
            } else if entries.is_empty() {
                println!("No backups found for tenant '{}'.", tenant_name);
            } else {
                println!("{:<50} {:>12} {}", "PATH", "SIZE", "MODIFIED");
                println!("{}", "-".repeat(80));
                for e in &entries {
                    let size = if e.size_bytes > 1_000_000 {
                        format!("{:.1} MB", e.size_bytes as f64 / 1_000_000.0)
                    } else {
                        format!("{:.1} KB", e.size_bytes as f64 / 1_000.0)
                    };
                    let modified = &e.last_modified[..19];
                    println!("{:<50} {:>12} {}", e.path, size, modified);
                }
                println!("\n{} backup(s)", entries.len());
            }
        }
    }

    Ok(())
}
