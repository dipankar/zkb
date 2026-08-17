//! zkb - Zettelkasten Knowledge Base CLI

use std::path::PathBuf;

use anyhow::Result;
use clap::Parser;

mod cli;
mod commands;
mod output;
mod skills;

use cli::{Cli, Commands, OutputFormat};
use output::Output;
use zkb_storage::{Vault, VaultConfig};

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

    // Get vault path
    let vault_path = cli.vault.unwrap_or_else(|| {
        std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
    });

    // Handle commands
    match cli.command {
        Commands::Init { path, with_files } => {
            let init_path = path.unwrap_or(vault_path);
            commands::init::run(&init_path, with_files, &output)?;
        }

        Commands::Note { action } => {
            let vault = open_vault(&vault_path)?;
            commands::note::run(&vault, action, &output)?;
        }

        Commands::Search {
            query,
            title_only,
            tag,
            limit,
        } => {
            let vault = open_vault(&vault_path)?;
            commands::search::run(&vault, &query, title_only, tag.as_deref(), limit, &output)?;
        }

        Commands::Backlinks { note, with_context } => {
            let vault = open_vault(&vault_path)?;
            commands::backlinks::run(&vault, &note, with_context, &output)?;
        }

        Commands::Graph { action } => {
            let vault = open_vault(&vault_path)?;
            commands::graph::run(&vault, action, &output)?;
        }

        Commands::Tag { action } => {
            let vault = open_vault(&vault_path)?;
            commands::tag::run(&vault, action, &output)?;
        }

        Commands::Template { action } => {
            let vault = open_vault(&vault_path)?;
            commands::template::run(&vault, action, &output)?;
        }

        Commands::Daily {
            date,
            create,
            template,
        } => {
            let vault = open_vault(&vault_path)?;
            commands::daily::run(&vault, date.as_deref(), create, template.as_deref(), &output)?;
        }

        Commands::Import {
            path,
            pattern,
            dry_run,
        } => {
            let vault = open_vault(&vault_path)?;
            commands::import::run(&vault, &path, &pattern, dry_run, &output)?;
        }

        Commands::Stats => {
            let vault = open_vault(&vault_path)?;
            commands::stats::run(&vault, &output)?;
        }

        Commands::Serve { port, bind, cors } => {
            let vault = open_vault(&vault_path)?;
            commands::serve::run(vault, &bind, port, cors).await?;
        }

        Commands::Attach { action } => {
            let vault = open_vault(&vault_path)?;
            commands::attach::run(&vault, action, &output)?;
        }

        Commands::Research { action } => {
            let vault = open_vault(&vault_path)?;
            commands::research::run(&vault, action, &output)?;
        }

        Commands::Skill { action } => {
            // Skill commands don't require a vault
            commands::skill::run(action, &output)?;
        }
    }

    Ok(())
}

fn open_vault(path: &PathBuf) -> Result<Vault> {
    Vault::open(path).map_err(|e| anyhow::anyhow!("Failed to open vault: {}", e))
}
