//! Search operations

use zkb_storage::Vault;

use crate::error::SearchOpResult;

/// Search result
#[derive(Debug, Clone)]
pub struct SearchResult {
    pub note_id: String,
    pub title: String,
    pub slug: String,
    pub snippet: String,
    pub score: f64,
    pub tags: Vec<String>,
}

/// Search service
pub struct SearchService<'a> {
    vault: &'a Vault,
}

impl<'a> SearchService<'a> {
    pub fn new(vault: &'a Vault) -> Self {
        Self { vault }
    }

    /// Search notes
    pub fn search(
        &self,
        query: &str,
        title_only: bool,
        tag: Option<&str>,
        limit: usize,
        offset: usize,
    ) -> SearchOpResult<SearchResponse> {
        let hits = if title_only {
            self.vault.db().fts().search_titles(query, limit)?
        } else {
            self.vault.db().fts().search(query, limit, offset)?
        };

        let total = self.vault.db().fts().count(query)?;

        let mut results = Vec::new();
        for hit in hits {
            let tags = self.vault.db().tags().get_for_note(&hit.note_id)?;

            // Filter by tag if specified
            if let Some(filter_tag) = tag {
                if !tags.iter().any(|t| t.eq_ignore_ascii_case(filter_tag)) {
                    continue;
                }
            }

            // Get slug from notes table
            let slug = self
                .vault
                .db()
                .notes()
                .get_by_id(&hit.note_id)?
                .map(|n| n.slug)
                .unwrap_or_default();

            results.push(SearchResult {
                note_id: hit.note_id,
                title: hit.title,
                slug,
                snippet: hit.snippet,
                score: hit.rank,
                tags,
            });
        }

        Ok(SearchResponse {
            results,
            total,
            query: query.to_string(),
        })
    }
}

/// Search response
#[derive(Debug, Clone)]
pub struct SearchResponse {
    pub results: Vec<SearchResult>,
    pub total: u64,
    pub query: String,
}
