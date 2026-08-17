# Daily Notes

Quick daily journal entries and time-based note capture.

## Basic Usage

```bash
# Show or create today's daily note
zkb daily

# Create today's note if it doesn't exist
zkb daily --create

# Specific date (YYYY-MM-DD format)
zkb daily 2026-02-21
zkb daily 2026-02-21 --create
```

## Daily Note Properties

Daily notes are automatically created with:
- **Title**: `Daily: YYYY-MM-DD`
- **Slug**: `daily-yyyy-mm-dd`
- **Type**: `fleeting` (by default)

## Using Templates

```bash
# Create with specific template
zkb daily --create --template daily-journal

# Set default template in vault config
# Edit .zkb/config.toml:
# daily_template = "daily-journal"
```

## Creating a Daily Template

```bash
zkb template create daily-journal --content '---
title: Daily: {{date}}
type: fleeting
tags: [daily, journal]
---

# {{date}}

## Morning Intentions
-

## Tasks
- [ ]

## Notes


## Evening Reflection


## Links
'
```

### Template Variables

| Variable | Value |
|----------|-------|
| `{{date}}` | Current date (YYYY-MM-DD) |
| `{{datetime}}` | Full datetime (ISO 8601) |

## Workflow Examples

### Morning Routine
```bash
# Create today's daily note with template
zkb daily --create --template morning-routine

# Edit to add intentions
zkb note edit daily-2026-02-21
```

### Quick Capture
```bash
# Open today's daily note for quick capture
zkb daily --create
zkb note edit daily-$(date +%Y-%m-%d)
```

### Review Past Day
```bash
# View yesterday's note
zkb daily $(date -d "yesterday" +%Y-%m-%d)
```

### Link Daily Notes
In your daily notes, link to other notes:
```markdown
## Notes
- Continued thinking about [[project-idea]]
- Met with team, see [[meeting-2026-02-21]]
```

## Vault Configuration

Set default daily note behavior in `.zkb/config.toml`:

```toml
# Template to use for new daily notes
daily_template = "daily-journal"
```

## JSON Output

```bash
zkb --output json daily
zkb --output json daily 2026-02-21
```

## Tips

1. **Consistent Habit**: Create daily notes at the same time each day
2. **Process Weekly**: Review fleeting daily notes and extract permanent insights
3. **Link Forward**: Reference daily notes from project/topic notes
4. **Use Templates**: Structured templates encourage consistent capture
5. **Date Format**: Always use YYYY-MM-DD for sorting and searching
