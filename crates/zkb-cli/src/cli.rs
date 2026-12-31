//! CLI argument definitions

use std::path::PathBuf;

use clap::{Parser, Subcommand, ValueEnum};

#[derive(Parser)]
#[command(name = "zkb")]
#[command(about = "Zettelkasten Knowledge Base Manager")]
#[command(version)]
#[command(propagate_version = true)]
pub struct Cli {
    /// Tenant name (knowledge base, resolves via registry at ~/.zkb/)
    #[arg(short = 'T', long, env = "ZKB_TENANT", global = true)]
    pub tenant: Option<String>,

    /// Root directory for tenant registry
    #[arg(long, env = "ZKB_ROOT", global = true)]
    pub root: Option<PathBuf>,

    /// Output format (`json` for scripts and agents)
    #[arg(
        short,
        long,
        default_value = "human",
        env = "ZKB_OUTPUT",
        global = true
    )]
    pub output: OutputFormat,

    /// Verbose logging
    #[arg(long, global = true)]
    pub verbose: bool,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(ValueEnum, Clone, Copy, Default)]
pub enum OutputFormat {
    #[default]
    Human,
    Json,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Initialize a new knowledge base
    Init {
        /// Path for the new vault (defaults to current directory)
        path: Option<PathBuf>,
    },

    /// Note operations
    Note {
        #[command(subcommand)]
        action: NoteCommands,
    },

    /// Search notes
    Search {
        /// Search query
        query: String,

        /// Search in titles only
        #[arg(long)]
        title_only: bool,

        /// Filter by tag
        #[arg(short, long)]
        tag: Option<String>,

        /// Maximum results
        #[arg(short, long, default_value = "20")]
        limit: usize,
    },

    /// Show backlinks to a note
    Backlinks {
        /// Note slug or ID
        note: String,

        /// Include context snippets
        #[arg(long)]
        with_context: bool,
    },

    /// Graph operations
    Graph {
        #[command(subcommand)]
        action: GraphCommands,
    },

    /// Tag operations
    Tag {
        #[command(subcommand)]
        action: TagCommands,
    },

    /// Template operations
    Template {
        #[command(subcommand)]
        action: TemplateCommands,
    },

    /// Daily note operations
    Daily {
        /// Date (YYYY-MM-DD), defaults to today
        date: Option<String>,

        /// Create if doesn't exist
        #[arg(long)]
        create: bool,

        /// Template to use for new daily notes
        #[arg(long)]
        template: Option<String>,
    },

    /// Import notes from a directory
    Import {
        /// Path to import from
        path: PathBuf,

        /// Glob pattern for files
        #[arg(long, default_value = "**/*.md")]
        pattern: String,

        /// Dry run (don't actually import)
        #[arg(long)]
        dry_run: bool,
    },

    /// Show vault statistics
    Stats,

    /// Start HTTP REST server
    Serve {
        /// Port to listen on
        #[arg(short, long, default_value = "3847")]
        port: u16,

        /// Bind address
        #[arg(long, default_value = "127.0.0.1")]
        bind: String,

        /// Enable CORS
        #[arg(long)]
        cors: bool,

        /// Allowed CORS origin(s). Repeat for multiple. Use "*" to allow any.
        #[arg(long, requires = "cors")]
        cors_origin: Vec<String>,
    },

    /// Attachment operations
    Attach {
        #[command(subcommand)]
        action: AttachCommands,
    },

    /// Research workflow operations
    Research {
        #[command(subcommand)]
        action: ResearchCommands,
    },

    /// Skill management operations
    Skill {
        #[command(subcommand)]
        action: SkillCommands,
    },

    /// Install the zkb Claude Code skill (shortcut for `zkb skill install`)
    #[command(name = "install-skill")]
    InstallSkill {
        /// Reinstall even if already installed
        #[arg(long)]
        force: bool,
    },

    /// Knowledge base health report
    Health {
        /// Show only the score (0-100)
        #[arg(long)]
        score_only: bool,
    },

    /// Synthesis and discovery operations
    Synthesize {
        #[command(subcommand)]
        action: SynthesizeCommands,
    },

    /// Multi-hop context retrieval
    Retrieve {
        /// Search query
        query: String,

        /// Maximum notes to retrieve
        #[arg(short, long, default_value = "10")]
        limit: usize,
    },

    /// Promote a note to a higher type
    Promote {
        /// Note slug or ID
        note: String,

        /// Target note type (permanent, literature)
        #[arg(long)]
        to: String,

        /// Reason for promotion
        #[arg(long)]
        context: Option<String>,

        /// Discard a fleeting note instead of promoting
        #[arg(long)]
        discard: bool,
    },

    /// Compute and show graph metrics
    Metrics {
        #[command(subcommand)]
        action: MetricsCommands,
    },

    /// Reconcile hand-edited mirror files against the canonical SQLite store
    #[command(name = "sync-mirror")]
    SyncMirror {
        /// `report` (default — list only), `overwrite`, or `import`
        #[arg(long, default_value = "report")]
        strategy: String,
    },

    /// Tenant (knowledge base) management
    Tenant {
        #[command(subcommand)]
        action: TenantCommands,
    },

    /// Start MCP server (stdio transport for AI agent integration)
    Mcp {
        /// Root directory for tenant registry (default: ~/.zkb/)
        #[arg(long)]
        root: Option<PathBuf>,
    },

    /// Backup and restore operations (requires --tenant)
    Backup {
        #[command(subcommand)]
        action: BackupCommands,
    },

    /// Git-aware vault operations
    Git {
        #[command(subcommand)]
        action: GitCommands,
    },
}

#[derive(Subcommand)]
pub enum BackupCommands {
    /// Create a backup to S3-compatible storage
    Create {
        /// S3 bucket name
        #[arg(long)]
        s3_bucket: String,

        /// S3 endpoint URL (for MinIO, Backblaze, etc.)
        #[arg(long)]
        s3_endpoint: Option<String>,

        /// S3 key prefix
        #[arg(long)]
        s3_prefix: Option<String>,

        /// S3 region
        #[arg(long)]
        s3_region: Option<String>,
    },

    /// Restore from S3-compatible storage
    Restore {
        /// S3 URL: s3://bucket/path/to/backup.db.zst
        #[arg(long)]
        from: String,

        /// S3 endpoint URL
        #[arg(long)]
        s3_endpoint: Option<String>,

        /// S3 region
        #[arg(long)]
        s3_region: Option<String>,
    },

    /// List available backups
    List {
        /// S3 bucket name
        #[arg(long)]
        s3_bucket: String,

        /// S3 endpoint URL
        #[arg(long)]
        s3_endpoint: Option<String>,

        /// S3 key prefix
        #[arg(long)]
        s3_prefix: Option<String>,

        /// S3 region
        #[arg(long)]
        s3_region: Option<String>,
    },
}

#[derive(Subcommand)]
pub enum SynthesizeCommands {
    /// Find notes sharing tags but not linked
    Gaps {
        /// Minimum shared tags to suggest connection
        #[arg(long, default_value = "2")]
        min_tags: u32,
    },

    /// Find transitive connection opportunities (A->B->C but not A->C)
    Transitive,

    /// Random walk exploration for serendipitous discovery
    Walk {
        /// Starting note slug (random if not specified)
        #[arg(long)]
        start: Option<String>,

        /// Number of steps
        #[arg(long, default_value = "10")]
        steps: u32,
    },

    /// Tag co-occurrence analysis
    Tags,

    /// Full synthesis agenda for agent consumption
    Agenda,

    /// Find dangling references (ideas to explore)
    Explore,
}

#[derive(Subcommand)]
pub enum MetricsCommands {
    /// Recompute all graph metrics (PageRank, degree, etc.)
    Compute,

    /// Show metrics for a specific note
    Show {
        /// Note slug or ID
        note: String,
    },
}

#[derive(ValueEnum, Clone, Copy)]
pub enum NoteSort {
    Updated,
    Created,
    Title,
}

#[derive(Subcommand)]
pub enum NoteCommands {
    /// Create a new note
    Create {
        /// Note title
        title: String,

        /// Note content (inline)
        #[arg(short, long)]
        content: Option<String>,

        /// Read content from stdin
        #[arg(long)]
        stdin: bool,

        /// Read content from file
        #[arg(long)]
        file: Option<PathBuf>,

        /// Tags to add
        #[arg(short, long)]
        tag: Vec<String>,

        /// Note type (permanent, fleeting, literature, structure)
        #[arg(long, default_value = "permanent")]
        note_type: String,

        /// Source URL (for literature notes)
        #[arg(long)]
        source_url: Option<String>,

        /// Source authors (comma-separated, for literature notes)
        #[arg(long)]
        source_authors: Option<String>,

        /// Folgezettel parent ID (auto-assigns child ID)
        #[arg(long)]
        parent: Option<String>,

        /// Open in editor after creation
        #[arg(short, long)]
        edit: bool,
    },

    /// Show a note
    Show {
        /// Note slug or ID
        note: String,

        /// Include metadata
        #[arg(long)]
        meta: bool,
    },

    /// Edit a note
    Edit {
        /// Note slug or ID
        note: String,
    },

    /// Delete a note
    Delete {
        /// Note slug or ID
        note: String,

        /// Skip confirmation (alias: --yes, -y)
        #[arg(long, short = 'y', visible_alias = "yes")]
        force: bool,
    },

    /// List all notes
    List {
        /// Filter by note type
        #[arg(long)]
        note_type: Option<String>,

        /// Filter by tag
        #[arg(short, long)]
        tag: Option<String>,

        /// Sort by newest update, newest creation, or title (A-Z)
        #[arg(long, value_enum, default_value_t = NoteSort::Updated)]
        sort: NoteSort,

        /// Maximum results
        #[arg(short, long, default_value = "50")]
        limit: usize,

        /// Offset for pagination
        #[arg(long, default_value = "0")]
        offset: usize,
    },

    /// Update note metadata
    Update {
        /// Note slug or ID
        note: String,

        /// New title
        #[arg(long)]
        title: Option<String>,

        /// New content
        #[arg(long)]
        content: Option<String>,

        /// Set note type
        #[arg(long)]
        note_type: Option<String>,

        /// Add tags
        #[arg(long)]
        add_tag: Vec<String>,

        /// Remove tags
        #[arg(long)]
        remove_tag: Vec<String>,
    },
}

#[derive(Subcommand)]
pub enum GraphCommands {
    /// Show neighbors of a note
    Neighbors {
        /// Note slug or ID
        note: String,

        /// Depth of traversal
        #[arg(short, long, default_value = "1")]
        depth: u32,

        /// Direction: outgoing, incoming, both
        #[arg(long, default_value = "both")]
        direction: String,
    },

    /// Find path between two notes
    Path {
        /// Source note
        from: String,

        /// Target note
        to: String,

        /// Maximum path length
        #[arg(long, default_value = "5")]
        max_length: u32,
    },

    /// Find orphan notes (no links)
    Orphans,

    /// Find broken links
    BrokenLinks,

    /// Export graph data
    Export {
        /// Output format: dot, json
        #[arg(long, default_value = "json")]
        format: String,
    },
}

#[derive(Subcommand)]
pub enum TagCommands {
    /// List all tags
    List {
        /// Sort by count
        #[arg(long)]
        by_count: bool,
    },

    /// Show notes with a tag
    Notes {
        /// Tag name
        tag: String,
    },

    /// Rename a tag
    Rename {
        /// Old tag name
        old: String,

        /// New tag name
        new: String,
    },

    /// Delete a tag
    Delete {
        /// Tag name
        tag: String,
    },
}

#[derive(Subcommand)]
pub enum TemplateCommands {
    /// List templates
    List,

    /// Show a template
    Show {
        /// Template name
        name: String,
    },

    /// Create a new template
    Create {
        /// Template name
        name: String,

        /// Template content (or read from stdin)
        #[arg(short, long)]
        content: Option<String>,

        /// Read content from stdin
        #[arg(long)]
        stdin: bool,

        /// Description
        #[arg(long)]
        description: Option<String>,
    },

    /// Apply a template to create a note
    Apply {
        /// Template name
        template: String,

        /// Note title
        title: String,

        /// Variable assignments (key=value)
        #[arg(short, long)]
        var: Vec<String>,
    },

    /// Delete a template
    Delete {
        /// Template name
        name: String,
    },
}

#[derive(Subcommand)]
pub enum AttachCommands {
    /// Upload an attachment
    Upload {
        /// Path to file to upload
        file: PathBuf,

        /// Link to note by slug or ID
        #[arg(long)]
        note: Option<String>,

        /// MIME type (auto-detected if not specified)
        #[arg(long)]
        mime_type: Option<String>,
    },

    /// Download an attachment
    Download {
        /// Attachment ID
        id: String,

        /// Destination path (defaults to original filename)
        #[arg(short, long)]
        dest: Option<PathBuf>,
    },

    /// List attachments
    List {
        /// Filter by note slug or ID
        #[arg(long)]
        note: Option<String>,

        /// Maximum results
        #[arg(short, long, default_value = "50")]
        limit: usize,
    },

    /// Link an attachment to a note
    Link {
        /// Attachment ID
        id: String,

        /// Note slug or ID to link to
        note: String,
    },

    /// Unlink an attachment from its note
    Unlink {
        /// Attachment ID
        id: String,
    },

    /// Delete an attachment
    Delete {
        /// Attachment ID
        id: String,

        /// Skip confirmation (alias: --yes, -y)
        #[arg(long, short = 'y', visible_alias = "yes")]
        force: bool,
    },
}

#[derive(Subcommand)]
pub enum ResearchCommands {
    /// Set research status for a note
    Status {
        /// Note slug or ID
        note: String,

        /// New status: unread, reading, processed, verified
        status: String,
    },

    /// Archive or unarchive a note
    Archive {
        /// Note slug or ID
        note: String,

        /// Unarchive instead of archive
        #[arg(long)]
        undo: bool,
    },

    /// Show research pipeline statistics
    Pipeline,

    /// List notes by research status
    List {
        /// Filter by status: unread, reading, processed, verified
        #[arg(long)]
        status: Option<String>,

        /// Show only archived notes
        #[arg(long)]
        archived: bool,
    },

    /// Show notes that cite a specific note
    Citing {
        /// Note slug or ID
        note: String,
    },

    /// Show citations (outgoing) from a note
    Citations {
        /// Note slug or ID
        note: String,
    },

    /// Set source metadata for a note
    SetSource {
        /// Note slug or ID
        note: String,

        /// Source URL
        #[arg(long)]
        url: Option<String>,

        /// Authors (comma-separated)
        #[arg(long)]
        authors: Option<String>,

        /// Publication date
        #[arg(long)]
        date: Option<String>,

        /// Confidence score (1-5)
        #[arg(long)]
        confidence: Option<u8>,

        /// Reliability score (1-5)
        #[arg(long)]
        reliability: Option<u8>,
    },
}

#[derive(Subcommand)]
pub enum SkillCommands {
    /// List embedded skill information
    List,

    /// Install skill to ~/.claude/skills/
    Install {
        /// Force reinstall even if up to date
        #[arg(long)]
        force: bool,
    },

    /// Uninstall skill from ~/.claude/skills/
    Uninstall,

    /// Show skill details
    Show {
        /// Show raw SKILL.md content
        #[arg(long)]
        raw: bool,
    },

    /// Check sync status between installed and embedded
    Status,

    /// Update skill if outdated
    Update,

    /// Export skill to a directory
    Export {
        /// Output directory
        output: PathBuf,
    },
}

#[derive(Subcommand)]
pub enum GitCommands {
    /// Reconcile vault after git operations
    Reconcile {
        /// Strategy: report, import, or overwrite
        #[arg(long, default_value = "import")]
        strategy: String,
    },

    /// Show git status for the vault
    Status,

    /// Initialize git integration (.gitignore)
    Init,
}

#[derive(Subcommand)]
pub enum TenantCommands {
    /// Create a new tenant (knowledge base)
    Create {
        /// Tenant name (lowercase alphanumeric + hyphens)
        name: String,

        /// Description
        #[arg(long)]
        description: Option<String>,
    },

    /// List all tenants
    List,

    /// Show tenant details
    Info {
        /// Tenant name
        name: String,
    },

    /// Delete a tenant
    Delete {
        /// Tenant name
        name: String,

        /// Also delete vault data
        #[arg(long)]
        force: bool,
    },
}
