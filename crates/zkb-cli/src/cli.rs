//! CLI argument definitions

use std::path::PathBuf;

use clap::{Parser, Subcommand, ValueEnum};

#[derive(Parser)]
#[command(name = "zkb")]
#[command(about = "Zettelkasten Knowledge Base Manager")]
#[command(version)]
#[command(propagate_version = true)]
pub struct Cli {
    /// Path to the knowledge base vault
    #[arg(short, long, env = "ZKB_VAULT", global = true)]
    pub vault: Option<PathBuf>,

    /// Output format
    #[arg(short, long, default_value = "human", global = true)]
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

        /// Create readable markdown files alongside CAS
        #[arg(long)]
        with_files: bool,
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

        /// Enable CORS for all origins
        #[arg(long)]
        cors: bool,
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

        /// Note type (permanent, fleeting, literature, hub)
        #[arg(long, default_value = "permanent")]
        note_type: String,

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

        /// Skip confirmation
        #[arg(long)]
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

        /// Sort order (updated, created, title)
        #[arg(long, default_value = "updated")]
        sort: String,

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

        /// Output path (defaults to original filename)
        #[arg(short, long)]
        output: Option<PathBuf>,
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

        /// Skip confirmation
        #[arg(long)]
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
