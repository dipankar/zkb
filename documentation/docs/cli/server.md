# serve & more

Server, initialization, and utility commands.

## serve {#serve}

Start the HTTP REST API server.

### Synopsis

```bash
zkb serve [OPTIONS]
```

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `-p, --port <PORT>` | Port to listen on | 3847 |
| `--bind <ADDR>` | Address to bind | 127.0.0.1 |
| `--cors` | Enable CORS for all origins | disabled |

### Examples

```bash
# Default: localhost:3847
zkb serve

# Custom port
zkb serve --port 8080

# Allow external connections
zkb serve --bind 0.0.0.0

# Enable CORS for web clients
zkb serve --cors

# All options
zkb serve --port 8080 --bind 0.0.0.0 --cors
```

### Output

```
Starting zkb server...
Listening on http://127.0.0.1:3847

API endpoints:
  GET  /api/notes          - List notes
  POST /api/notes          - Create note
  GET  /api/notes/:id      - Get note
  ...

Press Ctrl+C to stop
```

### API Documentation

See the [API Reference](../api/index.md) for complete endpoint documentation.

---

## mcp {#mcp}

Start the MCP (Model Context Protocol) server for integration with AI assistants and tools.

### Synopsis

```bash
zkb mcp [OPTIONS]
```

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `--transport <TYPE>` | Transport type: `stdio`, `sse` | `stdio` |
| `-p, --port <PORT>` | Port for SSE transport | 3848 |

### Description

The MCP server exposes zkb functionality through the Model Context Protocol, allowing AI assistants (such as Claude) to interact with your knowledge base directly. It provides tools for creating notes, searching, managing links, and more.

### Examples

```bash
# Start MCP server with stdio transport (default)
zkb mcp

# Start MCP server with SSE transport
zkb mcp --transport sse

# SSE on custom port
zkb mcp --transport sse --port 9000
```

### Output (stdio)

The MCP server communicates via stdin/stdout using JSON-RPC. No human-readable output is produced.

### Output (SSE)

```
Starting zkb MCP server (SSE)...
Listening on http://127.0.0.1:3848/sse

Press Ctrl+C to stop
```

### Integration

To use the MCP server with Claude Desktop or other MCP-compatible clients, add it to your MCP configuration:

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

---

## init {#init}

Initialize a new knowledge base vault.

### Synopsis

```bash
zkb init [PATH]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `[PATH]` | Path for new vault (default: current directory) |

### Examples

```bash
# Initialize in current directory
zkb init

# Initialize in new directory
zkb init my-knowledge-base
```

### Output

```
Initialized new vault at: /path/to/my-knowledge-base

Created:
  .zkb/zkb.db      - Database

Get started:
  zkb tenant create my-kb
  zkb -T my-kb note create "My First Note"
```

---

## daily {#daily}

Create or access daily notes.

### Synopsis

```bash
zkb -T <tenant> daily [DATE] [OPTIONS]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `[DATE]` | Date in YYYY-MM-DD format (default: today) |

### Options

| Option | Description |
|--------|-------------|
| `--create` | Create if doesn't exist |
| `--template <NAME>` | Template to use for new daily notes |

### Examples

```bash
# Today's daily note
zkb -T my-kb daily

# Specific date
zkb -T my-kb daily 2024-01-15

# Create if missing
zkb -T my-kb daily --create

# Create with template
zkb -T my-kb daily --create --template daily

# Create specific date with template
zkb -T my-kb daily 2024-01-15 --create --template daily
```

### Output

If the daily note exists:

```
Daily note for 2024-01-15:

# 2024-01-15

## Morning

Started work on the new feature...
```

If it doesn't exist:

```
No daily note for 2024-01-15

Use --create to create one:
  zkb -T my-kb daily 2024-01-15 --create
```

---

## import {#import}

Import notes from a directory of markdown files.

### Synopsis

```bash
zkb -T <tenant> import <PATH> [OPTIONS]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `<PATH>` | Directory to import from |

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `--pattern <GLOB>` | File pattern | `**/*.md` |
| `--dry-run` | Preview without importing | false |

### Examples

```bash
# Import all markdown files
zkb -T my-kb import ./old-notes/

# Import specific pattern
zkb -T my-kb import ./notes/ --pattern "*.md"

# Recursive import
zkb -T my-kb import ./vault/ --pattern "**/*.markdown"

# Preview first
zkb -T my-kb import ./old-notes/ --dry-run
```

### Output

```
Importing from: ./old-notes/
Pattern: **/*.md

Found 42 files:
  - note1.md -> note1
  - folder/note2.md -> folder-note2
  ...

Imported: 42 notes
Skipped: 0 (already exist)
Failed: 0
```

### Dry Run

```bash
zkb -T my-kb import ./old-notes/ --dry-run
```

```
[DRY RUN] Would import:
  - note1.md -> note1
  - folder/note2.md -> folder-note2
  ...

42 files would be imported
```

### Import Behavior

- Titles are derived from filenames or H1 headers
- Slugs are generated from titles
- Existing notes with same slug are skipped
- Links are preserved but may need updating

---

## stats {#stats}

Show vault statistics.

### Synopsis

```bash
zkb -T <tenant> stats
```

### Output

```
Vault Statistics
----------------------------

Notes:         156
Links:         423
Tags:           28
Templates:       5
Storage:     12.4 MB

By Type:
  permanent:    89
  fleeting:     23
  literature:   31
  structure:    13

Top Tags:
  productivity (15)
  meeting (12)
  reference (8)
```

### JSON Output

```bash
zkb -T my-kb --output json stats
```

```json
{
  "success": true,
  "data": {
    "note_count": 156,
    "link_count": 423,
    "tag_count": 28,
    "template_count": 5,
    "storage_bytes": 13003571
  }
}
```

---

## See Also

- [API Reference](../api/index.md) - HTTP API documentation
- [note](note.md) - Note operations
- [template](template.md) - Template management
- [tenant](tenant.md) - Tenant management
- [health](health.md) - Knowledge base health checks
