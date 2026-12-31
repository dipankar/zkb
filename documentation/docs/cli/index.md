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
| `-T, --tenant <TENANT>` | Tenant name to operate on (env: `ZKB_TENANT`) |
| `--root <PATH>` | Root directory for the tenant registry (env: `ZKB_ROOT`, default `~/.zkb/`) |
| `-o, --output <FORMAT>` | Output format: `human` or `json` (env: `ZKB_OUTPUT`, default: `human`) |
| `--verbose` | Enable debug logging (written to stderr) |
| `-h, --help` | Show help information |
| `-V, --version` | Show version |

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
| [git](git.md) | Check Git status, reconcile changed notes, and configure `.gitignore` |
| [sync-mirror](sync-mirror.md) | Compare and reconcile Markdown files with SQLite |

### Server & Infrastructure

| Command | Description |
|---------|-------------|
| [serve](server.md#serve) | Start HTTP REST server |
| [mcp](server.md#mcp) | Start MCP (Model Context Protocol) server |
| [stats](server.md#stats) | Show vault statistics |
| [health](health.md) | Check knowledge base health |
| [tenant](tenant.md) | Tenant management (create, list, info, delete) |
| [backup](backup.md) | Backup and restore (create, restore, list) |
| [skill](skill.md) | Inspect and manage the embedded Claude Code skill |
| [install-skill](skill.md#install-skill) | Shortcut for `zkb skill install` |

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

In JSON mode stdout carries only the result object; warnings, logs and
errors go to stderr. Set `ZKB_OUTPUT=json` to make JSON the default for a
script or agent session.

### Errors

On failure nothing is written to stdout. In JSON mode stderr receives one
object with a stable `code`, a human-readable `message`, and (when there is
a useful next step) a `hint`:

```json
{
  "success": false,
  "error": {
    "code": "note_not_found",
    "message": "note not found: my-note"
  }
}
```

Usage errors from argument parsing (unknown flag, missing argument) use the
same shape with `"code": "usage_error"` when `-o json` or `ZKB_OUTPUT=json`
is set. In human mode errors print as `Error: ...` (plus `Hint: ...`) on
stderr.

## Exit Codes

| Code | Meaning | Example `code` values |
|------|---------|-----------------------|
| 0 | Success | |
| 1 | General error (database, I/O, conflicts) | `error`, `database_error`, `already_exists`, `mirror_drift`, `git_conflict` |
| 2 | Usage error: invalid arguments or input | `usage_error`, `invalid_input` |
| 3 | Setup/config error: no tenant, unknown tenant, S3 configuration or credentials | `tenant_required`, `tenant_not_found`, `backup_config_error`, `remote_auth_error` |
| 4 | Not found: note, template, tag, attachment, backup | `note_not_found`, `template_not_found`, `not_found` |
| 5 | Busy: another process holds the vault write lock or the database lock; retry shortly | `vault_locked`, `database_busy` |
| 6 | Network / remote storage error (S3 backup), after automatic retries | `remote_error` |

Commands that ask for confirmation (`note delete`, `attach delete`) refuse
with exit code 2 when stdin is not a terminal; pass `--yes` (or `--force`).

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
