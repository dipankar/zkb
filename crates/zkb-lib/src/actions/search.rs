//! Search action.

use serde::{Deserialize, Serialize};

use zkb_search::search::SearchService;

use crate::{Result, Zkb};

#[derive(Debug, Clone, Deserialize)]
pub struct SearchArgs {
    pub query: String,
    #[serde(default)]
    pub title_only: bool,
    pub tag: Option<String>,
    #[serde(default = "default_limit")]
    pub limit: usize,
    #[serde(default)]
    pub offset: usize,
}

fn default_limit() -> usize {
    20
}

#[derive(Debug, Clone, Serialize)]
pub struct SearchHit {
    pub id: String,
    pub title: String,
    pub slug: String,
    pub snippet: String,
    pub score: f64,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SearchOutput {
    pub query: String,
    pub total: u64,
    pub hits: Vec<SearchHit>,
}

pub fn search(vault: &zkb_storage::Vault, args: SearchArgs) -> Result<SearchOutput> {
    let resp = SearchService::new(vault).search(
        &args.query,
        args.title_only,
        args.tag.as_deref(),
        args.limit,
        args.offset,
    )?;
    Ok(SearchOutput {
        query: resp.query,
        total: resp.total,
        hits: resp
            .results
            .into_iter()
            .map(|r| SearchHit {
                id: r.note_id,
                title: r.title,
                slug: r.slug,
                snippet: r.snippet,
                score: r.score,
                tags: r.tags,
            })
            .collect(),
    })
}
