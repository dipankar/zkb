//! `zkb git` — git-aware vault operations.

use anyhow::{Context, Result};

use zkb_lib::actions::{self, GitReconcileArgs, GitReconcileStrategy};
use zkb_lib::zkb_storage::Vault;

use crate::cli::GitCommands;
use crate::output::Output;

pub fn run(vault: &Vault, action: GitCommands, output: &Output) -> Result<()> {
    match action {
        GitCommands::Reconcile { strategy } => {
            let strategy = parse_strategy(&strategy)?;
            let result = actions::git_reconcile(
                vault,
                GitReconcileArgs {
                    strategy: Some(strategy),
                },
            )
            .context("git reconcile")?;

            if output.is_json() {
                output.data(&result);
            } else {
                println!(
                    "Strategy: {}    Imported: {}    Overwritten: {}    Conflicts: {}    Errors: {}",
                    result.strategy,
                    result.imported.len(),
                    result.overwritten.len(),
                    result.skipped_conflicts.len(),
                    result.errors.len(),
                );
                if !result.imported.is_empty() {
                    println!("\nImported:");
                    for slug in &result.imported {
                        println!("  ✓ {}", slug);
                    }
                }
                if !result.overwritten.is_empty() {
                    println!("\nOverwritten:");
                    for slug in &result.overwritten {
                        println!("  ✓ {}", slug);
                    }
                }
                if !result.skipped_conflicts.is_empty() {
                    println!("\nSkipped (conflict markers):");
                    for slug in &result.skipped_conflicts {
                        println!("  ! {}", slug);
                    }
                }
                if !result.errors.is_empty() {
                    println!("\nErrors:");
                    for (slug, err) in &result.errors {
                        println!("  ✗ {}: {}", slug, err);
                    }
                }
            }
        }

        GitCommands::Status => {
            let result = actions::git_status(vault).context("git status")?;
            if output.is_json() {
                output.data(&result);
            } else {
                println!("Git repo:   {}", result.is_git_repo);
                if let Some(branch) = result.branch {
                    println!("Branch:     {}", branch);
                }
                if let Some(commit) = result.commit {
                    println!("Commit:     {}", commit);
                }
                println!("Clean:      {}", result.clean);
                println!("Drifted:    {}", result.drift_count);
                println!("Conflicts:  {}", result.conflict_count);
            }
        }

        GitCommands::Init => {
            let result = actions::git_init(vault).context("git init")?;
            if output.is_json() {
                output.data(&result);
            } else {
                if result.is_git_repo {
                    println!("Git repository detected.");
                    println!("Gitignore:  {}", result.gitignore_path);
                    if !result.added.is_empty() {
                        println!("Added entries:");
                        for entry in &result.added {
                            println!("  + {}", entry);
                        }
                    }
                    if !result.already_present.is_empty() {
                        println!("Already present:");
                        for entry in &result.already_present {
                            println!("  ✓ {}", entry);
                        }
                    }
                } else {
                    println!("Not inside a git repository — nothing to do.");
                }
            }
        }
    }

    Ok(())
}

fn parse_strategy(s: &str) -> Result<GitReconcileStrategy> {
    match s.to_ascii_lowercase().as_str() {
        "report" => Ok(GitReconcileStrategy::Report),
        "import" => Ok(GitReconcileStrategy::Import),
        "overwrite" => Ok(GitReconcileStrategy::Overwrite),
        other => Err(crate::error::CliError::usage(format!(
            "unknown strategy '{}': expected report | import | overwrite",
            other
        ))
        .into()),
    }
}
