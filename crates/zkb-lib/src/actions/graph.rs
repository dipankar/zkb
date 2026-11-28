//! Graph navigation actions — neighbors, path-finding, orphans, broken links.

use serde::{Deserialize, Serialize};

use zkb_core::graph::{Direction, GraphNode};
use zkb_notes::graph::{BrokenLink, GraphService, PathNode};

use crate::{Result, Zkb};

#[derive(Debug, Clone, Deserialize)]
pub struct GraphNeighborsArgs {
    pub identifier: String,
    #[serde(default = "default_depth")]
    pub depth: u32,
    /// `outgoing` | `incoming` | `both` (default: `both`).
    #[serde(default)]
    pub direction: Option<String>,
}

fn default_depth() -> u32 {
    1
}

#[derive(Debug, Clone, Serialize)]
pub struct GraphNeighborsOutput {
    pub neighbors: Vec<GraphNode>,
}

pub fn graph_neighbors(
    vault: &zkb_storage::Vault,
    args: GraphNeighborsArgs,
) -> Result<GraphNeighborsOutput> {
    let dir = parse_direction(args.direction.as_deref());
    let neighbors = GraphService::new(vault).neighbors(&args.identifier, args.depth, dir)?;
    Ok(GraphNeighborsOutput { neighbors })
}

#[derive(Debug, Clone, Deserialize)]
pub struct GraphPathArgs {
    pub from: String,
    pub to: String,
    #[serde(default = "default_max_length")]
    pub max_length: u32,
}

fn default_max_length() -> u32 {
    6
}

#[derive(Debug, Clone, Serialize)]
pub struct GraphPathOutput {
    pub path: Option<Vec<PathNode>>,
}

pub fn graph_path(vault: &zkb_storage::Vault, args: GraphPathArgs) -> Result<GraphPathOutput> {
    let path = GraphService::new(vault).find_path(&args.from, &args.to, args.max_length)?;
    Ok(GraphPathOutput { path })
}

#[derive(Debug, Clone, Serialize)]
pub struct GraphOrphansOutput {
    pub orphans: Vec<GraphNode>,
}

pub fn graph_orphans(vault: &zkb_storage::Vault) -> Result<GraphOrphansOutput> {
    let orphans = GraphService::new(vault).orphans()?;
    Ok(GraphOrphansOutput { orphans })
}

#[derive(Debug, Clone, Serialize)]
pub struct GraphBrokenLinksOutput {
    pub broken: Vec<BrokenLink>,
}

pub fn graph_broken_links(vault: &zkb_storage::Vault) -> Result<GraphBrokenLinksOutput> {
    let broken = GraphService::new(vault).broken_links()?;
    Ok(GraphBrokenLinksOutput { broken })
}

fn parse_direction(s: Option<&str>) -> Direction {
    match s.map(|s| s.to_ascii_lowercase()) {
        Some(s) if s == "outgoing" => Direction::Outgoing,
        Some(s) if s == "incoming" => Direction::Incoming,
        _ => Direction::Both,
    }
}
