//! zkb - Zettelkasten Knowledge Base CLI

use anyhow::{Context, Result};
use clap::Parser;

mod cli;
mod commands;
mod confirm;
mod error;
mod output;

use cli::{Cli, Commands, OutputFormat};
use error::{CliError, Exit};
use output::Output;
use zkb_lib::zkb_storage::{TenantRegistry, Vault, resolve_root};

#[tokio::main]
async fn main() {
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(e) => exit_on_parse_error(e),
    };
    let json = matches!(cli.output, OutputFormat::Json);
    if let Err(err) = run(cli).await {
        let classified = error::classify(&err);
        std::process::exit(error::report(&classified, json));
    }
}

/// Clap errors: help/version keep clap's own output and exit code. Usage
/// errors become the JSON error object (exit 2) when JSON output was asked
/// for, so agents can parse them like any other failure.
fn exit_on_parse_error(e: clap::Error) -> ! {
    use clap::error::ErrorKind;
    let is_usage_error = !matches!(
        e.kind(),
        ErrorKind::DisplayHelp
            | ErrorKind::DisplayVersion
            | ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand
    );
    if is_usage_error && json_requested(std::env::args().skip(1), std::env::var("ZKB_OUTPUT").ok())
    {
        let message = e.kind().to_string();
        let detail = e.to_string();
        let detail = detail
            .lines()
            .next()
            .unwrap_or(&message)
            .trim_start_matches("error: ");
        let err = CliError::new(Exit::Usage, "usage_error", detail)
            .with_hint("run `zkb --help` or `zkb <command> --help`");
        std::process::exit(error::report(&err, true));
    }
    e.exit()
}

/// Best-effort detection of `-o json` / `--output json` / `--output=json` /
/// `ZKB_OUTPUT=json` before clap has successfully parsed the arguments.
fn json_requested(args: impl Iterator<Item = String>, env: Option<String>) -> bool {
    let mut args = args.peekable();
    let mut from_args = None;
    while let Some(arg) = args.next() {
        let value = match arg.as_str() {
            "-o" | "--output" => args.peek().cloned(),
            _ => arg
                .strip_prefix("--output=")
                .or_else(|| arg.strip_prefix("-o"))
                .filter(|v| !v.is_empty())
                .map(|v| v.trim_start_matches('=').to_string()),
        };
        if let Some(v) = value {
            from_args = Some(v);
        }
    }
    from_args
        .or(env)
        .is_some_and(|v| v.eq_ignore_ascii_case("json"))
}

async fn run(cli: Cli) -> Result<()> {
    // Setup logging. Logs go to stderr: stdout carries only results (and the
    // MCP protocol, for `zkb mcp`).
    if cli.verbose {
        tracing_subscriber::fmt()
            .with_env_filter("zkb=debug")
            .with_writer(std::io::stderr)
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
            let tenant_name = cli.tenant.as_ref().ok_or_else(tenant_required)?;
            let root = resolve_root(cli.root.as_deref())?;
            let registry = TenantRegistry::open(&root)?;
            let vault = registry
                .open_vault(tenant_name)
                .with_context(|| format!("opening tenant '{tenant_name}'"))?;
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

fn tenant_required() -> CliError {
    CliError::new(
        Exit::Config,
        "tenant_required",
        "no tenant given: pass --tenant/-T <name> or set ZKB_TENANT",
    )
    .with_hint("list tenants with `zkb tenant list`; create one with `zkb tenant create <name>`")
}

/// Resolve vault from --tenant flag via registry
fn resolve_vault(cli: &Cli) -> Result<Vault> {
    let tenant_name = cli.tenant.as_ref().ok_or_else(tenant_required)?;
    let root = resolve_root(cli.root.as_deref()).context("resolving the zkb root directory")?;
    let registry = TenantRegistry::open(&root).context("opening the tenant registry")?;
    registry
        .open_vault(tenant_name)
        .with_context(|| format!("opening tenant '{tenant_name}'"))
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

#[cfg(test)]
mod tests {
    use super::json_requested;

    fn args(list: &[&str]) -> impl Iterator<Item = String> {
        list.iter()
            .map(|s| s.to_string())
            .collect::<Vec<_>>()
            .into_iter()
    }

    #[test]
    fn detects_json_output_before_parsing() {
        assert!(json_requested(args(&["-o", "json", "bogus"]), None));
        assert!(json_requested(args(&["--output", "json"]), None));
        assert!(json_requested(args(&["--output=json"]), None));
        assert!(json_requested(args(&["-ojson"]), None));
        assert!(json_requested(args(&["note"]), Some("json".into())));
        assert!(!json_requested(args(&["note"]), None));
        // Explicit flag beats the environment.
        assert!(!json_requested(args(&["-o", "human"]), Some("json".into())));
    }
}
