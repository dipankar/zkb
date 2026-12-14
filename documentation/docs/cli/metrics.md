# metrics

Compute and display per-note graph metrics (degree and PageRank).

## Synopsis

```bash
zkb -T <tenant> metrics <SUBCOMMAND>
```

## Subcommands

- [compute](#compute) - Recompute metrics for every note and cache them
- [show](#show) - Show the cached metrics for one note

---

## compute

### Synopsis

```bash
zkb -T <tenant> metrics compute
```

### Description

Computes, for every note, its in-degree and out-degree (resolved wiki-links
only) and its PageRank over the link graph, and caches the results in the
`node_metrics` table so `metrics show` can read them without recomputing.

The `betweenness` and `cluster_id` fields are reserved: betweenness is
currently always `0.0` and `cluster_id` is always `null` (community
detection is not implemented yet).

### Examples

```bash
zkb -T my-kb metrics compute
zkb -T my-kb --output json metrics compute
```

### Output

```
Computed metrics for 4 notes.

Note                               In    Out   PageRank
-------------------------------------------------------
second                              1      0   0.069375
third                               0      0   0.037500
fourth                              0      1   0.037500
fifth                               0      0   0.037500
```

### JSON Output

`data` is an array with one object per note:

```json
{
  "success": true,
  "data": [
    {
      "note_id": "01M9SSEZKV4J6K7ZNS7P1CJZ7D",
      "slug": "second",
      "title": "Second",
      "degree_in": 1,
      "degree_out": 0,
      "pagerank": 0.069375,
      "betweenness": 0.0,
      "cluster_id": null
    }
  ]
}
```

---

## show

### Synopsis

```bash
zkb -T <tenant> metrics show <NOTE>
```

### Description

Shows the cached metrics for one note (slug or ID). Run `metrics compute`
first; a note with no cached metrics, or that does not exist, is reported as
not found (exit code 4).

### Examples

```bash
zkb -T my-kb metrics show second
zkb -T my-kb --output json metrics show second
```

### Output

```
=== Metrics: Second ===
  In-degree:  1
  Out-degree: 0
  PageRank:   0.069375
```

---

## See Also

- [health](health.md) - Knowledge base health report (orphans, dead ends, score)
- [graph](graph.md) - Graph analysis commands
- [stats](server.md#stats) - Basic vault statistics
