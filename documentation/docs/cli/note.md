# note

Note operations for creating, viewing, editing, and managing notes.

## Synopsis

```bash
zkb -T <tenant> note <SUBCOMMAND>
```

## Subcommands

- [create](#create) - Create a new note
- [show](#show) - Display a note
- [edit](#edit) - Edit a note in your editor
- [delete](#delete) - Delete a note
- [list](#list) - List all notes
- [update](#update) - Update note metadata

---

## create

Create a new note.

### Synopsis

```bash
zkb -T <tenant> note create <TITLE> [OPTIONS]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `<TITLE>` | Note title |

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `-c, --content <TEXT>` | Note content (inline) | - |
| `--stdin` | Read content from stdin | - |
| `--file <PATH>` | Read content from file | - |
| `-t, --tag <TAG>` | Tags to add (repeatable) | - |
| `--note-type <TYPE>` | Note type | `permanent` |
| `-e, --edit` | Open in editor after creation | - |
| `--source-url <URL>` | Source URL for literature notes | - |
| `--source-authors <NAMES>` | Source authors (comma-separated) | - |
| `--parent <SLUG>` | Parent note slug or ID | - |

### Note Types

- `permanent` - Core knowledge notes
- `fleeting` - Quick captures
- `literature` - Notes about sources
- `structure` - Index/structural notes

### Examples

```bash
# Create a simple note
zkb -T my-kb note create "My First Note"

# Create with content
zkb -T my-kb note create "Quick Thought" --content "Remember to research this."

# Create with type and tags
zkb -T my-kb note create "Book Notes" --note-type literature --tag reading --tag 2024

# Create a literature note with source metadata
zkb -T my-kb note create "Smith 2024 Notes" --note-type literature \
  --source-url "https://example.com/paper.pdf" \
  --source-authors "Jane Smith, John Doe"

# Create a note with a parent
zkb -T my-kb note create "Sub-concept" --parent my-hub-note

# Create from file
zkb -T my-kb note create "Imported Note" --file ./content.md

# Create from stdin
echo "Content here" | zkb -T my-kb note create "Piped Note" --stdin

# Create and open in editor
zkb -T my-kb note create "New Idea" --edit
```

---

## show

Display a note's content.

### Synopsis

```bash
zkb -T <tenant> note show <NOTE> [OPTIONS]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `<NOTE>` | Note slug or ID |

### Options

| Option | Description |
|--------|-------------|
| `--meta` | Include metadata (type, tags, timestamps) |

### Examples

```bash
# Show note content
zkb -T my-kb note show my-first-note

# Show with metadata
zkb -T my-kb note show my-first-note --meta

# Show as JSON
zkb -T my-kb --output json note show my-first-note
```

---

## edit

Edit a note in your default editor.

### Synopsis

```bash
zkb -T <tenant> note edit <NOTE>
```

### Arguments

| Argument | Description |
|----------|-------------|
| `<NOTE>` | Note slug or ID |

### Environment

Uses the `EDITOR` environment variable to determine which editor to use.

### Examples

```bash
# Edit a note
zkb -T my-kb note edit my-first-note

# With specific editor
EDITOR=vim zkb -T my-kb note edit my-first-note
```

---

## delete

Delete a note from the vault.

### Synopsis

```bash
zkb -T <tenant> note delete <NOTE> [OPTIONS]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `<NOTE>` | Note slug or ID |

### Options

| Option | Description |
|--------|-------------|
| `-y, --yes`, `--force` | Skip confirmation prompt (required when stdin is not a terminal) |

### Examples

```bash
# Delete with confirmation
zkb -T my-kb note delete old-note

# Delete without confirmation
zkb -T my-kb note delete old-note --force
```

!!! warning
    Deleted notes cannot be recovered. The command removes the note from the database and may leave broken links in other notes.

---

## list

List all notes in the vault.

### Synopsis

```bash
zkb -T <tenant> note list [OPTIONS]
```

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `--note-type <TYPE>` | Filter by note type | - |
| `-t, --tag <TAG>` | Filter by tag | - |
| `--sort <FIELD>` | Sort order: `updated`, `created`, `title` | `updated` |
| `-l, --limit <N>` | Maximum results | 50 |
| `--offset <N>` | Offset for pagination | 0 |

### Examples

```bash
# List all notes
zkb -T my-kb note list

# List fleeting notes
zkb -T my-kb note list --note-type fleeting

# List structure notes
zkb -T my-kb note list --note-type structure

# List notes with a tag
zkb -T my-kb note list --tag productivity

# Sort by title
zkb -T my-kb note list --sort title

# Paginate
zkb -T my-kb note list --limit 20 --offset 20

# JSON output
zkb -T my-kb --output json note list
```

---

## update

Update note metadata without opening an editor.

### Synopsis

```bash
zkb -T <tenant> note update <NOTE> [OPTIONS]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `<NOTE>` | Note slug or ID |

### Options

| Option | Description |
|--------|-------------|
| `--title <TEXT>` | New title |
| `--content <TEXT>` | New content |
| `--note-type <TYPE>` | Change note type |
| `--add-tag <TAG>` | Add a tag (repeatable) |
| `--remove-tag <TAG>` | Remove a tag (repeatable) |

### Examples

```bash
# Change title
zkb -T my-kb note update my-note --title "New Title"

# Change note type
zkb -T my-kb note update quick-thought --note-type permanent

# Add tags
zkb -T my-kb note update my-note --add-tag important --add-tag review

# Remove a tag
zkb -T my-kb note update my-note --remove-tag draft

# Update content
zkb -T my-kb note update my-note --content "Updated content here."
```

---

## See Also

- [search](search.md) - Search notes
- [retrieve](retrieve.md) - Retrieve notes by ID or slug
- [promote](promote.md) - Promote notes to a different type
- [tag](tag.md) - Tag operations
- [template](template.md) - Create notes from templates
