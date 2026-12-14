//! Tenant management commands

use anyhow::Result;

use zkb_lib::zkb_storage::TenantRegistry;

use crate::cli::TenantCommands;
use crate::output::Output;

pub fn run(registry: &TenantRegistry, action: TenantCommands, output: &Output) -> Result<()> {
    match action {
        TenantCommands::Create { name, description } => {
            let tenant = registry.create_tenant(&name, description.as_deref())?;

            if output.is_json() {
                output.data(&serde_json::json!({
                    "id": tenant.id,
                    "name": tenant.name,
                    "description": tenant.description,
                    "created_at": tenant.created_at,
                }));
            } else {
                output.success(&format!("Created tenant: {}", tenant.name));
                if let Some(desc) = &tenant.description {
                    println!("  Description: {}", desc);
                }
                println!("  Vault path: {}", registry.vault_path(&name).display());
            }
        }

        TenantCommands::List => {
            let tenants = registry.list_tenants()?;

            if output.is_json() {
                output.data(&tenants);
            } else if tenants.is_empty() {
                println!("No tenants. Create one with: zkb tenant create <name>");
            } else {
                println!("{:<20} {:<24} {}", "NAME", "CREATED", "DESCRIPTION");
                println!("{}", "-".repeat(70));
                for t in &tenants {
                    let desc = t.description.as_deref().unwrap_or("");
                    let created = &t.created_at[..19]; // trim timezone
                    println!("{:<20} {:<24} {}", t.name, created, desc);
                }
                println!("\n{} tenant(s)", tenants.len());
            }
        }

        TenantCommands::Info { name } => {
            let tenant = registry.get_tenant(&name)?.ok_or_else(|| {
                crate::error::CliError::new(
                    crate::error::Exit::NotFound,
                    "tenant_not_found",
                    format!("Tenant not found: {}", name),
                )
            })?;

            if output.is_json() {
                output.data(&tenant);
            } else {
                println!("Tenant: {}", tenant.name);
                println!("  ID: {}", tenant.id);
                if let Some(desc) = &tenant.description {
                    println!("  Description: {}", desc);
                }
                println!("  Created: {}", tenant.created_at);
                if let Some(accessed) = &tenant.last_accessed {
                    println!("  Last accessed: {}", accessed);
                }
                if let Some(backup) = &tenant.last_backup {
                    println!("  Last backup: {}", backup);
                }
                if let Some(url) = &tenant.backup_url {
                    println!("  Backup URL: {}", url);
                }
                println!("  Vault path: {}", registry.vault_path(&name).display());
            }
        }

        TenantCommands::Delete { name, force } => {
            registry.delete_tenant(&name, force)?;

            if force {
                output.success(&format!("Deleted tenant '{}' and all data", name));
            } else {
                output.success(&format!(
                    "Removed tenant '{}' from registry (data preserved)",
                    name
                ));
            }
        }
    }

    Ok(())
}
