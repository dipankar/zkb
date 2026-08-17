# Links & Citations

Linking is fundamental to the Zettelkasten method. zkb supports wiki-style links and citation references.

## Wiki Links

Wiki links connect notes using double-bracket syntax.

### Basic Links

Link to a note by its slug:

```markdown
This relates to [[other-note]].
```

### Links with Display Text

Show custom text instead of the slug:

```markdown
This builds on [[other-note|a previous concept]].
```

Rendered as: "This builds on a previous concept."

### Slug Resolution

Links use note slugs (URL-friendly identifiers):

| Title | Slug |
|-------|------|
| "My First Note" | `my-first-note` |
| "What is Zettelkasten?" | `what-is-zettelkasten` |
| "Ahrens 2017" | `ahrens2017` |

When you create a note, its slug is derived from the title.

## Citation Links

Citation links are a special type of link for referencing sources. They use the `^` prefix.

### Basic Citations

Reference a source note:

```markdown
The Zettelkasten method emphasizes atomic notes [[^luhmann1981]].
```

This creates a **citation relationship** to the source note with slug `luhmann1981`.

### With Context

Add display text to citations:

```markdown
As discussed in [[^ahrens2017|Ahrens' book]], writing is thinking.
```

## Link Types Comparison

| Syntax | Type | Purpose |
|--------|------|---------|
| `[[slug]]` | Wiki link | Connect ideas |
| `[[slug\|text]]` | Wiki link with text | Connect with custom display |
| `[[^slug]]` | Citation | Reference a source |
| `[[^slug\|text]]` | Citation with text | Reference with custom display |

## Backlinks

When note A links to note B, note B automatically has a **backlink** to note A.

View backlinks:

```bash
# Simple list
zkb backlinks my-note

# With surrounding context
zkb backlinks my-note --with-context
```

Example output:

```
Backlinks to "my-note":

From: other-note (Other Note Title)
  Context: "...this connects to [[my-note]] because..."

From: another-note (Another Title)
  Context: "...see also [[my-note|this concept]]..."
```

## Broken Links

A broken link points to a note that doesn't exist. Find them with:

```bash
zkb graph broken-links
```

This helps you:

- Find notes you intended to create
- Fix typos in link slugs
- Clean up references to deleted notes

## Link Behavior in Notes

When you edit a note, zkb automatically:

1. Parses the content for links
2. Updates the link graph
3. Tracks outgoing links from this note
4. Updates backlinks to this note

## Best Practices

### Link Generously

Links are cheap. When in doubt, add a link:

```markdown
The [[atomic-notes-principle]] suggests [[one-idea-per-note]].
This connects to [[emergent-structure]] and [[building-connections]].
```

### Use Display Text for Readability

When the slug doesn't read naturally:

```markdown
# Less readable
See [[2024-01-15-meeting-notes]] for details.

# More readable
See [[2024-01-15-meeting-notes|yesterday's meeting notes]] for details.
```

### Citations for Sources

Use citation links (`[[^]]`) for external sources:

```markdown
# Good: Clear distinction
The theory [[^smith2024]] describes relates to [[emergence]].

# Unclear: Mixing internal and external
The theory [[smith2024]] describes relates to [[emergence]].
```

### Create Notes for Broken Links

When you write a link to a note that doesn't exist yet, that's okay. It's a placeholder for a future note.

```bash
# Find all broken links
zkb graph broken-links

# Create notes for important ones
zkb note create --title "Emergence" --type permanent
```

## API Access

Links are included in API responses:

```bash
curl http://localhost:3847/api/notes/my-note | jq '.data.outgoing_links'
```

```json
[
  {
    "target_slug": "other-note",
    "target_title": "Other Note",
    "display_text": null,
    "exists": true
  }
]
```

Backlinks:

```bash
curl http://localhost:3847/api/notes/my-note | jq '.data.backlinks'
```

```json
[
  {
    "source_id": "01HXYZ...",
    "source_slug": "linking-note",
    "source_title": "A Linking Note",
    "context": "...relates to [[my-note]]..."
  }
]
```
