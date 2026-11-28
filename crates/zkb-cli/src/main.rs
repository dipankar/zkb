//! zkb - Zettelkasten Knowledge Base CLI

use anyhow::Result;
use clap::Parser;

mod cli;
mod commands;
mod output;

use cli::{Cli, Commands};
use output::Output;
use zkb_lib::zkb_storage::{TenantRegistry, Vault, resolve_root};

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    // Setup logging
    if cli.verbose {
        tracing_subscriber::fmt()
            .with_env_filter("zkb=debug")
            .init();
    }

    // Create output handler
    let output = Output::new(cli.output);

    // Determine if we need a vault (most commands do)
    let needs_vault = !matches!(
        cli.command,
        Commands::Init { .. }
            | Commands::Tenant { .. }
            | Commands::Skill { .. }
            | Commands::InstallSkill { .. }
            | Commands::Backup { .. }
            | Commands::Mcp { .. }
    );

    // Resolve vault if needed (before moving cli.command)
    let vault = if needs_vault {
        Some(resolve_vault(&cli)?)
    } else {
        None
    };

    // Handle commands
    match cli.command {
        Commands::Init { path } => {
            let init_path = path.unwrap_or_else(|| {
                std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."))
            });
            commands::init::run(&init_path, &output)?;
        }

        Commands::Tenant { action } => {
            let root = resolve_root(cli.root.as_deref())?;
            let registry = TenantRegistry::open(&root)?;
            commands::tenant::run(&registry, action, &output)?;
        }

        Commands::Skill { action } => {
            commands::skill::run(action, &output)?;
        }

        Commands::InstallSkill { force } => {
            commands::skill::install_skill(force, &output)?;
        }

        Commands::Mcp { root } => {
            let mcp_root = root.or(cli.root.clone());
            zkb_lib::zkb_mcp::run_mcp_server(mcp_root)
                .await
                .map_err(|e| anyhow::anyhow!("MCP server error: {}", e))?;
        }

        Commands::Backup { action } => {
            let tenant_name = cli
                .tenant
                .as_ref()
                .ok_or_else(|| anyhow::anyhow!("Backup requires --tenant/-T flag"))?;
            let root = resolve_root(cli.root.as_deref())?;
            let registry = TenantRegistry::open(&root)?;
            let vault = registry.open_vault(tenant_name)?;
            commands::backup::run(&vault, tenant_name, &registry, action, &output).await?;
        }

        // All other commands use the pre-resolved vault
        command => {
            let vault = vault.expect("vault should be resolved");
            dispatch_vault_command(command, vault, &output).await?;
        }
    }

    Ok(())
}

/// Resolve vault from --tenant flag via registry
fn resolve_vault(cli: &Cli) -> Result<Vault> {
    let tenant_name = cli
        .tenant
        .as_ref()
        .ok_or_else(|| anyhow::anyhow!("Required: --tenant/-T <name> or ZKB_TENANT env var"))?;
    let root = resolve_root(cli.root.as_deref())
        .map_err(|e| anyhow::anyhow!("Failed to resolve root: {}", e))?;
    let registry = TenantRegistry::open(&root)
        .map_err(|e| anyhow::anyhow!("Failed to open registry: {}", e))?;
    registry
        .open_vault(tenant_name)
        .map_err(|e| anyhow::anyhow!("Failed to open tenant '{}': {}", tenant_name, e))
}

/// Dispatch commands that require an open vault
async fn dispatch_vault_command(command: Commands, vault: Vault, output: &Output) -> Result<()> {
    match command {
        Commands::Note { action } => {
            commands::note::run(&vault, action, output)?;
        }

        Commands::Search {
            query,
            title_only,
            tag,
            limit,
        } => {
            commands::search::run(&vault, &query, title_only, tag.as_deref(), limit, output)?;
        }

        Commands::Backlinks { note, with_context } => {
            commands::backlinks::run(&vault, &note, with_context, output)?;
        }

        Commands::Graph { action } => {
            commands::graph::run(&vault, action, output)?;
        }

        Commands::Tag { action } => {
            commands::tag::run(&vault, action, output)?;
        }

        Commands::Template { action } => {
            commands::template::run(&vault, action, output)?;
        }

        Commands::Daily {
            date,
            create,
            template,
        } => {
            commands::daily::run(&vault, date.as_deref(), create, template.as_deref(), output)?;
        }

        Commands::Import {
            path,
            pattern,
            dry_run,
        } => {
            commands::import::run(&vault, &path, &pattern, dry_run, output)?;
        }

        Commands::Stats => {
            commands::stats::run(&vault, output)?;
        }

        Commands::Serve {
            port,
            bind,
            cors,
            cors_origin,
        } => {
            commands::serve::run(vault, &bind, port, cors, cors_origin).await?;
        }

        Commands::Attach { action } => {
            commands::attach::run(&vault, action, output)?;
        }

        Commands::Research { action } => {
            commands::research::run(&vault, action, output)?;
        }

        Commands::Health { score_only } => {
            commands::health::run(&vault, score_only, output)?;
        }

        Commands::Synthesize { action } => {
            commands::synthesize::run(&vault, action, output)?;
        }

        Commands::Retrieve { query, limit } => {
            commands::retrieve::run(&vault, &query, limit, output)?;
        }

        Commands::Promote {
            note,
            to,
            context,
            discard,
        } => {
            commands::promote::run(&vault, &note, &to, context, discard, output)?;
        }

        Commands::Metrics { action } => {
            commands::metrics::run(&vault, action, output)?;
        }

        Commands::SyncMirror { strategy } => {
            commands::sync_mirror::run(vault, &strategy, output)?;
        }

        Commands::Git { action } => {
            commands::git::run(&vault, action, output)?;
        }

        // These are handled in the outer match
        Commands::Init { .. }
        | Commands::Tenant { .. }
        | Commands::Skill { .. }
        | Commands::InstallSkill { .. }
        | Commands::Backup { .. }
        | Commands::Mcp { .. } => {
            unreachable!()
        }
    }

    Ok(())
}
