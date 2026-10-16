# promote

Promote a note from one type to another, typically from fleeting to permanent.

## Synopsis

```bash
zkb -T <tenant> promote <NOTE> [OPTIONS]
```

## Description

The `promote` command changes a note's type, most commonly used to promote fleeting notes to permanent notes once they have been reviewed and refined. It can also optionally discard the original note after promotion, useful when the content has been incorporated into other notes.

## Arguments

| Argument | Description |
|----------|-------------|
| `<NOTE>` | Note slug or ID to promote |

## Options

| Option | Description | Default |
|--------|-------------|---------|
| `--to <TYPE>` | Target note type: `permanent`, `fleeting`, `literature`, `structure` | `permanent` |
| `--discard` | Delete the original note after promotion | false |

## Examples

```bash
# Promote a fleeting note to permanent (default)
zkb -T my-kb promote quick-thought

# Promote to a specific type
zkb -T my-kb promote book-notes --to literature

# Promote to structure note
zkb -T my-kb promote topic-index --to structure

# Promote and discard the original
zkb -T my-kb promote rough-idea --discard

# Promote to literature and discard
zkb -T my-kb promote reading-notes --to literature --discard
```

## Output

```
Promoted "quick-thought" from fleeting to permanent
```

With `--discard`:

```
Promoted "rough-idea" from fleeting to permanent
Discarded original note "rough-idea"
```

## JSON Output

```bash
zkb -T my-kb --output json promote quick-thought
```

```json
{
  "success": true,
  "data": {
    "slug": "quick-thought",
    "title": "Quick Thought on Caching",
    "previous_type": "fleeting",
    "new_type": "permanent",
    "discarded": false
  }
}
```

## Typical Workflow

### Review Fleeting Notes

```bash
# List all fleeting notes
zkb -T my-kb note list --note-type fleeting

# Review a fleeting note
zkb -T my-kb note show quick-thought --meta

# Edit and refine
zkb -T my-kb note edit quick-thought

# Promote to permanent
zkb -T my-kb promote quick-thought
```

### Batch Review with Health Check

```bash
# Check health to find stale fleeting notes
zkb -T my-kb health

# Review the agenda for promotion suggestions
zkb -T my-kb synthesize agenda
```

---

## See Also

- [note update](note.md#update) - Update note metadata (including type)
- [note list](note.md#list) - List notes by type
- [health](health.md) - Find notes that need attention
- [synthesize agenda](synthesize.md#agenda) - Get promotion suggestions
