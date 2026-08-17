# Note Operations

Complete reference for creating, editing, searching, and managing notes in zkb.

## Creating Notes

```bash
# Basic creation
zkb note create "Note Title"

# With content
zkb note create "My Idea" --content "The content of the note"

# With note type
zkb note create "Book Summary" --type literature

# With tags
zkb note create "Project Plan" --tag project --tag planning

# From file
zkb note create "Imported Note" --file ./draft.md

# From stdin
cat content.md | zkb note create "From Pipe" --stdin

# Open in editor after creation
zkb note create "Quick Note" --edit
```

### Note Types

| Type | Purpose | Use Case |
|------|---------|----------|
| `permanent` | Core atomic ideas | Distilled insights, original thoughts |
| `fleeting` | Quick captures | Raw ideas, to be processed later |
| `literature` | Source summaries | Book notes, article summaries |
| `hub` | Index/MOC | Topic organization, entry points |
| `analysis` | Structured analysis | Thesis + evidence + conclusion |
| `source` | Primary materials | Papers, articles being researched |

## Viewing Notes

```bash
# Show note content
zkb note show my-note-slug

# Show with metadata
zkb note show my-note-slug --meta
```

## Editing Notes

```bash
# Open in $EDITOR
zkb note edit my-note-slug
```

The editor is determined by:
1. `$EDITOR` environment variable
2. Falls back to `vim`

## Listing Notes

```bash
# List recent notes
zkb note list

# Filter by type
zkb note list --note-type permanent

# Filter by tag
zkb note list --tag research

# Sort options
zkb note list --sort updated   # Default
zkb note list --sort created
zkb note list --sort title

# Pagination
zkb note list --limit 20 --offset 40
```

## Updating Notes

```bash
# Update title
zkb note update my-note --title "New Title"

# Update content
zkb note update my-note --content "New content"

# Change type
zkb note update my-note --note-type hub

# Manage tags
zkb note update my-note --add-tag important
zkb note update my-note --remove-tag draft
```

## Deleting Notes

```bash
# Delete with confirmation
zkb note delete my-note-slug

# Force delete (no confirmation)
zkb note delete my-note-slug --force
```

## Searching

```bash
# Full-text search
zkb search "search query"

# Title-only search
zkb search "query" --title-only

# Filter by tag
zkb search "query" --tag research

# Limit results
zkb search "query" --limit 10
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
zkb backlinks my-note-slug

# With context snippets
zkb backlinks my-note-slug --with-context
```

## Linking Syntax

Use these patterns in note content:

```markdown
# Basic link
See [[other-note-slug]] for details.

# Link with display text
Check the [[project-plan|Project Plan]] document.

# Citation (for research workflow)
According to [[^source-paper]], the findings show...
```

### Link Resolution
- Links resolve by slug (URL-friendly note identifier)
- Slugs are auto-generated from titles
- Slugs remain stable even if title changes

## JSON Output

All commands support JSON output for scripting:

```bash
# List as JSON
zkb --output json note list

# Search as JSON
zkb --output json search "query"

# Show as JSON
zkb --output json note show my-note
```

## Tips

1. **Atomic Notes**: Keep permanent notes focused on one idea
2. **Process Fleeting Notes**: Regularly convert fleeting to permanent
3. **Link Liberally**: Connections create value
4. **Use Descriptive Slugs**: They're stable identifiers
5. **Tag Consistently**: Use a consistent tagging system
