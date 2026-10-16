# tag

Tag management commands.

## Synopsis

```bash
zkb -T <tenant> tag <SUBCOMMAND>
```

## Subcommands

- [list](#list) - List all tags
- [notes](#notes) - Show notes with a tag
- [rename](#rename) - Rename a tag
- [delete](#delete) - Delete a tag

---

## list

List all tags in the vault with usage counts.

### Synopsis

```bash
zkb -T <tenant> tag list [OPTIONS]
```

### Options

| Option | Description |
|--------|-------------|
| `--by-count` | Sort by usage count (descending) |

### Examples

```bash
# List alphabetically
zkb -T my-kb tag list

# Sort by count
zkb -T my-kb tag list --by-count
```

### Output

```
TAG                 COUNT
productivity        15
meeting             12
reference           8
2024                7
project-alpha       5
```

### JSON Output

```bash
zkb -T my-kb --output json tag list
```

```json
{
  "success": true,
  "data": [
    {"name": "productivity", "count": 15},
    {"name": "meeting", "count": 12},
    {"name": "reference", "count": 8}
  ]
}
```

---

## notes

Show all notes with a specific tag.

### Synopsis

```bash
zkb -T <tenant> tag notes <TAG>
```

### Arguments

| Argument | Description |
|----------|-------------|
| `<TAG>` | Tag name (without #) |

### Examples

```bash
# Find notes with a tag
zkb -T my-kb tag notes productivity
```

### Output

```
Notes tagged "productivity":

01HXYZ...  getting-things-done       Getting Things Done Review
01HXYZ...  time-blocking             Time Blocking Method
01HXYZ...  deep-work-notes           Deep Work Notes

3 notes found
```

### JSON Output

```bash
zkb -T my-kb --output json tag notes productivity
```

```json
{
  "success": true,
  "data": [
    {
      "id": "01HXYZ...",
      "title": "Getting Things Done Review",
      "slug": "getting-things-done",
      "note_type": "literature",
      "tags": ["productivity", "book-notes"]
    }
  ]
}
```

---

## rename

Rename a tag across all notes.

### Synopsis

```bash
zkb -T <tenant> tag rename <OLD> <NEW>
```

### Arguments

| Argument | Description |
|----------|-------------|
| `<OLD>` | Current tag name |
| `<NEW>` | New tag name |

### Examples

```bash
# Rename a tag
zkb -T my-kb tag rename old-name new-name

# Standardize naming
zkb -T my-kb tag rename ProjectAlpha project-alpha
```

### Output

```
Renamed tag "old-name" to "new-name" in 5 notes.
```

!!! note
    This updates the tag in all note content. The change is immediate and affects all notes with the old tag.

---

## delete

Remove a tag from all notes.

### Synopsis

```bash
zkb -T <tenant> tag delete <TAG>
```

### Arguments

| Argument | Description |
|----------|-------------|
| `<TAG>` | Tag name to delete |

### Examples

```bash
# Delete a tag
zkb -T my-kb tag delete obsolete-tag
```

### Output

```
Deleted tag "obsolete-tag" from 3 notes.
```

!!! warning
    This removes the tag from all note content. The operation cannot be undone.

---

## Tag Best Practices

### Naming Conventions

Pick a consistent style:

| Style | Example |
|-------|---------|
| kebab-case | `project-alpha` |
| snake_case | `project_alpha` |
| lowercase | `projectalpha` |

### Tag Categories

Common tag patterns:

| Category | Examples |
|----------|----------|
| Status | `#todo`, `#review`, `#done` |
| Type | `#meeting`, `#reference`, `#idea` |
| Time | `#2024`, `#q1`, `#january` |
| Project | `#project-alpha`, `#work` |
| Priority | `#urgent`, `#someday` |

### Tags vs Links

| Use Tags For | Use Links For |
|--------------|---------------|
| Broad categories | Specific connections |
| Filtering | Building arguments |
| Status tracking | Citing sources |

---

## See Also

- [note list](note.md#list) - Filter notes by tag
- [search](search.md) - Search with tag filter
