//! Graph representation and traversal for note links

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet, VecDeque};

/// Direction for graph traversal
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Direction {
    Outgoing,
    Incoming,
    Both,
}

impl std::str::FromStr for Direction {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "outgoing" | "out" => Ok(Direction::Outgoing),
            "incoming" | "in" => Ok(Direction::Incoming),
            "both" => Ok(Direction::Both),
            _ => Err(format!("Invalid direction: {}", s)),
        }
    }
}

/// Node in the note graph
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphNode {
    pub id: String,
    pub slug: String,
    pub title: String,
    pub note_type: Option<String>,
    pub tags: Vec<String>,
}

/// Edge in the note graph
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphEdge {
    pub source: String,
    pub target: String,
    pub link_text: Option<String>,
}

/// Graph representation for traversal algorithms
#[derive(Debug, Default)]
pub struct NoteGraph {
    /// note_id -> set of linked note_ids (outgoing)
    pub outgoing: HashMap<String, HashSet<String>>,
    /// note_id -> set of linking note_ids (incoming/backlinks)
    pub incoming: HashMap<String, HashSet<String>>,
    /// note_id -> metadata
    pub nodes: HashMap<String, GraphNode>,
    /// All edges
    pub edges: Vec<GraphEdge>,
}

impl NoteGraph {
    /// Create a new empty graph
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a node to the graph
    pub fn add_node(&mut self, node: GraphNode) {
        let id = node.id.clone();
        self.nodes.insert(id.clone(), node);
        self.outgoing.entry(id.clone()).or_default();
        self.incoming.entry(id).or_default();
    }

    /// Add an edge to the graph
    pub fn add_edge(&mut self, source: &str, target: &str, link_text: Option<String>) {
        self.outgoing
            .entry(source.to_string())
            .or_default()
            .insert(target.to_string());

        self.incoming
            .entry(target.to_string())
            .or_default()
            .insert(source.to_string());

        self.edges.push(GraphEdge {
            source: source.to_string(),
            target: target.to_string(),
            link_text,
        });
    }

    /// Get neighbors within a certain depth
    pub fn neighbors(&self, start_id: &str, depth: u32, direction: Direction) -> Vec<GraphNode> {
        let mut visited = HashSet::new();
        let mut queue = VecDeque::new();
        let mut result = Vec::new();

        queue.push_back((start_id.to_string(), 0u32));
        visited.insert(start_id.to_string());

        while let Some((current_id, current_depth)) = queue.pop_front() {
            if current_depth > 0 {
                if let Some(info) = self.nodes.get(&current_id) {
                    result.push(info.clone());
                }
            }

            if current_depth < depth {
                let neighbors = self.get_neighbors_by_direction(&current_id, direction);

                for neighbor_id in neighbors {
                    if visited.insert(neighbor_id.clone()) {
                        queue.push_back((neighbor_id, current_depth + 1));
                    }
                }
            }
        }

        result
    }

    /// Get neighbors based on direction
    fn get_neighbors_by_direction(&self, id: &str, direction: Direction) -> HashSet<String> {
        let mut result = HashSet::new();

        match direction {
            Direction::Outgoing => {
                if let Some(neighbors) = self.outgoing.get(id) {
                    result.extend(neighbors.clone());
                }
            }
            Direction::Incoming => {
                if let Some(neighbors) = self.incoming.get(id) {
                    result.extend(neighbors.clone());
                }
            }
            Direction::Both => {
                if let Some(neighbors) = self.outgoing.get(id) {
                    result.extend(neighbors.clone());
                }
                if let Some(neighbors) = self.incoming.get(id) {
                    result.extend(neighbors.clone());
                }
            }
        }

        result
    }

    /// Find shortest path between two notes (BFS)
    pub fn find_path(&self, from_id: &str, to_id: &str, max_length: u32) -> Option<Vec<String>> {
        if from_id == to_id {
            return Some(vec![from_id.to_string()]);
        }

        let mut visited = HashSet::new();
        let mut queue = VecDeque::new();
        let mut parent: HashMap<String, String> = HashMap::new();

        queue.push_back((from_id.to_string(), 0u32));
        visited.insert(from_id.to_string());

        while let Some((current, depth)) = queue.pop_front() {
            if depth >= max_length {
                continue;
            }

            let neighbors = self.outgoing.get(&current).cloned().unwrap_or_default();
            for neighbor in neighbors {
                if !visited.contains(&neighbor) {
                    visited.insert(neighbor.clone());
                    parent.insert(neighbor.clone(), current.clone());

                    if neighbor == to_id {
                        // Reconstruct path
                        let mut path = vec![to_id.to_string()];
                        let mut current = to_id.to_string();
                        while let Some(p) = parent.get(&current) {
                            path.push(p.clone());
                            current = p.clone();
                        }
                        path.reverse();
                        return Some(path);
                    }

                    queue.push_back((neighbor, depth + 1));
                }
            }
        }

        None
    }

    /// Find orphan notes (no incoming or outgoing links)
    pub fn orphans(&self) -> Vec<&GraphNode> {
        self.nodes
            .iter()
            .filter(|(id, _)| {
                let has_outgoing = self.outgoing.get(*id).is_some_and(|s| !s.is_empty());
                let has_incoming = self.incoming.get(*id).is_some_and(|s| !s.is_empty());
                !has_outgoing && !has_incoming
            })
            .map(|(_, node)| node)
            .collect()
    }

    /// Find broken links (links to non-existent notes)
    pub fn broken_links(&self) -> Vec<(&str, &str)> {
        let mut broken = Vec::new();

        for (source_id, targets) in &self.outgoing {
            for target_id in targets {
                if !self.nodes.contains_key(target_id) {
                    broken.push((source_id.as_str(), target_id.as_str()));
                }
            }
        }

        broken
    }

    /// Get total node count
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// Get total edge count
    pub fn edge_count(&self) -> usize {
        self.edges.len()
    }

    /// Export to DOT format for GraphViz
    pub fn to_dot(&self) -> String {
        let mut lines = vec!["digraph zkb {".to_string()];
        lines.push("  rankdir=LR;".to_string());
        lines.push("  node [shape=box];".to_string());

        // Add nodes
        for (id, node) in &self.nodes {
            let label = node.title.replace('"', "\\\"");
            lines.push(format!("  \"{}\" [label=\"{}\"];", id, label));
        }

        // Add edges
        for edge in &self.edges {
            let label = edge
                .link_text
                .as_ref()
                .map(|t| format!(" [label=\"{}\"]", t.replace('"', "\\\"")))
                .unwrap_or_default();
            lines.push(format!(
                "  \"{}\" -> \"{}\"{};",
                edge.source, edge.target, label
            ));
        }

        lines.push("}".to_string());
        lines.join("\n")
    }

    /// Export to JSON format
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "nodes": self.nodes.values().collect::<Vec<_>>(),
            "edges": self.edges
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_graph() -> NoteGraph {
        let mut graph = NoteGraph::new();

        graph.add_node(GraphNode {
            id: "a".to_string(),
            slug: "note-a".to_string(),
            title: "Note A".to_string(),
            note_type: None,
            tags: vec![],
        });

        graph.add_node(GraphNode {
            id: "b".to_string(),
            slug: "note-b".to_string(),
            title: "Note B".to_string(),
            note_type: None,
            tags: vec![],
        });

        graph.add_node(GraphNode {
            id: "c".to_string(),
            slug: "note-c".to_string(),
            title: "Note C".to_string(),
            note_type: None,
            tags: vec![],
        });

        graph.add_node(GraphNode {
            id: "orphan".to_string(),
            slug: "orphan".to_string(),
            title: "Orphan Note".to_string(),
            note_type: None,
            tags: vec![],
        });

        graph.add_edge("a", "b", None);
        graph.add_edge("b", "c", None);
        graph.add_edge("a", "c", Some("direct link".to_string()));

        graph
    }

    #[test]
    fn test_neighbors_depth_1() {
        let graph = create_test_graph();
        let neighbors = graph.neighbors("a", 1, Direction::Outgoing);

        assert_eq!(neighbors.len(), 2); // b and c
    }

    #[test]
    fn test_find_path() {
        let graph = create_test_graph();

        let path = graph.find_path("a", "c", 5);
        assert!(path.is_some());
        let path = path.unwrap();
        assert!(path.len() <= 3);
        assert_eq!(path[0], "a");
        assert_eq!(path.last().unwrap(), "c");
    }

    #[test]
    fn test_orphans() {
        let graph = create_test_graph();
        let orphans = graph.orphans();

        assert_eq!(orphans.len(), 1);
        assert_eq!(orphans[0].id, "orphan");
    }

    #[test]
    fn test_broken_links() {
        let mut graph = NoteGraph::new();
        graph.add_node(GraphNode {
            id: "a".to_string(),
            slug: "a".to_string(),
            title: "A".to_string(),
            note_type: None,
            tags: vec![],
        });
        graph.add_edge("a", "nonexistent", None);

        let broken = graph.broken_links();
        assert_eq!(broken.len(), 1);
        assert_eq!(broken[0], ("a", "nonexistent"));
    }

    #[test]
    fn test_to_dot() {
        let graph = create_test_graph();
        let dot = graph.to_dot();

        assert!(dot.contains("digraph zkb"));
        assert!(dot.contains("Note A"));
        assert!(dot.contains("->"));
    }
}
