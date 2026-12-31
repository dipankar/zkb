# sync-mirror

Compare the Markdown files in a tenant's `notes/` directory with the notes in
SQLite. Run the default report before deciding which edits to keep.

## Synopsis

```bash
zkb -T <TENANT> sync-mirror [--strategy <STRATEGY>]
```

Select the tenant with `-T` or set `ZKB_TENANT`.

## Options

| Option | Description | Default |
|--------|-------------|---------|
| `--strategy <STRATEGY>` | `report`, `overwrite`, or `import` | `report` |

- `report` lists differences without changing notes or files.
- `overwrite` rebuilds changed files from SQLite, discarding hand edits.
- `import` saves the edited Markdown bodies to SQLite and refreshes the mirror.
  Edits to front matter are ignored.

Both `overwrite` and `import` regenerate stale and missing mirror files from
SQLite. All strategies leave orphaned files in place.

## Examples

```bash
# Inspect the mirror without changing it
zkb -T my-kb sync-mirror

# Keep the edits made in your Markdown editor
zkb -T my-kb sync-mirror --strategy import
```

Use `overwrite` only when you want to discard hand edits and restore the files
from SQLite.

```bash
zkb -T my-kb sync-mirror --strategy overwrite
```

## Output

```
Strategy: report    Drifted: 1    Stale: 0    Missing: 0    Orphaned: 0    Reconciled: 0    Errors: 0

Drifted slugs:
    meeting-notes
```

**Drifted** files have edits on disk. **Stale** files are unchanged on disk
but behind SQLite. **Missing** files have a note in SQLite and no mirror file.
**Orphaned** files have no matching note in SQLite.

For changes in a Git working tree, see [git reconcile](git.md#reconcile).
