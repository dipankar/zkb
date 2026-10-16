# search

Full-text search across your knowledge base.

## Synopsis

```bash
zkb -T <tenant> search <QUERY> [OPTIONS]
```

## Arguments

| Argument | Description |
|----------|-------------|
| `<QUERY>` | Search query |

## Options

| Option | Description | Default |
|--------|-------------|---------|
| `--title-only` | Search in titles only | false |
| `-t, --tag <TAG>` | Filter results by tag | - |
| `-l, --limit <N>` | Maximum results | 20 |

## Search Syntax

zkb uses SQLite FTS5 for full-text search.

### Basic Search

```bash
# Simple word search
zkb -T my-kb search "zettelkasten"

# Multiple words (AND by default)
zkb -T my-kb search "knowledge management"
```

### Phrase Search

```bash
# Exact phrase
zkb -T my-kb search '"atomic notes"'
```

### Title-Only Search

```bash
# Search titles only
zkb -T my-kb search --title-only "zettelkasten"
```

### With Tag Filter

```bash
# Search within tagged notes
zkb -T my-kb search --tag productivity "time management"
```

## Output

### Human Format

```
Search results for "zettelkasten":

Score  Slug                      Title
-----  ----                      -----
 0.95  what-is-zettelkasten      What is Zettelkasten
 0.87  zettelkasten-workflow     My Zettelkasten Workflow
 0.72  smart-notes-review        Smart Notes Review

3 results found
```

### JSON Format

```bash
zkb -T my-kb --output json search "zettelkasten"
```

```json
{
  "success": true,
  "data": [
    {
      "id": "01HXYZ...",
      "title": "What is Zettelkasten",
      "slug": "what-is-zettelkasten",
      "snippet": "The **Zettelkasten** method is a personal knowledge...",
      "score": 0.95,
      "tags": ["methodology", "pkm"]
    }
  ],
  "meta": {
    "total": 3,
    "limit": 20
  }
}
```

## Examples

```bash
# Basic search
zkb -T my-kb search "note taking"

# Limit results
zkb -T my-kb search --limit 5 "productivity"

# Search titles only
zkb -T my-kb search --title-only "meeting"

# Filter by tag
zkb -T my-kb search --tag 2024 "project"

# JSON output for scripting
zkb -T my-kb --output json search "query" | jq '.data[].slug'
```

---

# backlinks

Show notes that link to a specific note.

## Synopsis

```bash
zkb -T <tenant> backlinks <NOTE> [OPTIONS]
```

## Arguments

| Argument | Description |
|----------|-------------|
| `<NOTE>` | Note slug or ID |

## Options

| Option | Description |
|--------|-------------|
| `--with-context` | Include surrounding text context |

## Output

### Without Context

```bash
zkb -T my-kb backlinks my-note
```

```
Backlinks to "my-note":

01HXYZ...  other-note        Other Note Title
01HXYZ...  another-note      Another Note Title
```

### With Context

```bash
zkb -T my-kb backlinks my-note --with-context
```

```
Backlinks to "my-note":

From: other-note (Other Note Title)
  "...this concept relates to [[my-note]] because it..."

From: another-note (Another Note Title)
  "...see [[my-note|my concept]] for more details..."
```

## JSON Output

```bash
zkb -T my-kb --output json backlinks my-note --with-context
```

```json
{
  "success": true,
  "data": [
    {
      "source_id": "01HXYZ...",
      "source_slug": "other-note",
      "source_title": "Other Note Title",
      "context": "...this concept relates to [[my-note]] because it..."
    }
  ]
}
```

## Examples

```bash
# Simple backlinks list
zkb -T my-kb backlinks zettelkasten-method

# With context
zkb -T my-kb backlinks zettelkasten-method --with-context

# JSON for scripting
zkb -T my-kb --output json backlinks my-note | jq '.data | length'
```

## Use Cases

### Find Related Ideas

See what notes reference a concept:

```bash
zkb -T my-kb backlinks atomic-notes
```

### Track Source Usage

For literature notes, see which notes cite it:

```bash
zkb -T my-kb backlinks smith2024
```

### Identify Structure Notes

Notes with many backlinks may be good structure note candidates:

```bash
zkb -T my-kb --output json backlinks popular-note | jq '.data | length'
```

---

## See Also

- [graph neighbors](graph.md#neighbors) - Graph-based exploration
- [research citing](research.md#citing) - Citation-specific backlinks
- [retrieve](retrieve.md) - Retrieve notes by ID or slug
