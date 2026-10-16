# CLI Overview

zkb provides a comprehensive command-line interface for managing your knowledge base.

## Synopsis

```bash
zkb [OPTIONS] <COMMAND>
```

## Global Options

These options apply to all commands:

| Option | Description |
|--------|-------------|
| `-T, --tenant <TENANT>` | Tenant name to operate on |
| `-o, --output <FORMAT>` | Output format: `human` or `json` (default: `human`) |
| `-V, --verbose` | Enable debug logging |
| `--help` | Show help information |
| `--version` | Show version |

## Commands

### Core Commands

| Command | Description |
|---------|-------------|
| [init](server.md#init) | Initialize a new vault |
| [note](note.md) | Note operations (create, show, edit, delete, list, update) |
| [search](search.md) | Full-text search |
| [retrieve](retrieve.md) | Retrieve notes by ID or slug |
| [backlinks](search.md#backlinks) | Show backlinks to a note |
| [promote](promote.md) | Promote a note to a different type |

### Organization

| Command | Description |
|---------|-------------|
| [tag](tag.md) | Tag operations (list, notes, rename, delete) |
| [template](template.md) | Template operations (list, show, create, apply, delete) |
| [graph](graph.md) | Graph analysis (neighbors, path, orphans, broken-links, export) |
| [metrics](metrics.md) | Compute and show knowledge base metrics |

### Research & Synthesis

| Command | Description |
|---------|-------------|
| [research](research.md) | Research workflow (status, archive, pipeline, list, citing, citations, set-source) |
| [synthesize](synthesize.md) | Synthesis tools (agenda, gaps, transitive, walk, tags, explore) |

### Files

| Command | Description |
|---------|-------------|
| [attach](attach.md) | Attachment operations (upload, download, list, delete) |
| [daily](server.md#daily) | Daily note operations |
| [import](server.md#import) | Import notes from a directory |

### Server & Infrastructure

| Command | Description |
|---------|-------------|
| [serve](server.md#serve) | Start HTTP REST server |
| [mcp](server.md#mcp) | Start MCP (Model Context Protocol) server |
| [stats](server.md#stats) | Show vault statistics |
| [health](health.md) | Check knowledge base health |
| [tenant](tenant.md) | Tenant management (create, list, info, delete) |
| [backup](backup.md) | Backup and restore (create, restore, list) |

## Environment Variables

| Variable | Description |
|----------|-------------|
| `ZKB_TENANT` | Default tenant name |
| `EDITOR` | Editor for `zkb note edit` |

## Output Formats

### Human-Readable (Default)

```bash
zkb -T my-kb note list
```

```
 ID                          TITLE                    TYPE       TAGS
 01HXYZ...                   My First Note            permanent  productivity
```

### JSON

```bash
zkb -T my-kb --output json note list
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
      "tags": ["productivity"]
    }
  ]
}
```

## Exit Codes

| Code | Meaning |
|------|---------|
| 0 | Success |
| 1 | Error |

## Examples

```bash
# Initialize a vault
zkb init my-vault

# Create a tenant
zkb tenant create my-kb

# Create a note
zkb -T my-kb note create "My Note" --note-type permanent

# Search for notes
zkb -T my-kb search "zettelkasten"

# Check knowledge base health
zkb -T my-kb health

# Start the server
zkb serve --port 8080

# Start the MCP server
zkb mcp
```

## Getting Help

```bash
# General help
zkb --help

# Command help
zkb note --help
zkb note create --help
```
