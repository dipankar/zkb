//! Synthesis actions — gaps, transitive connections, random walks, dangling
//! references, tag co-occurrence, the full agenda. These are the primary
//! "discover what to write next" tools for a Zettelkasten agent.

use serde::{Deserialize, Serialize};

use zkb_core::metrics::{
    DanglingRef, NodeMetrics, RetrievalResult, Suggestion, SynthesisAgenda, TagAnalysis, WalkStep,
};
use zkb_synthesis::synthesis::SynthesisService;

use crate::{Result, Zkb};

#[derive(Debug, Clone, Default, Deserialize)]
pub struct SynthesizeAgendaArgs {}

#[derive(Debug, Clone, Serialize)]
pub struct SynthesizeAgendaOutput {
    pub agenda: SynthesisAgenda,
}

pub fn synthesize_agenda(vault: &zkb_storage::Vault) -> Result<SynthesizeAgendaOutput> {
    let agenda = SynthesisService::new(vault).generate_synthesis_agenda()?;
    Ok(SynthesizeAgendaOutput { agenda })
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct SynthesizeGapsArgs {
    /// Notes must share at least this many tags to surface as a candidate gap.
    #[serde(default = "default_min_shared")]
    pub min_shared_tags: u32,
}

fn default_min_shared() -> u32 {
    2
}

#[derive(Debug, Clone, Serialize)]
pub struct SynthesizeGapsOutput {
    pub suggestions: Vec<Suggestion>,
}

pub fn synthesize_gaps(
    vault: &zkb_storage::Vault,
    args: SynthesizeGapsArgs,
) -> Result<SynthesizeGapsOutput> {
    let suggestions = SynthesisService::new(vault).find_semantic_gaps(args.min_shared_tags)?;
    Ok(SynthesizeGapsOutput { suggestions })
}

#[derive(Debug, Clone, Serialize)]
pub struct SynthesizeTransitiveOutput {
    pub suggestions: Vec<Suggestion>,
}

pub fn synthesize_transitive(vault: &zkb_storage::Vault) -> Result<SynthesizeTransitiveOutput> {
    let suggestions = SynthesisService::new(vault).find_transitive_connections()?;
    Ok(SynthesizeTransitiveOutput { suggestions })
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct SynthesizeWalkArgs {
    pub start: Option<String>,
    #[serde(default = "default_steps")]
    pub steps: u32,
}

fn default_steps() -> u32 {
    10
}

#[derive(Debug, Clone, Serialize)]
pub struct SynthesizeWalkOutput {
    pub walk: Vec<WalkStep>,
}

pub fn synthesize_walk(
    vault: &zkb_storage::Vault,
    args: SynthesizeWalkArgs,
) -> Result<SynthesizeWalkOutput> {
    let walk = SynthesisService::new(vault).random_walk(args.start.as_deref(), args.steps)?;
    Ok(SynthesizeWalkOutput { walk })
}

#[derive(Debug, Clone, Serialize)]
pub struct SynthesizeExploreOutput {
    pub dangling: Vec<DanglingRef>,
}

pub fn synthesize_explore(vault: &zkb_storage::Vault) -> Result<SynthesizeExploreOutput> {
    let dangling = SynthesisService::new(vault).find_exploration_opportunities()?;
    Ok(SynthesizeExploreOutput { dangling })
}

#[derive(Debug, Clone, Serialize)]
pub struct SynthesizeTagsOutput {
    pub analysis: TagAnalysis,
}

pub fn synthesize_tags(vault: &zkb_storage::Vault) -> Result<SynthesizeTagsOutput> {
    let analysis = SynthesisService::new(vault).analyze_tag_cooccurrence()?;
    Ok(SynthesizeTagsOutput { analysis })
}

#[derive(Debug, Clone, Serialize)]
pub struct MetricsComputeOutput {
    pub centrality: Vec<NodeMetrics>,
}

pub fn metrics_compute(vault: &zkb_storage::Vault) -> Result<MetricsComputeOutput> {
    let centrality = SynthesisService::new(vault).compute_centrality()?;
    Ok(MetricsComputeOutput { centrality })
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct RetrieveArgs {
    pub query: String,
    #[serde(default = "default_max_notes")]
    pub max_notes: usize,
}

fn default_max_notes() -> usize {
    10
}

#[derive(Debug, Clone, Serialize)]
pub struct RetrieveOutput {
    pub result: RetrievalResult,
}

pub fn retrieve(vault: &zkb_storage::Vault, args: RetrieveArgs) -> Result<RetrieveOutput> {
    let result = SynthesisService::new(vault).retrieve_context(&args.query, args.max_notes)?;
    Ok(RetrieveOutput { result })
}
