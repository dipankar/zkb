# git

Check a vault's Git status and reconcile changes to its Markdown mirror after
Git operations. For hand edits outside Git, use [sync-mirror](sync-mirror.md).

## Synopsis

```bash
zkb -T <TENANT> git <SUBCOMMAND>
```

Select the tenant with `-T` or set `ZKB_TENANT`.

## Subcommands

- [reconcile](#reconcile) - Reconcile changed mirror files with SQLite
- [status](#status) - Check the working tree and look for conflicts
- [init](#init) - Add zkb runtime files to `.gitignore`

---

## reconcile

Reconcile mirror files that differ from their recorded checksums and also
appear in Git's working tree changes. The vault must be inside a Git repository.

### Synopsis

```bash
zkb -T <TENANT> git reconcile [--strategy <STRATEGY>]
```

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `--strategy <STRATEGY>` | `report`, `import`, or `overwrite` | `import` |

- `report` checks for conflict markers without changing notes or files.
- `import` brings changes from the mirror into SQLite. If any affected file
  contains conflict markers, the entire import stops before writing changes.
- `overwrite` replaces changes in the mirror with the contents of SQLite.
  This discards edits in the affected files.

### Examples

```bash
# Check for conflicts before importing
zkb -T my-kb git reconcile --strategy report

# After resolving conflicts, import the changes (the default)
zkb -T my-kb git reconcile
```

If SQLite holds the version you want to keep, discard the edits in the
affected mirror files with the following command.

```bash
zkb -T my-kb git reconcile --strategy overwrite
```

### Output

The summary gives counts for each action, followed by affected note slugs
and any errors. A report with no detected conflicts looks like this.

```
Strategy: report    Imported: 0    Overwritten: 0    Conflicts: 0    Errors: 0
```

---

## status

Show repository information and count changed mirror files and files with
conflict markers.

### Synopsis

```bash
zkb -T <TENANT> git status
```

### Examples

```bash
zkb -T my-kb git status
```

### Output

The branch and commit appear when available.

```
Git repo:   true
Branch:     main
Commit:     968e68c8
Clean:      false
Drifted:    0
Conflicts:  0
```

---

## init

Add ignore rules for zkb runtime files to the repository's `.gitignore`.
You can run this again without duplicating entries.

### Synopsis

```bash
zkb -T <TENANT> git init
```

### Examples

```bash
zkb -T my-kb git init
```

### Output

The command prints the path to `.gitignore` and lists new and existing entries.
If the vault is outside a Git repository, it leaves the vault unchanged.

```
Not inside a git repository — nothing to do.
```
