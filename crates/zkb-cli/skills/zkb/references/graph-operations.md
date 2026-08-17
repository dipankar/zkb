# Graph Operations

Explore the connection graph of your knowledge base to discover relationships and structure.

## Finding Neighbors

Get notes directly connected to a given note:

```bash
# Direct neighbors (depth 1)
zkb graph neighbors my-note

# Extended neighborhood (2 hops)
zkb graph neighbors my-note --depth 2

# Outgoing links only (notes this links TO)
zkb graph neighbors my-note --direction outgoing

# Incoming links only (notes that link TO this)
zkb graph neighbors my-note --direction incoming

# Both directions (default)
zkb graph neighbors my-note --direction both
```

### Depth Parameter
- `--depth 1`: Direct connections only
- `--depth 2`: Include connections of connections
- Higher depths expand exponentially

## Finding Paths

Discover how two notes are connected:

```bash
# Find shortest path between notes
zkb graph path source-note target-note

# Allow longer paths (default max is 5)
zkb graph path source-note target-note --max-length 7
```

### Path Output
Shows the sequence of notes connecting source to target:
```
source-note → intermediate-note → target-note
```

If no path exists within max-length, reports "No path found."

## Finding Problems

### Orphan Notes

Notes with no links (neither incoming nor outgoing):

```bash
zkb graph orphans
```

Orphan notes might:
- Need to be linked to related notes
- Be deleted if no longer relevant
- Serve as entry points (hubs)

### Broken Links

Links pointing to non-existent notes:

```bash
zkb graph broken-links
```

Output shows:
- Source note containing the broken link
- Target slug that doesn't exist
- Line number in source note

## Exporting Graph Data

Export the full graph for visualization or analysis:

```bash
# Export as JSON
zkb graph export --format json

# Export as DOT (Graphviz format)
zkb graph export --format dot
```

### JSON Format
```json
{
  "nodes": [
    {"id": "note-slug", "title": "Note Title", "type": "permanent"}
  ],
  "edges": [
    {"source": "from-slug", "target": "to-slug", "type": "wiki"}
  ]
}
```

### DOT Format
```dot
digraph knowledge {
  "note-a" -> "note-b";
  "note-a" -> "note-c";
}
```

### Visualization

Generate SVG using Graphviz:
```bash
zkb graph export --format dot | dot -Tsvg > graph.svg
```

Generate PNG:
```bash
zkb graph export --format dot | dot -Tpng > graph.png
```

## Graph Health Indicators

A healthy knowledge base typically has:

| Indicator | Healthy | Unhealthy |
|-----------|---------|-----------|
| Orphan notes | Few (<5%) | Many (>20%) |
| Broken links | None | Any |
| Hub connectivity | Multiple paths | Isolated clusters |
| Average links/note | 3-5 | <1 or >10 |

## Use Cases

### Discover Related Topics
```bash
zkb graph neighbors concept-note --depth 2
```

### Find Connection Between Ideas
```bash
zkb graph path idea-a idea-b
```

### Audit Knowledge Base
```bash
zkb graph orphans
zkb graph broken-links
```

### Generate Visualization
```bash
zkb graph export --format dot > kb.dot
dot -Tsvg kb.dot > kb.svg
```

## JSON Output

All graph commands support JSON output:

```bash
zkb --output json graph neighbors my-note
zkb --output json graph orphans
zkb --output json graph broken-links
```
