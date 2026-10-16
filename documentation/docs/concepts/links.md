# Links & Citations

Linking is fundamental to the Zettelkasten method. zkb supports four link types that capture different relationships between notes.

## Link Types

| Type | Syntax | Purpose |
|------|--------|---------|
| **Reference** | `[[target]]` | General connection between ideas |
| **Citation** | `[[^source]]` | Reference to a literature source |
| **Continuation** | Folgezettel sequence | Extends a thought thread |
| **Structure** | From structure notes | Organizes content into topic areas |

## Reference Links

Reference links are the default link type. They connect related ideas using double-bracket syntax.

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

Citation links reference literature sources. They use the `^` prefix inside double brackets.

### Basic Citations

Reference a source note:

```markdown
The Zettelkasten method emphasizes atomic notes [[^luhmann1981]].
```

This creates a **citation** relationship to the note with slug `luhmann1981`.

### With Display Text

Add display text to citations:

```markdown
As discussed in [[^ahrens2017|Ahrens' book]], writing is thinking.
```

### When to Use Citations

Use citation links (`[[^]]`) when referencing external sources. This distinguishes source references from conceptual connections:

```markdown
# Good: Clear distinction between sources and ideas
The theory [[^smith2024]] describes relates to [[emergence]].

# Less clear: Mixing source references with idea links
The theory [[smith2024]] describes relates to [[emergence]].
```

## Continuation Links

Continuation links connect notes in a Folgezettel sequence. They represent an extension of a thought thread -- note `1a1` continues the line of reasoning started in `1a`.

Continuation links are created automatically when notes share a Folgezettel parent-child relationship. They can also be set explicitly:

```bash
zkb note create -T research --title "Extended Argument" --type permanent \
  --folgezettel 1a1
```

This note continues the thread from `1a`, forming a `continuation` link.

## Structure Links

Structure links connect structure notes (MOCs/index notes) to the content they organize. When a structure note links to other notes, those links carry the `structure` link type, indicating an organizational rather than conceptual relationship.

```markdown
# Knowledge Management (structure note)

## Methods
- [[zettelkasten-method]]
- [[evergreen-notes]]

## Principles
- [[atomic-notes-principle]]
```

## Backlinks

When note A links to note B, note B automatically has a **backlink** to note A.

View backlinks:

```bash
# Simple list
zkb backlinks -T research my-note

# With surrounding context
zkb backlinks -T research my-note --with-context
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

A broken link points to a note that does not exist. Find them with:

```bash
zkb graph broken-links -T research
```

This helps you:

- Find notes you intended to create
- Fix typos in link slugs
- Clean up references to deleted notes

## Link Behavior in Notes

When you save a note, zkb automatically:

1. Parses the content for `[[links]]` and `[[^citations]]`
2. Updates the link graph in SQLite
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

When the slug does not read naturally:

```markdown
# Less readable
See [[2024-01-15-meeting-notes]] for details.

# More readable
See [[2024-01-15-meeting-notes|yesterday's meeting notes]] for details.
```

### Create Notes for Broken Links

When you write a link to a note that does not exist yet, that is fine -- it is a placeholder for a future note.

```bash
# Find all broken links
zkb graph broken-links -T research

# Create notes for important ones
zkb note create -T research --title "Emergence" --type permanent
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
    "exists": true,
    "link_type": "reference"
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
