# Tags

Tags provide a secondary way to organize and discover notes alongside links.

## Adding Tags

Add tags directly in your note content using hashtag syntax:

```markdown
# Meeting Notes

Discussed the project timeline and budget.

#meeting #project-alpha #2024
```

Tags are extracted automatically when the note is saved.

## Tag Rules

### Valid Tags

- Start with `#`
- Alphanumeric characters, hyphens, underscores
- Case-insensitive (`#Meeting` = `#meeting`)

### Examples

```markdown
#productivity
#project-x
#2024_q1
#high-priority
```

## Tag Commands

### List All Tags

```bash
zkb tag list
```

Output:

```
TAG                 COUNT
productivity        12
meeting             8
project-alpha       5
reference           3
```

### Find Notes by Tag

```bash
zkb tag notes productivity
```

Output:

```
Notes tagged "productivity":

01HXYZ...  getting-things-done       Getting Things Done Review
01HXYZ...  time-blocking             Time Blocking Method
01HXYZ...  pomodoro-technique        The Pomodoro Technique
```

### Rename a Tag

Rename across all notes:

```bash
zkb tag rename old-tag new-tag
```

This updates every note containing `#old-tag`.

### Delete a Tag

Remove a tag from all notes:

```bash
zkb tag delete obsolete-tag
```

## Tags vs Links

| Aspect | Tags | Links |
|--------|------|-------|
| Purpose | Categorization | Connection |
| Relationship | Note → Category | Note → Note |
| Discovery | Browse by category | Follow connections |
| Structure | Flat | Graph |

### When to Use Tags

- Broad categories: `#productivity`, `#health`, `#work`
- Status markers: `#todo`, `#review`, `#archive`
- Time periods: `#2024`, `#q1`
- Project labels: `#project-alpha`

### When to Use Links

- Conceptual relationships
- Building arguments
- Creating paths through ideas
- Citing sources

## Best Practices

### Keep Tags Broad

Tags work best for high-level categories:

```markdown
# Good: Broad, reusable
#productivity #reading #technology

# Too specific: Creates orphan tags
#productivity-hacks-from-book-xyz #reading-in-morning
```

### Combine with Links

Tags categorize; links connect:

```markdown
# Deep Work Principles

The concept of [[deep-work]] relates to [[flow-state]] and
[[attention-management]].

#productivity #focus #book-notes
```

### Consistent Naming

Pick a convention and stick to it:

```markdown
# Pick one style
#project-alpha  (kebab-case)
#project_alpha  (snake_case)
#ProjectAlpha   (PascalCase)
```

## Searching with Tags

Combine tags with search:

```bash
# Search within tagged notes
zkb search --tag productivity "time management"
```

## API Access

Tags are included in note responses:

```bash
curl http://localhost:3847/api/notes/my-note | jq '.data.tags'
```

```json
["productivity", "meeting", "2024"]
```

List all tags via API:

```bash
curl http://localhost:3847/api/tags | jq
```

```json
{
  "success": true,
  "data": [
    {"name": "productivity", "count": 12},
    {"name": "meeting", "count": 8}
  ]
}
```
