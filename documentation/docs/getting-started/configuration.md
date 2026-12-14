# Configuration

## Multi-Tenant Architecture

zkb uses a multi-tenant model where each **tenant** is an isolated knowledge base with its own SQLite database and pack file. Tenants are registered in a global registry.

### Tenant Registry

The tenant registry lives at `~/.zkb/tenants.db` (a SQLite database). It maps tenant names to their vault directories.

```bash
# Create a tenant
zkb tenant create myproject --description "My research project"

# List tenants
zkb tenant list

# Show tenant details
zkb tenant info myproject

# Delete a tenant
zkb tenant delete myproject
```

Each tenant's data is stored under the root directory:

```
~/.zkb/
├── tenants.db              # Global tenant registry
├── myproject/
│   ├── vault.toml          # Vault configuration
│   ├── zkb.db              # SQLite database (notes, links, tags, FTS5)
│   └── attachments.pack    # Pack file for attachment data
└── another-project/
    ├── vault.toml
    ├── zkb.db
    └── attachments.pack
```

### Root Path Resolution

The root directory (where `tenants.db` and tenant vaults live) is resolved in this order:

1. `--root <PATH>` command-line flag (highest priority)
2. `ZKB_ROOT` environment variable
3. `~/.zkb/` (default)

## Command-Line Options

### Global Options

These options apply to all commands:

| Option | Description |
|--------|-------------|
| `-T, --tenant <NAME>` | Tenant name (required for most commands) |
| `--root <PATH>` | Root directory for tenant registry |
| `-o, --output <FORMAT>` | Output format: `human` or `json` (default: `human`) |
| `--verbose` | Enable debug logging |

### Environment Variables

| Variable | Description |
|----------|-------------|
| `ZKB_TENANT` | Default tenant name (avoids passing `-T` on every command) |
| `ZKB_ROOT` | Root directory for tenant registry (default: `~/.zkb/`) |
| `ZKB_OUTPUT` | Default output format (`human` or `json`); `-o` overrides it |
| `EDITOR` | Editor for `zkb note create -e` and `zkb note edit` (default: `vi`) |

Set `ZKB_TENANT` to avoid repeating the tenant flag:

```bash
export ZKB_TENANT=myproject

# These are now equivalent:
zkb -T myproject note list
zkb note list
```

## Vault Configuration

Each tenant has a `vault.toml` file with these settings:

```toml
default_note_type = "permanent"
fleeting_stale_days = 3
atomicity_word_limit = 300
```

### Configuration Fields

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `default_note_type` | string | `"permanent"` | Default type when creating notes without `--note-type` |
| `fleeting_stale_days` | integer | `3` | Days before a fleeting note is flagged as stale by `health` |
| `atomicity_word_limit` | integer | `300` | Word count threshold for atomicity warnings in `health` |

### Note Types

zkb supports four note types:

| Type | Purpose |
|------|---------|
| `permanent` | Core knowledge, well-developed ideas |
| `fleeting` | Quick captures, to be reviewed and promoted or discarded |
| `literature` | Notes about external sources (books, papers, articles) |
| `structure` | Index notes that organize and link other notes |

## Output Formats

### Human Output (Default)

Human-readable output for interactive use:

```bash
zkb -T myproject note list
```

```
 ID                          TITLE                    TYPE       TAGS
 01HXYZ...                   My First Note            permanent  knowledge
 01HXYZ...                   Quick Thought            fleeting
```

### JSON Output

Machine-readable output for scripting and AI agents:

```bash
zkb -T myproject -o json note list
```

```json
{
  "success": true,
  "data": [
    {
      "id": "01HXYZ...",
      "title": "My First Note",
      "slug": "my-first-note",
      "note_type": "permanent",
      "tags": ["knowledge"]
    }
  ]
}
```

JSON output is particularly useful when piping to `jq` or when consumed by the MCP server.

## Database

The SQLite database (`zkb.db`) in each tenant vault stores:

- Note metadata (titles, types, timestamps, slugs)
- Note content (stored directly in the database)
- Link relationships between notes
- Tag associations
- Full-text search index (FTS5)
- Attachment metadata
- Folgezettel parent/child relationships

!!! warning "Don't edit directly"
    Avoid modifying `zkb.db` directly. Use zkb commands to ensure consistency.

## Attachment Storage

Attachments are stored in a binary **pack file** (`attachments.pack`) rather than as loose files on disk. Each entry in the pack file contains:

- A BLAKE3 content hash (32 bytes)
- The data size (8 bytes)
- The raw file data

This format provides compact storage, content-addressable lookups, and easy backup. Use the `zkb attach` commands to manage attachments.

## Server Configuration

The `zkb serve` command accepts these options:

| Option | Description | Default |
|--------|-------------|---------|
| `--port <PORT>` | Port to bind | 3847 |
| `--bind <ADDR>` | Address to bind | 127.0.0.1 |
| `--cors` | Enable CORS headers | disabled |

### Examples

```bash
# Default: localhost only
zkb -T myproject serve

# Allow external connections
zkb -T myproject serve --bind 0.0.0.0

# Custom port with CORS
zkb -T myproject serve --port 8080 --cors
```

## MCP Server

The MCP server runs over stdio transport for AI agent integration:

```bash
zkb -T myproject mcp
```

Configure it in Claude Desktop or other MCP-compatible clients:

```json
{
  "mcpServers": {
    "zkb": {
      "command": "zkb",
      "args": ["mcp", "-T", "myproject"]
    }
  }
}
```

## Note Slugs

Notes are identified by **slugs** -- URL-friendly identifiers derived from titles:

| Title | Slug |
|-------|------|
| "My First Note" | `my-first-note` |
| "What is Zettelkasten?" | `what-is-zettelkasten` |
| "2024-01-15" | `2024-01-15` |

Slugs must be unique within a tenant.
