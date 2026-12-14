# Storage Architecture

zkb uses SQLite for all structured data and a pack file for binary attachments. There is no content-addressed storage (CAS) layer -- note content lives directly in the SQLite database.

## Overview

```
~/.zkb/
├── tenants.db              # Tenant registry (all knowledge bases)
└── tenants/
    └── <tenant-name>/
        ├── zkb.db              # SQLite database (notes, links, tags, etc.)
        └── attachments.pack    # Binary pack file for attachments
```

## Tenant Registry

The tenant registry at `~/.zkb/tenants.db` is a SQLite database that tracks all knowledge bases. Each tenant is an independent knowledge base with its own `zkb.db` and `attachments.pack`.

```bash
# Create a new tenant
zkb tenant create research

# List all tenants
zkb tenant list

# All note commands require a tenant
zkb note create -T research --title "My Note" --type permanent
```

The `--tenant` (or `-T`) flag selects the active tenant for every command.

## SQLite Database

The `zkb.db` file is the single source of truth for all structured data. Note content is stored directly in the `notes.content` column -- there is no separate file layer.

### Schema v4 Tables

| Table | Purpose |
|-------|---------|
| `schema_version` | Tracks schema version for migrations |
| `notes` | Note content, metadata, Folgezettel IDs, promotion history |
| `links` | Reference, citation, continuation, and structure links |
| `tags` | Tag definitions |
| `note_tags` | Many-to-many junction between notes and tags |
| `sequences` | Ordered collections of notes |
| `sequence_items` | Notes within a sequence, with position |
| `templates` | Note templates with variables |
| `daily_notes` | Maps dates to daily note IDs |
| `attachments` | Attachment metadata (filename, hash, pack offset) |
| `notes_fts` | FTS5 virtual table for full-text search |
| `promotion_history` | Audit trail of note type promotions |
| `node_metrics` | Precomputed graph metrics (degree, PageRank; betweenness and cluster columns reserved) |
| `clusters` | Reserved for community detection (not yet populated) |
| `suggestions` | Agent-facing connection suggestions |

### Notes Table

The notes table stores everything about a note in one place:

- `id` -- ULID (time-ordered unique identifier)
- `title` -- Human-readable title
- `slug` -- URL-friendly identifier, derived from title
- `content` -- Full Markdown content (stored directly, not via CAS)
- `content_hash` -- BLAKE3 hash of the content (for integrity checks)
- `note_type` -- One of: `permanent`, `fleeting`, `literature`, `structure`
- `folgezettel_id` -- Optional Luhmann-style address (e.g., `1a1`)
- `source_url`, `source_authors` -- For literature notes
- `promoted_from`, `promoted_at` -- Promotion provenance
- `created_at`, `updated_at` -- Timestamps

### Links Table

Stores relationships between notes:

- `source_note_id` -- The note containing the link
- `target_slug` -- Slug of the linked note
- `target_note_id` -- Resolved note ID (NULL if target does not exist)
- `link_type` -- One of: `reference`, `citation`, `continuation`, `structure`
- `context` -- Surrounding text where the link appears
- `line_number` -- Line in the source note

### Full-Text Search

SQLite FTS5 powers full-text search:

- Indexes title, content, and tags
- Supports phrase queries and boolean operators
- Uses Porter stemming with Unicode support
- Relevance ranking via BM25

```bash
zkb search -T research "knowledge management"
```

## Pack File for Attachments

Binary attachments (images, PDFs, etc.) are stored in an append-only pack file at `.zkb/attachments.pack`. This avoids cluttering the filesystem with loose files and keeps all binary data in a single, portable file.

### Pack File Format

```
[Header: 8 bytes] [Entry]* 

Header: ZKBPACK (7 bytes) + version (1 byte)
Entry:  BLAKE3 hash (32 bytes) + size (8 bytes big-endian) + data (N bytes)
```

### How It Works

1. When you attach a file, its data is appended to the pack file
2. The BLAKE3 hash and pack offset are recorded in the `attachments` table
3. Reading an attachment seeks to the stored offset and reads the entry
4. Identical files are deduplicated by content hash -- the same data is stored only once

### Compaction

Over time, deleted attachments leave gaps. Run compaction to reclaim space:

```bash
zkb maintenance compact -T research
```

Compaction rewrites the pack file, keeping only entries referenced by current attachments. It uses an atomic rename to avoid corruption.

## Data Integrity

### Content Hashing

Every note's content is hashed with BLAKE3 when saved. The hash is stored in `content_hash` and can be used to verify integrity:

1. Read the content from `notes.content`
2. Compute BLAKE3 hash
3. Compare with `notes.content_hash`

If they differ, the content was corrupted.

### BLAKE3

BLAKE3 is used throughout zkb for content hashing:

- Faster than SHA-256
- Cryptographically secure
- No configuration needed

### ULID

Note IDs use ULIDs (Universally Unique Lexicographically Sortable Identifiers):

- Time-ordered: sort by ID = sort by creation time
- Unique: no collisions
- URL-safe: Base32 encoding

Example: `01HXYZ1234567890ABCDEFG`

## Backup

To back up a tenant:

1. **Copy the tenant directory** -- includes `zkb.db` and `attachments.pack`
2. **Or use SQLite backup** -- `sqlite3 zkb.db ".backup backup.db"` for the database, then copy the pack file separately

!!! warning
    Do not modify files in the `.zkb/` directory directly. Use zkb commands to maintain consistency between the database and pack file.

## Performance

### Why This Design?

| Component | Optimized For |
|-----------|--------------|
| SQLite | Queries, relationships, search, atomic transactions |
| Pack file | Compact binary storage, sequential writes, easy backup |
| FTS5 | Full-text search with relevance ranking |

### Scalability

The design scales well:

- **10,000+ notes**: SQLite handles this easily
- **Large content**: Stored directly in the database, no file I/O overhead
- **Many links**: Indexed for fast traversal
- **Full-text search**: FTS5 handles large corpora efficiently
- **Attachments**: Pack file avoids filesystem inode limits

### SQLite Features Used

- **FTS5**: Full-text search with Porter stemming
- **Foreign keys**: Referential integrity between tables
- **Indexes**: Query optimization on slugs, types, timestamps
- **Unique constraints**: Folgezettel IDs, slugs, sequence positions
- **Transactions**: Atomic multi-table updates
