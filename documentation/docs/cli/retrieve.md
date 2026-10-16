# retrieve

Retrieve one or more notes by ID or slug.

## Synopsis

```bash
zkb -T <tenant> retrieve <NOTE>... [OPTIONS]
```

## Description

The `retrieve` command fetches notes by their ID or slug, returning full note content and metadata. Unlike `search`, which performs full-text matching, `retrieve` does direct lookups. It is useful for scripting, automation, and fetching specific known notes.

## Arguments

| Argument | Description |
|----------|-------------|
| `<NOTE>...` | One or more note slugs or IDs |

## Options

| Option | Description | Default |
|--------|-------------|---------|
| `-l, --limit <N>` | Maximum notes to return (when using patterns) | 50 |
| `--meta` | Include metadata (type, tags, timestamps) | false |

## Examples

```bash
# Retrieve a single note by slug
zkb -T my-kb retrieve zettelkasten-method

# Retrieve by ID
zkb -T my-kb retrieve 01HXYZ...

# Retrieve multiple notes
zkb -T my-kb retrieve zettelkasten-method atomic-notes note-taking

# Retrieve with metadata
zkb -T my-kb retrieve zettelkasten-method --meta

# Limit results
zkb -T my-kb retrieve --limit 10 zettelkasten-method

# JSON output
zkb -T my-kb --output json retrieve zettelkasten-method
```

## Output

### Human Format

```bash
zkb -T my-kb retrieve zettelkasten-method
```

```
# Zettelkasten Method

The Zettelkasten method is a personal knowledge management system
developed by Niklas Luhmann...
```

### With Metadata

```bash
zkb -T my-kb retrieve zettelkasten-method --meta
```

```
Title:    Zettelkasten Method
Slug:     zettelkasten-method
Type:     permanent
Tags:     methodology, pkm
Created:  2024-01-10T09:00:00Z
Updated:  2024-01-15T14:30:00Z

# Zettelkasten Method

The Zettelkasten method is a personal knowledge management system
developed by Niklas Luhmann...
```

### JSON Format

```bash
zkb -T my-kb --output json retrieve zettelkasten-method
```

```json
{
  "success": true,
  "data": {
    "id": "01HXYZ...",
    "title": "Zettelkasten Method",
    "slug": "zettelkasten-method",
    "note_type": "permanent",
    "content": "# Zettelkasten Method\n\nThe Zettelkasten method is a personal knowledge management system...",
    "tags": ["methodology", "pkm"],
    "created_at": "2024-01-10T09:00:00Z",
    "updated_at": "2024-01-15T14:30:00Z"
  }
}
```

### Multiple Notes

```bash
zkb -T my-kb --output json retrieve zettelkasten-method atomic-notes
```

```json
{
  "success": true,
  "data": [
    {
      "id": "01HXYZ...",
      "title": "Zettelkasten Method",
      "slug": "zettelkasten-method",
      "note_type": "permanent",
      "content": "..."
    },
    {
      "id": "01HABC...",
      "title": "Atomic Notes",
      "slug": "atomic-notes",
      "note_type": "permanent",
      "content": "..."
    }
  ]
}
```

## Use Cases

### Scripting

```bash
# Get note content for processing
content=$(zkb -T my-kb --output json retrieve my-note | jq -r '.data.content')

# Check if a note exists
if zkb -T my-kb retrieve my-note > /dev/null 2>&1; then
  echo "Note exists"
fi
```

### Pipeline Integration

```bash
# Feed note content to another tool
zkb -T my-kb --output json retrieve my-note | jq -r '.data.content' | wc -w

# Retrieve and export
zkb -T my-kb --output json retrieve my-note | jq -r '.data.content' > export.md
```

---

## See Also

- [search](search.md) - Full-text search
- [note show](note.md#show) - Show a single note (interactive)
- [backlinks](search.md#backlinks) - Find notes linking to a note
