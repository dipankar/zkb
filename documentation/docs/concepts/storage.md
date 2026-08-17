# Storage Architecture

zkb uses a hybrid storage system combining SQLite and content-addressed storage (CAS).

## Overview

```
.zkb/
├── zkb.db           # SQLite database
├── cas/
│   └── blobs/       # Content-addressed blobs
└── attachments/     # Uploaded files
```

## Content-Addressed Storage (CAS)

Note content is stored using content-addressing:

1. Content is hashed with **BLAKE3**
2. The hash becomes the storage key
3. Content is stored in `cas/blobs/`

### Benefits

| Benefit | Description |
|---------|-------------|
| **Deduplication** | Identical content stored once |
| **Integrity** | Hash verifies content hasn't changed |
| **Immutability** | Content identified by hash is immutable |
| **Efficient sync** | Only transfer content by hash |

### How It Works

When you save a note:

```
Content: "Hello, world"
    ↓
BLAKE3 hash: "af1349b9f5f9a1a6..."
    ↓
Stored at: cas/blobs/af/1349b9f5f9a1a6...
```

The hash prefix is used for directory sharding to avoid too many files in one directory.

## SQLite Database

The `zkb.db` file stores:

### Notes Table

- Note ID (ULID)
- Title
- Slug
- Note type
- Content hash (pointer to CAS)
- Timestamps

### Links Table

- Source note ID
- Target slug
- Link type (wiki or citation)
- Display text

### Tags Table

- Note ID
- Tag name

### Full-Text Search

SQLite FTS5 virtual table for full-text search:

- Indexes title and content
- Supports phrase queries
- Relevance ranking

### Research Metadata

- Research status
- Archive flag
- Source metadata (URL, authors, etc.)

## Attachments

Attachments are stored separately from CAS:

```
.zkb/attachments/
└── 01HXYZ.../           # Attachment ID
    └── original-filename.pdf
```

Attachment metadata is stored in SQLite:

- Attachment ID
- Original filename
- MIME type
- Size
- Associated note (optional)

## Data Integrity

### Verifying Content

Since content is addressed by hash, you can verify integrity:

1. Read the content
2. Compute BLAKE3 hash
3. Compare with stored hash

If they differ, the content was corrupted.

### Backup Recommendations

To backup a vault:

1. **Copy the entire vault directory** - Includes all data
2. **Or copy `.zkb/`** - Database and content only

!!! warning
    Don't modify files in `.zkb/` directly. Use zkb commands to maintain consistency.

## Performance

### Why This Design?

| Component | Optimized For |
|-----------|--------------|
| SQLite | Queries, relationships, search |
| CAS | Content storage, deduplication |
| FTS5 | Full-text search |

### Scalability

The design scales well:

- **10,000+ notes**: No problem
- **Large content**: CAS handles efficiently
- **Many links**: SQLite indexes optimize queries
- **Full-text search**: FTS5 handles large corpora

## Technical Details

### BLAKE3

BLAKE3 is chosen for:

- Speed: Faster than SHA-256
- Security: Cryptographically secure
- Simplicity: No configuration needed

### ULID

Note IDs use ULIDs (Universally Unique Lexicographically Sortable Identifiers):

- Time-ordered: Sort by ID = sort by creation time
- Unique: No collisions
- URL-safe: Base32 encoding

Example: `01HXYZ1234567890ABCDEFG`

### SQLite Features Used

- **FTS5**: Full-text search
- **Virtual tables**: FTS5 integration
- **Triggers**: Automatic link updates
- **Indexes**: Query optimization
