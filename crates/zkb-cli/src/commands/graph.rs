//! Graph commands

use anyhow::Result;

use zkb_core::Direction;
use zkb_ops::graph::GraphService;
use zkb_storage::Vault;

use crate::cli::GraphCommands;
use crate::output::Output;

pub fn run(vault: &Vault, action: GraphCommands, output: &Output) -> Result<()> {
    let service = GraphService::new(vault);

    match action {
        GraphCommands::Neighbors {
            note,
            depth,
            direction,
        } => {
            let dir = match direction.as_str() {
                "outgoing" | "out" => Direction::Outgoing,
                "incoming" | "in" => Direction::Incoming,
                _ => Direction::Both,
            };

            let neighbors = service.neighbors(&note, depth, dir)?;

            if output.is_json() {
                let data: Vec<_> = neighbors
                    .iter()
                    .map(|n| {
                        serde_json::json!({
                            "id": n.id,
                            "slug": n.slug,
                            "title": n.title,
                            "tags": n.tags
                        })
                    })
                    .collect();

                output.data(&data);
            } else {
                println!("Neighbors of '{}' (depth {}):\n", note, depth);

                if neighbors.is_empty() {
                    println!("  No neighbors found.");
                } else {
                    for neighbor in &neighbors {
                        println!("  {} - {}", neighbor.slug, neighbor.title);
                    }
                }
            }
        }

        GraphCommands::Path {
            from,
            to,
            max_length,
        } => {
            let path = service.find_path(&from, &to, max_length)?;

            if output.is_json() {
                output.data(&path);
            } else {
                match path {
                    Some(nodes) => {
                        println!("Path from '{}' to '{}':\n", from, to);
                        for (i, node) in nodes.iter().enumerate() {
                            let prefix = if i == 0 {
                                "  "
                            } else {
                                "  -> "
                            };
                            println!("{}{} ({})", prefix, node.title, node.slug);
                        }
                    }
                    None => {
                        println!("No path found between '{}' and '{}'", from, to);
                    }
                }
            }
        }

        GraphCommands::Orphans => {
            let orphans = service.orphans()?;

            if output.is_json() {
                let data: Vec<_> = orphans
                    .iter()
                    .map(|n| {
                        serde_json::json!({
                            "id": n.id,
                            "slug": n.slug,
                            "title": n.title
                        })
                    })
                    .collect();

                output.data(&data);
            } else {
                println!("Orphan notes (no links):\n");

                if orphans.is_empty() {
                    println!("  No orphan notes found.");
                } else {
                    for orphan in &orphans {
                        println!("  {} - {}", orphan.slug, orphan.title);
                    }
                }
            }
        }

        GraphCommands::BrokenLinks => {
            let broken = service.broken_links()?;

            if output.is_json() {
                let data: Vec<_> = broken
                    .iter()
                    .map(|b| {
                        serde_json::json!({
                            "source_slug": b.source_slug,
                            "source_title": b.source_title,
                            "target_slug": b.target_slug
                        })
                    })
                    .collect();

                output.data(&data);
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

        GraphCommands::Export { format } => {
            let graph = service.build_graph()?;

            match format.as_str() {
                "dot" => {
                    println!("{}", graph.to_dot());
                }
                _ => {
                    println!("{}", serde_json::to_string_pretty(&graph.to_json())?);
                }
            }
        }
    }

    Ok(())
}
