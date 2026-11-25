//! Library equivalents of CLI subcommands.
//!
//! Every CLI command in `zkb` has (or should have) a sibling action here. The
//! CLI parses clap args, hands them to one of these functions, and renders the
//! returned `*Output` struct as text or JSON. Library consumers call the action
//! directly and inspect the typed output.
//!
//! All actions return [`crate::Result`] so consumers can `?` through them
//! against a single aggregate `Error`.

pub mod attach;
pub mod backlinks;
pub mod daily;
pub mod git;
pub mod graph;
pub mod health;
pub mod note;
pub mod promote;
pub mod search;
pub mod skill;
pub mod stats;
pub mod sync;
pub mod synthesize;
pub mod tag;
pub mod template;
pub mod tenant;

pub use note::{
    note_create, note_delete, note_get, note_list, note_update, NoteCreateArgs, NoteCreateOutput,
    NoteDeleteArgs, NoteDeleteOutput, NoteGetArgs, NoteGetOutput, NoteListArgs, NoteListOutput,
    NoteUpdateArgs, NoteUpdateOutput,
};
pub use search::{search, SearchArgs, SearchOutput};
pub use skill::{install_skill, uninstall_skill, InstallSkillArgs, InstallSkillOutput};
pub use sync::{sync_mirror, SyncMirrorArgs, SyncMirrorOutput, SyncStrategy};
pub use backlinks::{backlinks, BacklinksArgs, BacklinksOutput};
pub use promote::{discard, promote, DiscardArgs, DiscardOutput, PromoteArgs, PromoteOutput};
pub use graph::{
    graph_broken_links, graph_neighbors, graph_orphans, graph_path, GraphBrokenLinksOutput,
    GraphNeighborsArgs, GraphNeighborsOutput, GraphOrphansOutput, GraphPathArgs, GraphPathOutput,
};
pub use daily::{daily, DailyArgs, DailyOutput};
pub use stats::{stats, StatsOutput};
pub use synthesize::{
    metrics_compute, retrieve, synthesize_agenda, synthesize_explore, synthesize_gaps,
    synthesize_tags, synthesize_transitive, synthesize_walk, MetricsComputeOutput, RetrieveArgs,
    RetrieveOutput, SynthesizeAgendaArgs, SynthesizeAgendaOutput, SynthesizeExploreOutput,
    SynthesizeGapsArgs, SynthesizeGapsOutput, SynthesizeTagsOutput, SynthesizeTransitiveOutput,
    SynthesizeWalkArgs, SynthesizeWalkOutput,
};
pub use tag::{tag_list, tag_rename, TagListArgs, TagListOutput, TagRenameArgs, TagRenameOutput};
pub use attach::{
    attach_delete, attach_download, attach_list, attach_upload, AttachDeleteArgs,
    AttachDeleteOutput, AttachDownloadArgs, AttachDownloadOutput, AttachListArgs, AttachListOutput,
    AttachUploadArgs, AttachUploadOutput,
};
pub use template::{
    template_apply, template_list, TemplateApplyArgs, TemplateApplyOutput, TemplateListOutput,
    TemplateRecord,
};
pub use tenant::{
    tenant_create, tenant_delete, tenant_list, TenantCreateArgs, TenantCreateOutput,
    TenantDeleteArgs, TenantDeleteOutput, TenantListOutput, TenantRecord,
};
pub use git::{
    git_init, git_reconcile, git_status, GitInitOutput, GitReconcileArgs, GitReconcileOutput,
    GitReconcileStrategy, GitStatusOutput,
};
pub use health::{health, HealthArgs, HealthOutput};
