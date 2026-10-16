# metrics

Compute and display knowledge base metrics.

## Synopsis

```bash
zkb -T <tenant> metrics <SUBCOMMAND>
```

## Subcommands

- [compute](#compute) - Compute metrics for the knowledge base
- [show](#show) - Display previously computed metrics

---

## compute

Compute metrics for the knowledge base. This analyzes the full graph and note structure.

### Synopsis

```bash
zkb -T <tenant> metrics compute
```

### Description

Computes a comprehensive set of metrics about your knowledge base, including graph density, clustering coefficients, note type distributions, link type distributions, and connectivity analysis. Results are cached so that `metrics show` can display them without recomputation.

### Examples

```bash
# Compute metrics
zkb -T my-kb metrics compute

# JSON output
zkb -T my-kb --output json metrics compute
```

### Output

```
Computing metrics for "my-kb"...

Graph Metrics:
  Nodes:              156
  Edges:              423
  Density:            0.035
  Avg Degree:         5.42
  Clustering Coeff:   0.31
  Connected Components: 3
  Largest Component:  148 nodes (94.9%)

Note Type Distribution:
  permanent:     89  (57.1%)
  fleeting:      23  (14.7%)
  literature:    31  (19.9%)
  structure:     13  (8.3%)

Link Type Distribution:
  reference:     245  (57.9%)
  citation:       98  (23.2%)
  continuation:   52  (12.3%)
  structure:      28  (6.6%)

Metrics computed and cached.
```

### JSON Output

```bash
zkb -T my-kb --output json metrics compute
```

```json
{
  "success": true,
  "data": {
    "graph": {
      "nodes": 156,
      "edges": 423,
      "density": 0.035,
      "avg_degree": 5.42,
      "clustering_coefficient": 0.31,
      "connected_components": 3,
      "largest_component_size": 148
    },
    "note_types": {
      "permanent": 89,
      "fleeting": 23,
      "literature": 31,
      "structure": 13
    },
    "link_types": {
      "reference": 245,
      "citation": 98,
      "continuation": 52,
      "structure": 28
    },
    "computed_at": "2024-01-15T10:30:00Z"
  }
}
```

---

## show

Display previously computed metrics without recomputation.

### Synopsis

```bash
zkb -T <tenant> metrics show
```

### Description

Displays the most recently computed metrics. If metrics have never been computed, this command will suggest running `metrics compute` first.

### Examples

```bash
# Show cached metrics
zkb -T my-kb metrics show

# JSON output
zkb -T my-kb --output json metrics show
```

### Output

```
Knowledge Base Metrics (computed 2024-01-15T10:30:00Z)
======================================================

Graph Metrics:
  Nodes:              156
  Edges:              423
  Density:            0.035
  Avg Degree:         5.42
  Clustering Coeff:   0.31
  Connected Components: 3
  Largest Component:  148 nodes (94.9%)

Note Type Distribution:
  permanent:     89  (57.1%)
  fleeting:      23  (14.7%)
  literature:    31  (19.9%)
  structure:     13  (8.3%)

Link Type Distribution:
  reference:     245  (57.9%)
  citation:       98  (23.2%)
  continuation:   52  (12.3%)
  structure:      28  (6.6%)
```

If no metrics have been computed:

```
No metrics available. Run `zkb -T my-kb metrics compute` first.
```

---

## Use Cases

### Track Growth Over Time

```bash
# Compute and record metrics periodically
zkb -T my-kb metrics compute
zkb -T my-kb --output json metrics show | jq '.data.graph.nodes'
```

### Assess Knowledge Base Quality

```bash
# Check density and connectivity
zkb -T my-kb metrics compute
# A density above 0.02 and clustering above 0.2 indicates good interconnection
```

### Compare Tenants

```bash
# Compare metrics across tenants
zkb -T work metrics compute
zkb -T personal metrics compute
zkb -T work --output json metrics show | jq '.data.graph'
zkb -T personal --output json metrics show | jq '.data.graph'
```

---

## See Also

- [health](health.md) - Knowledge base health checks
- [graph](graph.md) - Graph analysis commands
- [stats](server.md#stats) - Basic vault statistics
