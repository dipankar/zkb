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

pub use attach::{
    AttachDeleteArgs, AttachDeleteOutput, AttachDownloadArgs, AttachDownloadOutput, AttachListArgs,
    AttachListOutput, AttachUploadArgs, AttachUploadOutput, attach_delete, attach_download,
    attach_list, attach_upload,
};
pub use backlinks::{BacklinksArgs, BacklinksOutput, backlinks};
pub use daily::{DailyArgs, DailyOutput, daily};
pub use git::{
    GitInitOutput, GitReconcileArgs, GitReconcileOutput, GitReconcileStrategy, GitStatusOutput,
    git_init, git_reconcile, git_status,
};
pub use graph::{
    GraphBrokenLinksOutput, GraphNeighborsArgs, GraphNeighborsOutput, GraphOrphansOutput,
    GraphPathArgs, GraphPathOutput, graph_broken_links, graph_neighbors, graph_orphans, graph_path,
};
pub use health::{HealthArgs, HealthOutput, health};
pub use note::{
    NoteCreateArgs, NoteCreateOutput, NoteDeleteArgs, NoteDeleteOutput, NoteGetArgs, NoteGetOutput,
    NoteListArgs, NoteListOutput, NoteUpdateArgs, NoteUpdateOutput, note_create, note_delete,
    note_get, note_list, note_update,
};
pub use promote::{DiscardArgs, DiscardOutput, PromoteArgs, PromoteOutput, discard, promote};
pub use search::{SearchArgs, SearchOutput, search};
pub use skill::{InstallSkillArgs, InstallSkillOutput, install_skill, uninstall_skill};
pub use stats::{StatsOutput, stats};
pub use sync::{SyncMirrorArgs, SyncMirrorOutput, SyncStrategy, sync_mirror};
pub use synthesize::{
    MetricsComputeOutput, RetrieveArgs, RetrieveOutput, SynthesizeAgendaArgs,
    SynthesizeAgendaOutput, SynthesizeExploreOutput, SynthesizeGapsArgs, SynthesizeGapsOutput,
    SynthesizeTagsOutput, SynthesizeTransitiveOutput, SynthesizeWalkArgs, SynthesizeWalkOutput,
    metrics_compute, retrieve, synthesize_agenda, synthesize_explore, synthesize_gaps,
    synthesize_tags, synthesize_transitive, synthesize_walk,
};
pub use tag::{TagListArgs, TagListOutput, TagRenameArgs, TagRenameOutput, tag_list, tag_rename};
pub use template::{
    TemplateApplyArgs, TemplateApplyOutput, TemplateListOutput, TemplateRecord, template_apply,
    template_list,
};
pub use tenant::{
    TenantCreateArgs, TenantCreateOutput, TenantDeleteArgs, TenantDeleteOutput, TenantListOutput,
    TenantRecord, tenant_create, tenant_delete, tenant_list,
};
