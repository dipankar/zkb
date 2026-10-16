# template

Template management for creating notes with predefined structure.

## Synopsis

```bash
zkb -T <tenant> template <SUBCOMMAND>
```

## Subcommands

- [list](#list) - List all templates
- [show](#show) - Display a template
- [create](#create) - Create a new template
- [apply](#apply) - Apply a template to create a note
- [delete](#delete) - Delete a template

---

## list

List all available templates.

### Synopsis

```bash
zkb -T <tenant> template list
```

### Output

```
TEMPLATE            DESCRIPTION
daily               Daily note template
meeting             Meeting notes template
literature          Literature review template
```

### JSON Output

```bash
zkb -T my-kb --output json template list
```

---

## show

Display the content of a template.

### Synopsis

```bash
zkb -T <tenant> template show <NAME>
```

### Arguments

| Argument | Description |
|----------|-------------|
| `<NAME>` | Template name |

### Examples

```bash
zkb -T my-kb template show daily
```

### Output

```
Template: daily

# {{title}}

Date: {{date}}

## Morning

-

## Tasks

- [ ]

## Notes


```

---

## create

Create a new template.

### Synopsis

```bash
zkb -T <tenant> template create <NAME> [OPTIONS]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `<NAME>` | Template name |

### Options

| Option | Description |
|--------|-------------|
| `-c, --content <TEXT>` | Template content |
| `--stdin` | Read content from stdin |
| `--description <TEXT>` | Template description |

### Examples

```bash
# Create with inline content
zkb -T my-kb template create meeting --content "# {{title}}\n\nDate: {{date}}\nAttendees: {{attendees}}\n\n## Agenda\n\n## Notes\n\n## Action Items"

# Create from stdin
cat template.md | zkb -T my-kb template create weekly-review --stdin

# With description
zkb -T my-kb template create standup --description "Daily standup notes" --content "# Standup {{date}}\n\n## Yesterday\n\n## Today\n\n## Blockers"
```

### Template Variables

Templates support `{{variable}}` placeholders:

| Variable | Description |
|----------|-------------|
| `{{title}}` | Note title (auto-filled) |
| `{{date}}` | Current date (YYYY-MM-DD) |
| Custom | Any variable name |

Example template:

```markdown
# {{title}}

Date: {{date}}
Author: {{author}}
Project: {{project}}

## Summary

{{content}}

## References

#{{project}} #meeting
```

---

## apply

Apply a template to create a new note.

### Synopsis

```bash
zkb -T <tenant> template apply <TEMPLATE> <TITLE> [OPTIONS]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `<TEMPLATE>` | Template name |
| `<TITLE>` | Note title |

### Options

| Option | Description |
|--------|-------------|
| `-v, --var <KEY=VALUE>` | Variable assignment (repeatable) |

### Examples

```bash
# Apply with variables
zkb -T my-kb template apply meeting "Team Sync 2024-01-15" \
  --var "date=2024-01-15" \
  --var "attendees=Alice, Bob, Charlie"

# Apply daily template
zkb -T my-kb template apply daily "2024-01-15" --var "date=2024-01-15"

# Multiple variables
zkb -T my-kb template apply literature "Book Review" \
  --var "author=Jane Smith" \
  --var "year=2024" \
  --var "rating=5"
```

### Variable Substitution

Given a template:

```markdown
# {{title}}

Author: {{author}}
Date: {{date}}
```

And command:

```bash
zkb -T my-kb template apply book-note "Great Book" --var "author=Jane" --var "date=2024"
```

Creates:

```markdown
# Great Book

Author: Jane
Date: 2024
```

---

## delete

Delete a template.

### Synopsis

```bash
zkb -T <tenant> template delete <NAME>
```

### Arguments

| Argument | Description |
|----------|-------------|
| `<NAME>` | Template name |

### Examples

```bash
zkb -T my-kb template delete old-template
```

---

## Template Examples

### Daily Note

```markdown
# {{title}}

Date: {{date}}

## Morning Review

-

## Tasks

- [ ]

## Evening Review

What went well?

What could improve?

#daily #{{date}}
```

### Meeting Notes

```markdown
# {{title}}

Date: {{date}}
Attendees: {{attendees}}
Type: {{meeting_type}}

## Agenda

1.

## Discussion

## Decisions

## Action Items

- [ ]

#meeting #{{project}}
```

### Literature Note

```markdown
# {{title}}

Source: [[^{{source_slug}}]]
Author: {{author}}
Date Read: {{date}}

## Key Ideas

1.

## Quotes

>

## My Thoughts

## Connections

Related:

#literature #reading
```

---

## See Also

- [note create](note.md#create) - Create notes directly
- [daily](server.md#daily) - Daily note shortcut
