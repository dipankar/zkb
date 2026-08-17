# note

Note operations for creating, viewing, editing, and managing notes.

## Synopsis

```bash
zkb note <SUBCOMMAND>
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
zkb note create <TITLE> [OPTIONS]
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

### Note Types

- `permanent` - Core knowledge notes
- `fleeting` - Quick captures
- `literature` - Notes about sources
- `hub` - Index/entry point notes
- `analysis` - Synthesis notes
- `source` - Reference metadata

### Examples

```bash
# Create a simple note
zkb note create "My First Note"

# Create with content
zkb note create "Quick Thought" --content "Remember to research this."

# Create with type and tags
zkb note create "Book Notes" --note-type literature --tag reading --tag 2024

# Create from file
zkb note create "Imported Note" --file ./content.md

# Create from stdin
echo "Content here" | zkb note create "Piped Note" --stdin

# Create and open in editor
zkb note create "New Idea" --edit
```

---

## show

Display a note's content.

### Synopsis

```bash
zkb note show <NOTE> [OPTIONS]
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
zkb note show my-first-note

# Show with metadata
zkb note show my-first-note --meta

# Show as JSON
zkb --output json note show my-first-note
```

---

## edit

Edit a note in your default editor.

### Synopsis

```bash
zkb note edit <NOTE>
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
zkb note edit my-first-note

# With specific editor
EDITOR=vim zkb note edit my-first-note
```

---

## delete

Delete a note from the vault.

### Synopsis

```bash
zkb note delete <NOTE> [OPTIONS]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `<NOTE>` | Note slug or ID |

### Options

| Option | Description |
|--------|-------------|
| `--force` | Skip confirmation prompt |

### Examples

```bash
# Delete with confirmation
zkb note delete old-note

# Delete without confirmation
zkb note delete old-note --force
```

!!! warning
    Deleted notes cannot be recovered. The command removes the note from the database and may leave broken links in other notes.

---

## list

List all notes in the vault.

### Synopsis

```bash
zkb note list [OPTIONS]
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
zkb note list

# List fleeting notes
zkb note list --note-type fleeting

# List notes with a tag
zkb note list --tag productivity

# Sort by title
zkb note list --sort title

# Paginate
zkb note list --limit 20 --offset 20

# JSON output
zkb --output json note list
```

---

## update

Update note metadata without opening an editor.

### Synopsis

```bash
zkb note update <NOTE> [OPTIONS]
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
zkb note update my-note --title "New Title"

# Change note type
zkb note update quick-thought --note-type permanent

# Add tags
zkb note update my-note --add-tag important --add-tag review

# Remove a tag
zkb note update my-note --remove-tag draft

# Update content
zkb note update my-note --content "Updated content here."
```

---

## See Also

- [search](search.md) - Search notes
- [tag](tag.md) - Tag operations
- [template](template.md) - Create notes from templates
