//! Graph operations

use zkb_core::{Direction, GraphNode, NoteGraph};
use zkb_storage::Vault;

use crate::error::NotesResult;

/// Graph service
pub struct GraphService<'a> {
    vault: &'a Vault,
}

impl<'a> GraphService<'a> {
    pub fn new(vault: &'a Vault) -> Self {
        Self { vault }
    }

    /// Build the full note graph
    pub fn build_graph(&self) -> NotesResult<NoteGraph> {
        let mut graph = NoteGraph::new();

        // Add all notes as nodes
        let notes =
            self.vault
                .db()
                .notes()
                .list(&Default::default(), Default::default(), 10000, 0)?;

        for note in notes {
            let tags = self.vault.db().tags().get_for_note(&note.id)?;
            graph.add_node(GraphNode {
                id: note.id.clone(),
                slug: note.slug,
                title: note.title,
                note_type: Some(note.note_type),
                tags,
            });
        }

        // Add all links as edges
        let links = self.vault.db().links().get_all()?;

        for link in links {
            // Find target note ID by slug
            let target_id = self
                .vault
                .db()
                .notes()
                .get_by_slug(&link.target_slug)?
                .map(|n| n.id);

            if let Some(target_id) = target_id {
                graph.add_edge(&link.source_note_id, &target_id, link.link_text);
            }
        }

        Ok(graph)
    }

    /// Get neighbors of a note
    pub fn neighbors(
        &self,
        identifier: &str,
        depth: u32,
        direction: Direction,
    ) -> NotesResult<Vec<GraphNode>> {
        let graph = self.build_graph()?;

        // Find the note ID
        let note = self
            .vault
            .db()
            .notes()
            .get_by_slug_or_id(identifier)?
            .ok_or_else(|| crate::error::NotesError::NoteNotFound(identifier.to_string()))?;

        Ok(graph.neighbors(&note.id, depth, direction))
    }

    /// Find path between two notes
    pub fn find_path(
        &self,
        from: &str,
        to: &str,
        max_length: u32,
    ) -> NotesResult<Option<Vec<PathNode>>> {
        let graph = self.build_graph()?;

        let from_note = self
            .vault
            .db()
            .notes()
            .get_by_slug_or_id(from)?
            .ok_or_else(|| crate::error::NotesError::NoteNotFound(from.to_string()))?;

        let to_note = self
            .vault
            .db()
            .notes()
            .get_by_slug_or_id(to)?
            .ok_or_else(|| crate::error::NotesError::NoteNotFound(to.to_string()))?;

        let path = graph.find_path(&from_note.id, &to_note.id, max_length);

        match path {
            Some(ids) => {
                let mut nodes = Vec::new();
                for id in ids {
                    if let Some(node) = graph.nodes.get(&id) {
                        nodes.push(PathNode {
                            id: node.id.clone(),
                            slug: node.slug.clone(),
                            title: node.title.clone(),
                        });
                    }
                }
                Ok(Some(nodes))
            }
            None => Ok(None),
        }
    }

    /// Get orphan notes
    pub fn orphans(&self) -> NotesResult<Vec<GraphNode>> {
        let graph = self.build_graph()?;
        Ok(graph.orphans().into_iter().cloned().collect())
    }

    /// Get broken links
    pub fn broken_links(&self) -> NotesResult<Vec<BrokenLink>> {
        let links = self.vault.db().links().find_broken()?;

        let mut broken = Vec::new();
        for link in links {
            if let Some(source) = self.vault.db().notes().get_by_id(&link.source_note_id)? {
                broken.push(BrokenLink {
                    source_id: source.id,
                    source_slug: source.slug,
                    source_title: source.title,
                    target_slug: link.target_slug,
                    context: link.context,
                });
            }
        }

        Ok(broken)
    }
}

/// Node in a path
#[derive(Debug, Clone, serde::Serialize)]
pub struct PathNode {
    pub id: String,
    pub slug: String,
    pub title: String,
}

/// Broken link information
#[derive(Debug, Clone, serde::Serialize)]
pub struct BrokenLink {
    pub source_id: String,
    pub source_slug: String,
    pub source_title: String,
    pub target_slug: String,
    pub context: Option<String>,
}
