# Graph Operations

Explore the connection graph of your knowledge base to discover relationships and structure.

## Finding Neighbors

Get notes directly connected to a given note:

```bash
# Direct neighbors (depth 1)
zkb -T my-kb graph neighbors my-note

# Extended neighborhood (2 hops)
zkb -T my-kb graph neighbors my-note --depth 2

# Outgoing links only (notes this links TO)
zkb -T my-kb graph neighbors my-note --direction outgoing

# Incoming links only (notes that link TO this)
zkb -T my-kb graph neighbors my-note --direction incoming

# Both directions (default)
zkb -T my-kb graph neighbors my-note --direction both
```

### Depth Parameter
- `--depth 1`: Direct connections only
- `--depth 2`: Include connections of connections
- Higher depths expand exponentially

## Finding Paths

Discover how two notes are connected:

```bash
# Find shortest path between notes
zkb -T my-kb graph path source-note target-note

# Allow longer paths (default max is 5)
zkb -T my-kb graph path source-note target-note --max-length 7
```

### Path Output
Shows the sequence of notes connecting source to target:
```
source-note -> intermediate-note -> target-note
```

If no path exists within max-length, reports "No path found."

## Finding Problems

### Orphan Notes

Notes with no links (neither incoming nor outgoing):

```bash
zkb -T my-kb graph orphans
```

Orphan notes might:
- Need to be linked to related notes
- Be deleted if no longer relevant
- Serve as entry points (structure notes)

### Broken Links

Links pointing to non-existent notes:

```bash
zkb -T my-kb graph broken-links
```

Output shows:
- Source note containing the broken link
- Target slug that doesn't exist
- Line number in source note

## Graph Metrics

Compute and view PageRank, degree centrality, and other metrics:

```bash
# Recompute all metrics (PageRank, degree, etc.)
zkb -T my-kb metrics compute

# Show metrics for a specific note
zkb -T my-kb metrics show my-note
```

### Metrics Available
- **PageRank**: Importance based on link structure
- **In-degree**: Number of incoming links
- **Out-degree**: Number of outgoing links
- **Degree centrality**: Overall connectedness

## Health Report

Get a comprehensive quality score for your knowledge base:

```bash
# Full health report
zkb -T my-kb health

# Score only (0-100)
zkb -T my-kb health --score-only
```

The health report includes:
- Overall quality score (0-100)
- Orphan note count
- Broken link count
- Stale note detection
- Type distribution analysis

## Exporting Graph Data

Export the full graph for visualization or analysis:

```bash
# Export as JSON
zkb -T my-kb graph export --format json

# Export as DOT (Graphviz format)
zkb -T my-kb graph export --format dot
```

### JSON Format
```json
{
  "nodes": [
    {"id": "note-slug", "title": "Note Title", "type": "permanent"}
  ],
  "edges": [
    {"source": "from-slug", "target": "to-slug", "type": "reference"}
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
zkb -T my-kb graph export --format dot | dot -Tsvg > graph.svg
```

Generate PNG:
```bash
zkb -T my-kb graph export --format dot | dot -Tpng > graph.png
```

## Synthesis and Discovery

Use the synthesize command to discover hidden connections:

```bash
# Find notes sharing tags but not linked
zkb -T my-kb synthesize gaps --min-tags 2

# Find transitive connection opportunities (A->B->C but not A->C)
zkb -T my-kb synthesize transitive

# Random walk exploration for serendipitous discovery
zkb -T my-kb synthesize walk --steps 10
zkb -T my-kb synthesize walk --start my-note --steps 5

# Tag co-occurrence analysis
zkb -T my-kb synthesize tags

# Full synthesis agenda (for agent consumption)
zkb -T my-kb synthesize agenda

# Find dangling references (ideas to explore)
zkb -T my-kb synthesize explore
```

## Multi-hop Context Retrieval

Search and expand via links for deep context:

```bash
# Retrieve notes matching query + their linked neighbors
zkb -T my-kb retrieve "machine learning ethics" --limit 10
```

## Graph Health Indicators

A healthy knowledge base typically has:

| Indicator | Healthy | Unhealthy |
|-----------|---------|-----------|
| Orphan notes | Few (<5%) | Many (>20%) |
| Broken links | None | Any |
| Structure note connectivity | Multiple paths | Isolated clusters |
| Average links/note | 3-5 | <1 or >10 |
| Health score | 70-100 | <50 |

## Use Cases

### Discover Related Topics
```bash
zkb -T my-kb graph neighbors concept-note --depth 2
```

### Find Connection Between Ideas
```bash
zkb -T my-kb graph path idea-a idea-b
```

### Audit Knowledge Base
```bash
zkb -T my-kb health
zkb -T my-kb graph orphans
zkb -T my-kb graph broken-links
zkb -T my-kb metrics compute
```

### Generate Visualization
```bash
zkb -T my-kb graph export --format dot > kb.dot
dot -Tsvg kb.dot > kb.svg
```

### Discovery Session
```bash
zkb -T my-kb synthesize agenda
zkb -T my-kb synthesize gaps
zkb -T my-kb synthesize walk --steps 15
```

## JSON Output

All graph commands support JSON output:

```bash
zkb -T my-kb -o json graph neighbors my-note
zkb -T my-kb -o json graph orphans
zkb -T my-kb -o json graph broken-links
zkb -T my-kb -o json health
zkb -T my-kb -o json metrics show my-note
zkb -T my-kb -o json synthesize agenda
zkb -T my-kb -o json retrieve "query"
```
