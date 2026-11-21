//! `zkb -T <tenant> graph …` — thin adapter over the `actions::graph_*` family.

use anyhow::Result;

use zkb_lib::actions::{self, GraphNeighborsArgs, GraphPathArgs};
use zkb_lib::zkb_notes::graph::GraphService;
use zkb_lib::zkb_storage::Vault;

use crate::cli::GraphCommands;
use crate::output::Output;

pub fn run(vault: &Vault, action: GraphCommands, output: &Output) -> Result<()> {
    match action {
        GraphCommands::Neighbors {
            note,
            depth,
            direction,
        } => {
            let neighbors = actions::graph_neighbors(
                vault,
                GraphNeighborsArgs {
                    identifier: note.clone(),
                    depth,
                    direction: Some(direction),
                },
            )?
            .neighbors;
            if output.is_json() {
                output.data(&neighbors);
            } else {
                println!("Neighbors of '{}' (depth {}):\n", note, depth);
                if neighbors.is_empty() {
                    println!("  No neighbors found.");
                } else {
                    for n in &neighbors {
                        println!("  {} - {}", n.slug, n.title);
                    }
                }
            }
        }

        GraphCommands::Path {
            from,
            to,
            max_length,
        } => {
            let path = actions::graph_path(
                vault,
                GraphPathArgs {
                    from: from.clone(),
                    to: to.clone(),
                    max_length,
                },
            )?
            .path;
            if output.is_json() {
                output.data(&path);
            } else {
                match path {
                    Some(nodes) => {
                        println!("Path from '{}' to '{}':\n", from, to);
                        for (i, node) in nodes.iter().enumerate() {
                            let prefix = if i == 0 { "  " } else { "  -> " };
                            println!("{}{} ({})", prefix, node.title, node.slug);
                        }
                    }
                    None => println!("No path found between '{}' and '{}'", from, to),
                }
            }
        }

        GraphCommands::Orphans => {
            let orphans = actions::graph_orphans(vault)?.orphans;
            if output.is_json() {
                output.data(&orphans);
            } else {
                println!("Orphan notes (no links):\n");
                if orphans.is_empty() {
                    println!("  No orphan notes found.");
                } else {
                    for o in &orphans {
                        println!("  {} - {}", o.slug, o.title);
                    }
                }
            }
        }

        GraphCommands::BrokenLinks => {
            let broken = actions::graph_broken_links(vault)?.broken;
            if output.is_json() {
                output.data(&broken);
            } else {
                println!("Broken links:\n");
                if broken.is_empty() {
                    println!("  No broken links found.");
                } else {
                    for link in &broken {
                        println!(
                            "  {} -> {} (target not found)",
                            link.source_slug, link.target_slug
                        );
                    }
                }
            }
        }

        // Export is a CLI-specific dump (DOT/JSON for full graph) — stays as a
        // direct service call since there's no equivalent action; not worth
        // generalising for one entry point.
        GraphCommands::Export { format } => {
            let graph = GraphService::new(vault).build_graph()?;
            match format.as_str() {
                "dot" => println!("{}", graph.to_dot()),
                _ => println!("{}", serde_json::to_string_pretty(&graph.to_json())?),
            }
        }
    }

    Ok(())
}
