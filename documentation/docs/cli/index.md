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
| `-v, --vault <PATH>` | Path to vault directory (default: current directory) |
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
| [backlinks](search.md#backlinks) | Show backlinks to a note |

### Organization

| Command | Description |
|---------|-------------|
| [tag](tag.md) | Tag operations (list, notes, rename, delete) |
| [template](template.md) | Template operations (list, show, create, apply, delete) |
| [graph](graph.md) | Graph analysis (neighbors, path, orphans, broken-links, export) |

### Research

| Command | Description |
|---------|-------------|
| [research](research.md) | Research workflow (status, archive, pipeline, list, citing, citations, set-source) |

### Files

| Command | Description |
|---------|-------------|
| [attach](attach.md) | Attachment operations (upload, download, list, link, unlink, delete) |
| [daily](server.md#daily) | Daily note operations |
| [import](server.md#import) | Import notes from a directory |

### Server & Info

| Command | Description |
|---------|-------------|
| [serve](server.md#serve) | Start HTTP REST server |
| [stats](server.md#stats) | Show vault statistics |

## Environment Variables

| Variable | Description |
|----------|-------------|
| `ZKB_VAULT` | Default vault path |
| `EDITOR` | Editor for `zkb note edit` |

## Output Formats

### Human-Readable (Default)

```bash
zkb note list
```

```
 ID                          TITLE                    TYPE       TAGS
 01HXYZ...                   My First Note            permanent  productivity
```

### JSON

```bash
zkb --output json note list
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

# Create a note
zkb note create --title "My Note" --type permanent

# Search for notes
zkb search "zettelkasten"

# Start the server
zkb serve --port 8080
```

## Getting Help

```bash
# General help
zkb --help

# Command help
zkb note --help
zkb note create --help
```
