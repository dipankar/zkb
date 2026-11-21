//! `zkb sync-mirror` — reconcile hand-edited mirror files.
//!
//! Thin adapter over `zkb_lib::actions::sync_mirror`. Parses the `--strategy`
//! flag, calls the library action, renders the result.

use anyhow::{Context, Result};

use zkb_lib::actions::{self, SyncStrategy};
use zkb_lib::zkb_storage::Vault;

use crate::output::Output;

pub fn run(vault: Vault, strategy: &str, output: &Output) -> Result<()> {
    let strategy = parse_strategy(strategy)?;
    let result = actions::sync_mirror(
        &vault,
        actions::SyncMirrorArgs {
            strategy: Some(strategy),
        },
    )
    .context("syncing mirror")?;

    if output.is_json() {
        output.data(&result);
    } else {
        println!(
            "Strategy: {}    Drifted: {}    Reconciled: {}    Errors: {}",
            result.strategy,
            result.drifted.len(),
            result.reconciled.len(),
            result.errors.len(),
        );
        if !result.drifted.is_empty() {
            println!("\nDrifted slugs:");
            for slug in &result.drifted {
                let mark = if result.reconciled.contains(slug) {
                    "✓"
                } else if result.errors.iter().any(|(s, _)| s == slug) {
                    "✗"
                } else {
                    " "
                };
                println!("  {} {}", mark, slug);
            }
        }
        if !result.errors.is_empty() {
            println!("\nErrors:");
            for (slug, err) in &result.errors {
                println!("  {}: {}", slug, err);
            }
        }
    }

    Ok(())
}

fn parse_strategy(s: &str) -> Result<SyncStrategy> {
    match s.to_ascii_lowercase().as_str() {
        "report" => Ok(SyncStrategy::Report),
        "overwrite" => Ok(SyncStrategy::Overwrite),
        "import" => Ok(SyncStrategy::Import),
        other => Err(anyhow::anyhow!(
            "unknown strategy '{}': expected report | overwrite | import",
            other
        )),
    }
}
