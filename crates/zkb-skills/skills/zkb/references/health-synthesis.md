# Health, Synthesis, and Retrieval

Commands for assessing knowledge base quality, discovering connections, and retrieving rich context.

## Health Report

Get a comprehensive quality score for your knowledge base:

```bash
# Full health report
zkb -T my-kb health

# Score only (0-100, good for scripting)
zkb -T my-kb health --score-only
```

### Health Report Contents
- **Overall score**: 0-100 quality rating
- **Orphan notes**: Notes with no incoming or outgoing links
- **Broken links**: Links pointing to non-existent notes
- **Stale notes**: Notes not updated in a long time
- **Type distribution**: Balance of note types (permanent, fleeting, literature, structure)
- **Recommendations**: Actionable suggestions for improvement

### Score Ranges

| Score | Rating | Meaning |
|-------|--------|---------|
| 80-100 | Excellent | Well-connected, few orphans, notes are current |
| 60-79 | Good | Mostly connected, some areas to improve |
| 40-59 | Fair | Many orphans or broken links, needs attention |
| 0-39 | Poor | Disconnected notes, significant maintenance needed |

## Graph Metrics

Compute and view PageRank, degree centrality, and other structural metrics:

```bash
# Recompute all metrics for the knowledge base
zkb -T my-kb metrics compute

# Show metrics for a specific note
zkb -T my-kb metrics show my-note-slug
```

### Available Metrics
- **PageRank**: Importance score based on link structure (higher = more central)
- **In-degree**: Number of notes linking TO this note
- **Out-degree**: Number of notes this note links TO
- **Degree centrality**: Combined connectedness measure

## Synthesis Commands

Discover hidden connections and opportunities in your knowledge base.

### Semantic Gaps

Find notes that share tags but are not directly linked (potential connections):

```bash
# Default: require at least 2 shared tags
zkb -T my-kb synthesize gaps

# Require more shared tags for higher precision
zkb -T my-kb synthesize gaps --min-tags 3
```

### Transitive Connections

Find cases where A links to B and B links to C, but A does not link to C:

```bash
zkb -T my-kb synthesize transitive
```

These are opportunities to create direct connections between related notes.

### Random Walk

Explore the knowledge graph randomly for serendipitous discovery:

```bash
# Random starting point, 10 steps
zkb -T my-kb synthesize walk

# Start from a specific note
zkb -T my-kb synthesize walk --start my-note

# Custom number of steps
zkb -T my-kb synthesize walk --steps 15
zkb -T my-kb synthesize walk --start my-note --steps 5
```

### Tag Co-occurrence

Analyze which tags appear together frequently:

```bash
zkb -T my-kb synthesize tags
```

Helps identify implicit topic clusters and suggests potential structure notes.

### Synthesis Agenda

Generate a comprehensive action list combining all synthesis insights:

```bash
zkb -T my-kb synthesize agenda
```

The agenda includes:
- Semantic gaps to bridge
- Transitive connections to create
- Stale notes to review
- Dangling references to explore
- Overall recommendations

This is particularly useful for AI agent consumption (via MCP).

### Dangling References

Find links that point to notes that don't exist yet (ideas to explore):

```bash
zkb -T my-kb synthesize explore
```

These represent future notes waiting to be created.

## Multi-hop Context Retrieval

Search notes and automatically expand results by following links for richer context:

```bash
# Basic retrieval
zkb -T my-kb retrieve "machine learning ethics"

# Limit number of notes returned
zkb -T my-kb retrieve "transformer attention mechanism" --limit 15
```

### How It Works
1. Performs full-text search for the query
2. Takes the top matching notes
3. Follows outgoing and incoming links to gather context
4. Returns a combined set of notes with content and relationships

This is the recommended way for AI agents to gather context before generating responses.

## Workflow Examples

### Weekly Knowledge Base Maintenance

```bash
# 1. Check overall health
zkb -T my-kb health

# 2. Review synthesis opportunities
zkb -T my-kb synthesize agenda

# 3. Find and fix orphan notes
zkb -T my-kb graph orphans

# 4. Process semantic gaps
zkb -T my-kb synthesize gaps

# 5. Recompute metrics after changes
zkb -T my-kb metrics compute
```

### Discovery Session

```bash
# 1. Take a random walk to find unexpected connections
zkb -T my-kb synthesize walk --steps 20

# 2. Check what tags cluster together
zkb -T my-kb synthesize tags

# 3. Look for transitive connection opportunities
zkb -T my-kb synthesize transitive

# 4. Explore dangling references
zkb -T my-kb synthesize explore
```

### AI-Assisted Research

```bash
# 1. Retrieve context on a topic
zkb -T my-kb retrieve "attention mechanisms in NLP" --limit 10

# 2. Get the full synthesis agenda
zkb -T my-kb synthesize agenda

# 3. Check health after adding new notes
zkb -T my-kb health
```

## JSON Output

All commands support JSON output:

```bash
zkb -T my-kb -o json health
zkb -T my-kb -o json metrics compute
zkb -T my-kb -o json metrics show my-note
zkb -T my-kb -o json synthesize gaps
zkb -T my-kb -o json synthesize transitive
zkb -T my-kb -o json synthesize walk
zkb -T my-kb -o json synthesize tags
zkb -T my-kb -o json synthesize agenda
zkb -T my-kb -o json synthesize explore
zkb -T my-kb -o json retrieve "query"
```

## Tips

1. **Run health regularly**: Track your score over time to maintain quality
2. **Process the agenda**: Use `synthesize agenda` as a to-do list for knowledge base maintenance
3. **Bridge gaps**: When `synthesize gaps` suggests connections, create the links
4. **Use retrieval for AI**: `retrieve` gives AI agents the richest context for answering questions
5. **Metrics after changes**: Run `metrics compute` after adding many notes or links
6. **Random walks for creativity**: `synthesize walk` can reveal unexpected conceptual paths
