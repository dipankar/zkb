# search

Full-text search across your knowledge base.

## Synopsis

```bash
zkb search <QUERY> [OPTIONS]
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
zkb search "zettelkasten"

# Multiple words (AND by default)
zkb search "knowledge management"
```

### Phrase Search

```bash
# Exact phrase
zkb search '"atomic notes"'
```

### Title-Only Search

```bash
# Search titles only
zkb search --title-only "zettelkasten"
```

### With Tag Filter

```bash
# Search within tagged notes
zkb search --tag productivity "time management"
```

## Output

### Human Format

```
Search results for "zettelkasten":

Score  Slug                      Title
─────  ────                      ─────
 0.95  what-is-zettelkasten      What is Zettelkasten
 0.87  zettelkasten-workflow     My Zettelkasten Workflow
 0.72  smart-notes-review        Smart Notes Review

3 results found
```

### JSON Format

```bash
zkb --output json search "zettelkasten"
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
zkb search "note taking"

# Limit results
zkb search --limit 5 "productivity"

# Search titles only
zkb search --title-only "meeting"

# Filter by tag
zkb search --tag 2024 "project"

# JSON output for scripting
zkb --output json search "query" | jq '.data[].slug'
```

---

# backlinks

Show notes that link to a specific note.

## Synopsis

```bash
zkb backlinks <NOTE> [OPTIONS]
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
zkb backlinks my-note
```

```
Backlinks to "my-note":

01HXYZ...  other-note        Other Note Title
01HXYZ...  another-note      Another Note Title
```

### With Context

```bash
zkb backlinks my-note --with-context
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
zkb --output json backlinks my-note --with-context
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
zkb backlinks zettelkasten-method

# With context
zkb backlinks zettelkasten-method --with-context

# JSON for scripting
zkb --output json backlinks my-note | jq '.data | length'
```

## Use Cases

### Find Related Ideas

See what notes reference a concept:

```bash
zkb backlinks atomic-notes
```

### Track Source Usage

For source notes, see which literature notes cite it:

```bash
zkb backlinks smith2024
```

### Identify Hub Notes

Notes with many backlinks may be good hub candidates:

```bash
zkb --output json backlinks popular-note | jq '.data | length'
```

---

## See Also

- [graph neighbors](graph.md#neighbors) - Graph-based exploration
- [research citing](research.md#citing) - Citation-specific backlinks
