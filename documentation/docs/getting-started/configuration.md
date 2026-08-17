# Configuration

## Vault Structure

A zkb vault is a directory with the following structure:

```
my-vault/
├── .zkb/
│   ├── zkb.db           # SQLite database
│   ├── cas/             # Content-addressed storage
│   │   └── blobs/       # BLAKE3-hashed content
│   └── attachments/     # Uploaded files
├── notes/               # Markdown note files
└── templates/           # Note templates
```

## Command-Line Options

### Global Options

These options apply to all commands:

| Option | Description |
|--------|-------------|
| `--vault <PATH>` | Path to vault directory (default: current directory) |
| `--output <FORMAT>` | Output format: `text` or `json` (default: `text`) |
| `--verbose` | Enable debug logging |

### Environment Variables

| Variable | Description |
|----------|-------------|
| `EDITOR` | Editor for `zkb note edit` (default: `vi`) |
| `ZKB_VAULT` | Default vault path |

## Output Formats

### Text Output (Default)

Human-readable output for interactive use:

```bash
zkb note list
```

```
 ID                          TITLE                    TYPE       TAGS
 01HXYZ...                   My First Note            permanent  knowledge
 01HXYZ...                   Quick Thought            fleeting
```

### JSON Output

Machine-readable output for scripting:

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
      "tags": ["knowledge"]
    }
  ]
}
```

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
zkb serve

# Allow external connections
zkb serve --bind 0.0.0.0

# Custom port with CORS
zkb serve --port 8080 --cors
```

## Note Slugs

Notes are identified by **slugs** - URL-friendly identifiers derived from titles:

| Title | Slug |
|-------|------|
| "My First Note" | `my-first-note` |
| "What is Zettelkasten?" | `what-is-zettelkasten` |
| "2024-01-15" | `2024-01-15` |

Slugs must be unique within a vault.

## Content Storage

zkb uses content-addressed storage (CAS):

1. Note content is hashed with BLAKE3
2. The hash becomes the storage key
3. Identical content is stored once
4. Content integrity is verifiable

This ensures:

- **Deduplication** - Same content stored once
- **Integrity** - Detect corruption or tampering
- **Efficiency** - Fast lookups by hash

## Database

The SQLite database (`zkb.db`) stores:

- Note metadata (titles, types, timestamps)
- Link relationships
- Tag associations
- Full-text search index (FTS5)
- Research workflow status

!!! warning "Don't edit directly"
    Avoid modifying `zkb.db` directly. Use zkb commands to ensure consistency between the database, CAS, and note files.

## Templates

Templates are stored in the `templates/` directory within your vault:

```
templates/
├── daily.md
├── meeting.md
└── literature.md
```

Templates support variable substitution:

```markdown
# {{title}}

Date: {{date}}
Author: {{author}}

## Summary

{{content}}
```

Apply templates with:

```bash
zkb template apply daily --var "date=2024-01-15"
```
