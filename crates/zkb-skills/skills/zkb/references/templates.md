# Templates

Create reusable note templates with variable substitution for consistent note structure.

## Built-in Templates

`zkb` ships eight built-in templates that work in every vault out of the box. Use them directly with `template apply`; no setup required.

| Name | Note type | Variables (besides built-ins) | Use case |
|------|-----------|-------------------------------|----------|
| `permanent` | permanent | — | Atomic permanent note: claim, evidence, links |
| `literature` | literature | `source_title`, `source_authors`, `source_url` | Notes from a source |
| `fleeting` | fleeting | — | Quick capture |
| `structure` | structure | — | Map-of-Content scaffold |
| `daily` | fleeting | — | Daily journal |
| `meeting-notes` | literature | `attendees` | Meeting record |
| `decision-record` | permanent | `status` | ADR-style decision record |
| `project-plan` | structure | `goal`, `deadline` | Project plan |

```bash
zkb -T my-kb template list                                                 # all (builtin + user)
zkb -T my-kb template show meeting-notes                                   # see the body
zkb -T my-kb template apply decision-record "Use Postgres" --var status="proposed"
```

User templates with the same name shadow built-ins. Built-in resolution happens at the library layer (`zkb-templates` crate), so they're available even before you create any user templates.

## Managing Templates

### List Templates

```bash
zkb -T my-kb template list
```

### Show Template Content

```bash
zkb -T my-kb template show meeting-notes
```

### Create Template

```bash
# Inline content
zkb -T my-kb template create research-note --content '---
title: {{title}}
type: literature
tags: [research, {{topic}}]
---

# {{title}}

**Source**: {{source}}

## Summary

## Key Points

## Questions

## Links
'

# From stdin
cat my-template.md | zkb -T my-kb template create my-template --stdin

# With description
zkb -T my-kb template create weekly-review --content '...' --description "Weekly review template"
```

### Delete Template

```bash
zkb -T my-kb template delete old-template
```

## Template Syntax

Templates use `{{variable}}` for substitution:

```markdown
---
title: {{title}}
type: {{note_type}}
tags: [{{primary_tag}}, {{secondary_tag}}]
---

# {{title}}

Created: {{date}}
Author: {{author}}

## Content

{{body}}
```

## Applying Templates

```bash
# Basic usage
zkb -T my-kb template apply meeting-notes "Project Sync Meeting"

# With variables
zkb -T my-kb template apply meeting-notes "Project Sync" \
  --var "date=2026-02-21" \
  --var "attendees=Alice, Bob, Charlie" \
  --var "project=zkb"
```

### Variable Assignment
- Format: `--var "key=value"`
- Multiple variables: repeat `--var`
- Values with spaces: use quotes

## Built-in Variables

These are auto-populated if not provided:

| Variable | Value | Example |
|----------|-------|---------|
| `{{date}}` | Current date | 2026-02-21 |
| `{{datetime}}` | Full datetime | 2026-02-21T10:30:00Z |
| `{{title}}` | Note title (from command) | Project Sync |

## Example Templates

### Literature Note

```markdown
---
title: "{{title}}"
type: literature
tags: [reading, {{topic}}]
---

# {{title}}

**Source**: {{source}}
**Author**: {{author}}
**Date Read**: {{date}}

## Summary


## Key Points
-

## Quotes
>

## My Thoughts


## Questions


## Links
- Citation: [[^{{source_slug}}]]
```

### Meeting Notes

```markdown
---
title: "Meeting: {{title}}"
type: fleeting
tags: [meeting, {{project}}]
---

# {{title}}

**Date**: {{date}}
**Attendees**: {{attendees}}
**Project**: {{project}}

## Agenda
1.

## Discussion


## Decisions
-

## Action Items
- [ ]

## Next Meeting

```

### Structure Note (Index/MOC)

```markdown
---
title: "{{project}} Index"
type: structure
tags: [project, index]
---

# {{project}}

## Overview
{{description}}

## Status
- Start Date: {{start_date}}
- Status: Active

## Key Notes
-

## Tasks
- [ ]

## Resources
-

## Links
```

### Weekly Review

```markdown
---
title: "Week {{week_number}} Review"
type: fleeting
tags: [weekly, review]
---

# Week {{week_number}} Review

**Week of**: {{date}}

## Accomplishments
-

## Challenges
-

## Learnings
-

## Next Week Focus
-

## Notes to Process
-
```

## Tips

1. **Keep Templates Simple**: Don't over-engineer
2. **Use Consistent Variables**: Same names across templates
3. **Include Prompts**: Empty sections guide note-taking
4. **Tag Templates**: Include relevant tags in template
5. **Document Templates**: Use `--description` for clarity

## JSON Output

```bash
zkb -T my-kb -o json template list
zkb -T my-kb -o json template show my-template
```
