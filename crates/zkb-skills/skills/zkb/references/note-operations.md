# Note Operations

Complete reference for creating, editing, searching, and managing notes in zkb.

## Creating Notes

```bash
# Basic creation (requires tenant)
zkb -T my-kb note create "Note Title"

# With content
zkb -T my-kb note create "My Idea" --content "The content of the note"

# With note type
zkb -T my-kb note create "Book Summary" --note-type literature

# With tags
zkb -T my-kb note create "Project Plan" --tag project --tag planning

# With source metadata (for literature notes)
zkb -T my-kb note create "Paper: AI Ethics" --note-type literature \
  --source-url "https://example.com/paper.pdf" \
  --source-authors "Alice Smith, Bob Jones"

# With Folgezettel parent (auto-assigns child ID)
zkb -T my-kb note create "Extension of Idea" --parent parent-note-slug

# From file
zkb -T my-kb note create "Imported Note" --file ./draft.md

# From stdin
cat content.md | zkb -T my-kb note create "From Pipe" --stdin

# Open in editor after creation
zkb -T my-kb note create "Quick Note" --edit
```

### Note Types

| Type | Purpose | Use Case |
|------|---------|----------|
| `permanent` | Core atomic ideas (default) | Distilled insights, original thoughts |
| `fleeting` | Quick captures | Raw ideas, to be processed later |
| `literature` | Source summaries | Book notes, article summaries with source metadata |
| `structure` | Index/MOC | Topic organization, entry points, hub notes |

### Quality Warnings

When creating notes, zkb may return quality warnings:
- Literature notes without `--source-url` or `--source-authors`
- Notes with incoming links but no outgoing references
- Short permanent notes that may need expansion

## Viewing Notes

```bash
# Show note content
zkb -T my-kb note show my-note-slug

# Show with metadata
zkb -T my-kb note show my-note-slug --meta
```

## Editing Notes

```bash
# Open in $EDITOR
zkb -T my-kb note edit my-note-slug
```

The editor is determined by:
1. `$EDITOR` environment variable
2. Falls back to `vim`

## Listing Notes

```bash
# List recent notes
zkb -T my-kb note list

# Filter by type
zkb -T my-kb note list --note-type permanent

# Filter by tag
zkb -T my-kb note list --tag research

# Sort options
zkb -T my-kb note list --sort updated   # Default
zkb -T my-kb note list --sort created
zkb -T my-kb note list --sort title

# Pagination
zkb -T my-kb note list --limit 20 --offset 40
```

## Updating Notes

```bash
# Update title
zkb -T my-kb note update my-note --title "New Title"

# Update content
zkb -T my-kb note update my-note --content "New content"

# Change type
zkb -T my-kb note update my-note --note-type structure

# Manage tags
zkb -T my-kb note update my-note --add-tag important
zkb -T my-kb note update my-note --remove-tag draft
```

## Promoting Notes

Promote a note from a lower type to a higher type:

```bash
# Promote fleeting to permanent
zkb -T my-kb promote my-fleeting-note --to permanent

# Promote fleeting to literature
zkb -T my-kb promote my-fleeting-note --to literature

# Promote literature to permanent
zkb -T my-kb promote my-literature-note --to permanent

# With context/reason
zkb -T my-kb promote my-note --to permanent --context "Refined from reading notes"

# Discard a fleeting note instead of promoting
zkb -T my-kb promote my-note --discard
```

### Promotion Paths
- `fleeting` -> `permanent`
- `fleeting` -> `literature`
- `literature` -> `permanent`

## Deleting Notes

```bash
# Delete with confirmation
zkb -T my-kb note delete my-note-slug

# Force delete (no confirmation)
zkb -T my-kb note delete my-note-slug --force
```

## Searching

```bash
# Full-text search
zkb -T my-kb search "search query"

# Title-only search
zkb -T my-kb search "query" --title-only

# Filter by tag
zkb -T my-kb search "query" --tag research

# Limit results
zkb -T my-kb search "query" --limit 10
```

### Search Features
- SQLite FTS5 full-text search
- Relevance ranking
- Phrase search with quotes
- Boolean operators (AND, OR, NOT)

## Backlinks

Find notes that link TO a specific note:

```bash
# Basic backlinks
zkb -T my-kb backlinks my-note-slug

# With context snippets
zkb -T my-kb backlinks my-note-slug --with-context
```

## Linking Syntax

Use these patterns in note content:

```markdown
# Reference link (default)
See [[other-note-slug]] for details.

# Link with display text
Check the [[project-plan|Project Plan]] document.

# Citation (for research workflow)
According to [[^source-paper]], the findings show...
```

### Link Types

| Syntax | Type | Purpose |
|--------|------|---------|
| `[[note]]` | reference | General connection between notes |
| `[[^note]]` | citation | Formal reference to source material |
| (auto) | continuation | Folgezettel parent-child extension |
| (auto) | structure | Structure note organizing content |

### Link Resolution
- Links resolve by slug (URL-friendly note identifier)
- Slugs are auto-generated from titles
- Slugs remain stable even if title changes

## JSON Output

All commands support JSON output for scripting:

```bash
# List as JSON
zkb -T my-kb -o json note list

# Search as JSON
zkb -T my-kb -o json search "query"

# Show as JSON
zkb -T my-kb -o json note show my-note
```

## Tips

1. **Atomic Notes**: Keep permanent notes focused on one idea
2. **Process Fleeting Notes**: Regularly promote fleeting to permanent
3. **Link Liberally**: Connections create value
4. **Use Descriptive Slugs**: They're stable identifiers
5. **Tag Consistently**: Use a consistent tagging system
6. **Add Source Metadata**: Always add --source-url/--source-authors for literature notes
