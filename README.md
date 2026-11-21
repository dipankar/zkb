# zkb - Zettelkasten Knowledge Base

![Rust](https://img.shields.io/badge/rust-1.85+-orange.svg)
![License](https://img.shields.io/badge/license-MIT%2FApache--2.0-blue.svg)

A strict Zettelkasten CLI built in Rust, designed for AI agents. Multi-tenant, MCP-native, with graph analytics, quality scoring, and S3 backup.

Follows the methodology from Kadavy's *Digital Zettelkasten* (2021) and Ahrens' *How to Take Smart Notes* (2017).

## Architecture

```
~/.zkb/
  tenants.db                          # tenant registry
  vaults/
    research/
      .zkb/
        zkb.db                        # canonical: SQLite (notes, links, tags, metrics)
        attachments.pack              # compact binary pack file
        vault.lock                    # advisory cross-process write lock
        mirror.state                  # mirror checksums for drift detection
      notes/
        attention.md                  # grep-friendly mirror (read-only contract)
        transformer.md
```

Each tenant is a fully isolated knowledge base. SQLite is the canonical store; a grep-friendly **filesystem mirror** under `notes/<slug>.md` is emitted on every library write so agents can `rg` / `cat` / read notes directly without going through SQLite. Hand-edits to the mirror are tolerated but detected as drift on the next library write.

### Storage contract

- **Read freely** — `rg`, `cat`, `tail`, `wc`, editors all work on `notes/*.md`. Agents and external tools should prefer filesystem reads where possible.
- **Write through the library** — all mutations go through `zkb-lib` actions (or `NoteService` directly). The library acquires `vault.lock` for the write, updates SQLite in a transaction, then re-emits the mirror file atomically and updates `mirror.state`. Concurrent writers fail fast with `Error::VaultLocked` rather than racing.
- **Disable mirror** — for embedded/ephemeral KBs, open with `VaultOptions { mirror: false }`.

## Quick Start

```bash
# Install
cargo install --path crates/zkb-cli

# Create a knowledge base
zkb tenant create research --description "AI research notes"

# Create notes
zkb -T research note create "Attention Mechanism" \
  -c "Self-attention allows each position to attend to all positions [[transformer-architecture]]" \
  --tag ai --tag nlp

zkb -T research note create "Transformer Architecture" \
  -c "Based on [[attention-mechanism]], introduced in Vaswani et al." \
  --note-type literature \
  --source-url "https://arxiv.org/abs/1706.03762" \
  --source-authors "Vaswani, Shazeer, Parmar"

# Check knowledge base quality
zkb -T research health

# Discover connections
zkb -T research synthesize agenda

# Multi-hop context retrieval
zkb -T research retrieve "attention in transformers"

# Start MCP server for AI agent integration
zkb mcp
```

## Features

| Feature | Description |
|---------|-------------|
| **Strict Zettelkasten** | 4 note types: permanent, fleeting, literature, structure |
| **Multi-tenant** | Multiple isolated knowledge bases via `--tenant` |
| **MCP Server** | 18 tools for AI agent integration (stdio transport) |
| **Quality Scoring** | Health score (0-100) with 6 weighted metrics |
| **Synthesis Engine** | Semantic gaps, transitive connections, random walk, tag co-occurrence |
| **Multi-hop Retrieval** | FTS5 search + link expansion for context-aware retrieval |
| **Graph Analytics** | PageRank, degree centrality, community detection |
| **Promotion Workflow** | fleeting -> literature -> permanent with quality gates |
| **Folgezettel** | Luhmann-style branching IDs for thought threads |
| **S3 Backup** | Compressed backup/restore to any S3-compatible storage |
| **Pack File Attachments** | Compact append-only binary format (no loose files, no BLOBs) |
| **Full-text Search** | FTS5 with porter stemming and unicode support |
| **Wiki-style Links** | `[[target]]`, `[[target\|display]]`, `[[^citation]]` |
| **REST API** | Axum HTTP server with JSON responses |

## Note Types

| Type | Purpose | Rules |
|------|---------|-------|
| `permanent` | Atomic, self-contained ideas | Must link to other notes |
| `fleeting` | Quick captures | Must be processed or discarded (3-day default) |
| `literature` | Notes from sources | Must have source URL or authors |
| `structure` | Maps of Content / indexes | Organizes clusters of permanent notes |

## CLI Commands

### Tenant Management
```
zkb tenant create <name>          # create knowledge base
zkb tenant list                   # list all tenants
zkb tenant info <name>            # show details
zkb tenant delete <name> [--force]
```

### Note Operations
```
zkb -T <tenant> note create <title> -c <content> [--note-type <type>] [--tag <tag>]
zkb -T <tenant> note show <slug>
zkb -T <tenant> note edit <slug>
zkb -T <tenant> note list [--note-type <type>] [--tag <tag>]
zkb -T <tenant> note update <slug> [--title <new>] [--content <new>]
zkb -T <tenant> note delete <slug>
```

### Quality & Synthesis
```
zkb -T <tenant> health                    # quality score + report
zkb -T <tenant> health --score-only       # just 0-100
zkb -T <tenant> synthesize agenda         # full discovery agenda
zkb -T <tenant> synthesize gaps           # notes sharing tags but not linked
zkb -T <tenant> synthesize transitive     # A->B->C but not A->C
zkb -T <tenant> synthesize walk           # random walk exploration
zkb -T <tenant> synthesize tags           # tag co-occurrence
zkb -T <tenant> synthesize explore        # dangling references
```

### Search & Retrieval
```
zkb -T <tenant> search <query>            # full-text search
zkb -T <tenant> retrieve <query>          # multi-hop context retrieval
zkb -T <tenant> backlinks <slug>          # incoming links
```

### Workflow
```
zkb -T <tenant> promote <slug> --to permanent    # promote note type
zkb -T <tenant> promote <slug> --discard         # discard fleeting note
zkb -T <tenant> metrics compute                  # PageRank + degree
zkb -T <tenant> metrics show <slug>              # show note metrics
```

### Graph, Tags, Templates, Daily Notes
```
zkb -T <tenant> graph neighbors <slug>
zkb -T <tenant> graph path <from> <to>
zkb -T <tenant> graph orphans
zkb -T <tenant> tag list
zkb -T <tenant> template apply <name> <title>
zkb -T <tenant> daily [--create]
```

### Attachments
```
zkb -T <tenant> attach upload <file>
zkb -T <tenant> attach download <id> --dest <path>
zkb -T <tenant> attach list
```

### Backup & Restore
```
zkb -T <tenant> backup create --s3-bucket <bucket> [--s3-endpoint <url>]
zkb -T <tenant> backup list --s3-bucket <bucket>
zkb -T <tenant> backup restore --from s3://bucket/path
```

### Server
```
zkb -T <tenant> serve [--port 3847]       # HTTP REST API
zkb mcp                                    # MCP server (stdio)
```

### Mirror reconciliation

```
zkb -T <tenant> sync-mirror                    # report drifted slugs
zkb -T <tenant> sync-mirror --strategy overwrite   # discard hand-edits, restore canonical
zkb -T <tenant> sync-mirror --strategy import      # promote hand-edits into SQLite
```

When a user or agent hand-edits `<vault>/notes/<slug>.md` directly, the BLAKE3 checksum tracked in `mirror.state` no longer matches the on-disk file. `sync-mirror` lets the caller pick a reconciliation policy in bulk before triggering further library writes.

### Claude Code skill
```
zkb install-skill [--force]                # install zkb skill to ~/.claude/skills/zkb/
zkb skill status                           # show installed/embedded sync state
zkb skill list                             # show embedded skill metadata
zkb skill update                           # bring installed skill up to date
zkb skill uninstall
```

## MCP Server

The MCP server exposes zkb as tools for AI agents via stdio transport.

### Setup (Claude Desktop)

```json
{
  "mcpServers": {
    "zkb": {
      "command": "zkb",
      "args": ["mcp"]
    }
  }
}
```

### Available Tools

| Tool | Description |
|------|-------------|
| `list_tenants` | List all knowledge bases |
| `create_tenant` | Create a new knowledge base |
| `create_note` | Create a note with quality warnings |
| `get_note` | Get note with full content and links |
| `update_note` | Update title, content, or tags |
| `delete_note` | Delete a note |
| `list_notes` | List with type/tag filtering |
| `search` | Full-text search |
| `retrieve_context` | Multi-hop context retrieval |
| `health` | Quality score and health report |
| `synthesize_agenda` | Full discovery agenda |
| `synthesize_gaps` | Semantic gap suggestions |
| `synthesize_walk` | Random walk exploration |
| `promote` | Promote note type |
| `backlinks` | Incoming links |
| `metrics_compute` | PageRank + degree centrality |

All tools (except `list_tenants`/`create_tenant`) take a `tenant` parameter.

## Health Score

The health score (0-100) measures knowledge base quality:

| Weight | Metric | Description |
|--------|--------|-------------|
| 30% | Connectivity | % of notes reachable from structure notes |
| 20% | Link density | Average links per note (target: 3-5) |
| 15% | No orphans | % of notes with at least one link |
| 15% | Processing | % of fleeting notes processed within threshold |
| 10% | Sources | % of literature notes with source metadata |
| 10% | Atomicity | % of notes within word limit |

## Storage

- **Notes & metadata**: SQLite database (`zkb.db`)
- **Attachments**: Append-only pack file (`attachments.pack`) -- no loose files, no BLOBs
- **Tenant registry**: Separate SQLite (`tenants.db`)

## Crate Structure

| Crate | Purpose |
|-------|---------|
| `zkb-core` | Domain types, parsers, quality rules, metric types |
| `zkb-storage` | SQLite vault, `Mirror` (filesystem mirror), `WriteGuard` (fs2 lock), `TenantRegistry`, `PackFile` |
| `zkb-notes` | Note CRUD, attachments, promote, folgezettel, daily notes, import, user templates, graph helpers, research workflow — acquires write lock + emits mirror on writes |
| `zkb-search` | Full-text search and multi-hop retrieval |
| `zkb-synthesis` | Health scoring, synthesis (gaps/transitive/walk/tags), graph metrics |
| `zkb-skills` | Embedded Claude Code skill packaging + install/manifest logic |
| `zkb-templates` | Built-in note templates (8 defaults) with pure render API |
| `zkb-api` | Shared HTTP request/response types |
| `zkb-server` | Axum REST API server |
| `zkb-backup` | S3 backup/restore with zstd compression |
| `zkb-mcp` | MCP server (18 tools via rmcp) |
| `zkb-lib` | **Single-dependency facade** for external Rust programs — `Zkb` ergonomic wrapper + `actions::*` mirroring every CLI command. Optional `server`/`mcp`/`backup` features. |
| `zkb-cli` | CLI binary (depends only on `zkb-lib`) |

## Library use (external Rust programs)

External programs depend on **`zkb-lib`** alone:

```toml
[dependencies]
zkb-lib = { git = "..." }                 # core API
# zkb-lib = { ..., features = ["full"] }  # add when you need server/mcp/backup
```

```rust
use zkb_lib::{actions, Zkb};

// Open a tenant via the registry (default root: ~/.zkb/)
let zkb = Zkb::open_tenant(None, "research")?;

// Common path: Zkb wrapper
let note = zkb.create_note("Attention", "Self-attention links to [[transformer]]")?;
let hits = zkb.search("attention", 10)?;
let report = zkb.health()?;

// Or use the action layer (1:1 with CLI commands, returns Serialize-able outputs)
let out = actions::note_create(&zkb, actions::NoteCreateArgs {
    title: "Transformer".into(),
    content: "Built on [[attention]]".into(),
    tags: vec!["ai".into()],
    ..Default::default()
})?;

// Apply a built-in template
let applied = actions::template_apply(&zkb, actions::TemplateApplyArgs {
    template: "meeting-notes".into(),
    title: "Q3 review".into(),
    vars: [("attendees".into(), "Alice, Bob".into())].into(),
    ..Default::default()
})?;
```

Every CLI command has a sibling `zkb_lib::actions::*` function — the CLI is a thin clap adapter on top. See `examples/lib_consumer/` for a working smoke test.

### Type-state write sessions

For batches of mutations, hold a `WriteSession` to acquire the cross-process lock
once for the whole batch — the type proves at compile time that the lock is held.

```rust
use zkb_lib::Zkb;

let zkb = Zkb::open_tenant(None, "research")?;

let read = zkb.vault().read_session();
let write = read.upgrade()?;          // acquires <vault>/.zkb/vault.lock

// … many `actions::*` mutation calls within the same lock context …

drop(write);                            // releases the lock
```

For one-shot writes, the existing `actions::*` / `Zkb::*` methods still work fine
— they acquire the lock internally. The session API is for callers who want the
explicit batched lifecycle (`Closed → Reader → Writer → Reader → …`).

### Backend-portable reads via `zkb-core::Storage`

For consumers who want code that works against multiple backends (SQLite today,
in-memory for tests, a remote API tomorrow), `zkb-core` defines three read
traits — [`NoteRepository`], [`LinkGraph`], [`SearchIndex`] — plus the
super-trait `Storage`. The default implementation, `zkb_storage::SqliteStorage`,
ships with the workspace; alternative backends only need to implement the
traits.

```rust
use zkb_lib::Zkb;
use zkb_lib::zkb_core::{NoteQuery, NoteRepository, SearchIndex};

let zkb = Zkb::open_tenant(None, "research")?;
let storage = zkb.storage();   // -> impl NoteRepository + LinkGraph + SearchIndex

// Generic over backend
fn audit<S: NoteRepository + SearchIndex>(s: &S) -> anyhow::Result<()> {
    let total = NoteRepository::count(s, &NoteQuery::default())?;
    let stale = SearchIndex::count(s, "TODO")?;
    println!("notes: {total}, TODOs: {stale}");
    Ok(())
}
audit(&storage)?;
```

Mutations stay through `Zkb`/`actions::*` — those hold the cross-process lock
and mirror invariants and aren't part of the trait surface.

### Built-in templates

Eight defaults ship in `zkb-templates`: `permanent`, `literature`, `fleeting`, `structure`, `daily`, `meeting-notes`, `decision-record`, `project-plan`. Run `zkb -T <tenant> template list` to see them; user-authored templates in the vault SQLite shadow built-ins of the same name.

## Building

```bash
# Requirements: Rust 1.85+
cargo build --release

# Run tests (150+ tests)
cargo test

# Install
cargo install --path crates/zkb-cli
```

## License

MIT OR Apache-2.0
