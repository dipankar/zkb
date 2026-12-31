# skill

Inspect and manage the Claude Code skill bundled with zkb. These commands
work without a tenant.

## Synopsis

```bash
zkb skill <SUBCOMMAND>
zkb install-skill [--force]
```

## Common subcommands

- [list](#list) - Check the bundled version and installation status
- [install](#install) - Install the skill or use the [install-skill shortcut](#install-skill)
- [uninstall](#uninstall) - Remove the installed copy
- [show](#show) - Inspect the bundled files or print `SKILL.md`

---

## list

### Synopsis

```bash
zkb skill list
```

### Examples

```bash
zkb -o json skill list
```

### Output

Lists the skill's name, version, description, tags, file count, and checksum.
In JSON output, check `installed`, `sync_state`, and `install_path` for
installation details.

---

## install

Install the bundled skill in `~/.claude/skills/zkb/`.

### Synopsis

```bash
zkb skill install [--force]
```

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `--force` | Reinstall even if the installed copy is up to date | `false` |

### Examples

```bash
zkb skill install
zkb skill install --force
```

### Output

An installation or update prints the skill name, version, and destination.
If the installed copy is already current, running the command without
`--force` prints the following message.

```
Skill 'zkb' is already installed and up to date.
Use --force to reinstall.
```

### install-skill

`zkb install-skill` is a shortcut for `zkb skill install`. Both forms accept
`--force` and produce the same output.

```bash
zkb install-skill
zkb install-skill --force
```

---

## uninstall

Remove the installed skill from `~/.claude/skills/`. The bundled copy remains
available for reinstallation.

### Synopsis

```bash
zkb skill uninstall
```

### Examples

```bash
zkb skill uninstall
zkb skill list
```

### Output

The first command prints the path of the removed directory. The second
confirms that the skill is no longer installed.

---

## show

Inspect the skill bundled with the current zkb binary.

### Synopsis

```bash
zkb skill show [--raw]
```

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `--raw` | Print the full contents of the bundled `SKILL.md` | `false` |

### Examples

```bash
zkb skill show
zkb skill show --raw
```

### Output

By default, the command prints the skill name, version, description, checksum,
tags, and included files. With `--raw`, it writes the Markdown directly to stdout.
