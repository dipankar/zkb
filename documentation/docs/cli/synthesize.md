# synthesize

Synthesis tools for discovering connections, gaps, and patterns in your knowledge base.

## Synopsis

```bash
zkb -T <tenant> synthesize <SUBCOMMAND>
```

## Subcommands

- [agenda](#agenda) - Generate a review agenda
- [gaps](#gaps) - Find knowledge gaps
- [transitive](#transitive) - Discover transitive connections
- [walk](#walk) - Random walk through the graph
- [tags](#tags) - Analyze tag co-occurrence
- [explore](#explore) - Explore a topic neighborhood

---

## agenda

Generate a review agenda suggesting notes to revisit and connections to make.

### Synopsis

```bash
zkb -T <tenant> synthesize agenda [OPTIONS]
```

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `-l, --limit <N>` | Maximum suggestions | 10 |

### Description

The agenda command analyzes your knowledge base and suggests:

- Fleeting notes ready for promotion
- Notes that could be better connected
- Topics with recent activity worth reviewing
- Stale notes that may need updates

### Examples

```bash
# Generate review agenda
zkb -T my-kb synthesize agenda

# Limit to top 5 suggestions
zkb -T my-kb synthesize agenda --limit 5

# JSON output
zkb -T my-kb --output json synthesize agenda
```

### Output

```
Review Agenda
=============

1. [PROMOTE] "Quick thought on caching" (fleeting, 15 days old)
   Suggestion: Promote to permanent note

2. [CONNECT] "Database indexing" <-> "Query optimization"
   Suggestion: These notes share 3 tags but are not linked

3. [REVIEW] "API design patterns" (last updated 60 days ago)
   Suggestion: Review for accuracy, 4 notes link to this

3 items on your agenda
```

---

## gaps

Find knowledge gaps by analyzing the structure of your notes.

### Synopsis

```bash
zkb -T <tenant> synthesize gaps [OPTIONS]
```

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `-l, --limit <N>` | Maximum results | 10 |

### Description

The gaps command identifies areas where your knowledge base may be incomplete:

- Tags with few notes that could use more coverage
- Clusters of notes with weak interconnections
- Topics referenced in content but lacking dedicated notes
- Broken citations or missing literature notes

### Examples

```bash
# Find knowledge gaps
zkb -T my-kb synthesize gaps

# Top 5 gaps
zkb -T my-kb synthesize gaps --limit 5

# JSON output
zkb -T my-kb --output json synthesize gaps
```

### Output

```
Knowledge Gaps
==============

1. Tag "distributed-systems" has 2 notes but 8 references in other notes
   Suggestion: Create more notes on this topic

2. "Consensus algorithms" referenced in 3 notes but no dedicated note exists
   Suggestion: Create a permanent note on this topic

3. Cluster around "machine-learning" has low internal connectivity (0.3)
   Suggestion: Add links between related ML notes

3 gaps identified
```

---

## transitive

Discover transitive connections -- notes that are indirectly related through intermediate links.

### Synopsis

```bash
zkb -T <tenant> synthesize transitive [OPTIONS]
```

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `--min-path <N>` | Minimum path length | 2 |
| `--max-path <N>` | Maximum path length | 3 |
| `-l, --limit <N>` | Maximum results | 10 |

### Description

Finds pairs of notes that are connected through a chain of links but not directly linked. These often represent implicit connections worth making explicit.

### Examples

```bash
# Find transitive connections
zkb -T my-kb synthesize transitive

# Only longer chains
zkb -T my-kb synthesize transitive --min-path 3 --max-path 5

# JSON output
zkb -T my-kb --output json synthesize transitive
```

### Output

```
Transitive Connections
======================

1. "Caching strategies" -> ... -> "Database performance"
   Path: caching-strategies -> memory-management -> database-performance
   Suggestion: Consider a direct link (reference)

2. "REST API design" -> ... -> "Error handling"
   Path: rest-api-design -> http-status-codes -> error-handling
   Suggestion: Consider a direct link (reference)

2 transitive connections found
```

---

## walk

Perform a random walk through the knowledge graph, surfacing unexpected connections.

### Synopsis

```bash
zkb -T <tenant> synthesize walk [OPTIONS]
```

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `--start <NOTE>` | Starting note slug or ID | random |
| `--steps <N>` | Number of steps | 5 |

### Description

Starts from a note (random if not specified) and follows random links, showing the path taken. Useful for serendipitous discovery and creative thinking.

### Examples

```bash
# Random walk from random start
zkb -T my-kb synthesize walk

# Start from a specific note
zkb -T my-kb synthesize walk --start zettelkasten-method

# Longer walk
zkb -T my-kb synthesize walk --steps 10

# JSON output
zkb -T my-kb --output json synthesize walk
```

### Output

```
Random Walk (5 steps)
=====================

1. zettelkasten-method (Zettelkasten Method)
   -> [reference] ->
2. atomic-notes (Atomic Notes)
   -> [continuation] ->
3. note-taking-principles (Note Taking Principles)
   -> [reference] ->
4. spaced-repetition (Spaced Repetition)
   -> [citation] ->
5. ebbinghaus-forgetting (Ebbinghaus Forgetting Curve)

Walk complete. Consider connecting "zettelkasten-method" and "ebbinghaus-forgetting" directly.
```

---

## tags

Analyze tag co-occurrence to discover thematic clusters.

### Synopsis

```bash
zkb -T <tenant> synthesize tags [OPTIONS]
```

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `--min-overlap <N>` | Minimum notes sharing both tags | 2 |
| `-l, --limit <N>` | Maximum results | 10 |

### Description

Finds pairs of tags that frequently appear together on the same notes, revealing thematic clusters and potential structure note candidates.

### Examples

```bash
# Analyze tag co-occurrence
zkb -T my-kb synthesize tags

# Only strong co-occurrences
zkb -T my-kb synthesize tags --min-overlap 5

# JSON output
zkb -T my-kb --output json synthesize tags
```

### Output

```
Tag Co-occurrence
=================

Tags                          Shared Notes    Jaccard
----                          ------------    -------
productivity + time-mgmt      8               0.72
rust + systems-programming    6               0.65
reading + literature          5               0.58
api + rest                    4               0.50

4 tag pairs found (min overlap: 2)
```

---

## explore

Explore the neighborhood around a topic, showing related notes, tags, and connections.

### Synopsis

```bash
zkb -T <tenant> synthesize explore <QUERY> [OPTIONS]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `<QUERY>` | Topic or note slug to explore |

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `-d, --depth <N>` | Exploration depth | 2 |
| `-l, --limit <N>` | Maximum results per category | 10 |

### Description

Combines search, graph traversal, and tag analysis to give a comprehensive view of a topic within your knowledge base.

### Examples

```bash
# Explore a topic
zkb -T my-kb synthesize explore "distributed systems"

# Deeper exploration
zkb -T my-kb synthesize explore "machine learning" --depth 3

# Explore from a specific note
zkb -T my-kb synthesize explore consensus-algorithms

# JSON output
zkb -T my-kb --output json synthesize explore "caching"
```

### Output

```
Exploring: "distributed systems"
================================

Related Notes (by search):
  0.95  distributed-systems-overview    Distributed Systems Overview
  0.82  cap-theorem                     CAP Theorem
  0.71  consensus-algorithms            Consensus Algorithms

Connected Notes (by graph, depth=2):
  distributed-systems-overview
    -> cap-theorem
    -> network-partitions
    -> consistency-models
      -> eventual-consistency
      -> strong-consistency

Related Tags:
  #distributed-systems (5 notes)
  #databases (3 notes)
  #networking (2 notes)

Suggested Connections:
  "consensus-algorithms" and "raft-protocol" share tags but are not linked
```

---

## See Also

- [search](search.md) - Full-text search
- [graph](graph.md) - Graph analysis
- [metrics](metrics.md) - Knowledge base metrics
- [health](health.md) - Health checks
