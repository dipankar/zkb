# health

Check the health and quality of your knowledge base.

## Synopsis

```bash
zkb -T <tenant> health [OPTIONS]
```

## Description

The `health` command analyzes your knowledge base and reports on its overall quality. It checks for common issues such as orphan notes, broken links, untagged notes, and connectivity problems. It produces a health score from 0 to 100.

## Options

| Option | Description |
|--------|-------------|
| `--score-only` | Print only the numeric health score (useful for scripting) |

## Output

### Full Report

```bash
zkb -T my-kb health
```

```
Knowledge Base Health Report
============================

Overall Score: 82/100

Checks:
  [PASS] No broken links
  [WARN] 5 orphan notes found
  [PASS] All notes have tags
  [WARN] 3 fleeting notes older than 30 days
  [PASS] Graph connectivity: 94%

Recommendations:
  - Connect or delete 5 orphan notes
  - Review 3 stale fleeting notes (consider promoting to permanent)
```

### Score Only

```bash
zkb -T my-kb health --score-only
```

```
82
```

This is useful for scripting and monitoring:

```bash
# Alert if health drops below threshold
score=$(zkb -T my-kb health --score-only)
if [ "$score" -lt 70 ]; then
  echo "Knowledge base health is low: $score"
fi
```

### JSON Output

```bash
zkb -T my-kb --output json health
```

```json
{
  "success": true,
  "data": {
    "score": 82,
    "checks": [
      {
        "name": "broken_links",
        "status": "pass",
        "message": "No broken links"
      },
      {
        "name": "orphan_notes",
        "status": "warn",
        "message": "5 orphan notes found",
        "count": 5
      },
      {
        "name": "tagged_notes",
        "status": "pass",
        "message": "All notes have tags"
      },
      {
        "name": "stale_fleeting",
        "status": "warn",
        "message": "3 fleeting notes older than 30 days",
        "count": 3
      },
      {
        "name": "connectivity",
        "status": "pass",
        "message": "Graph connectivity: 94%",
        "value": 0.94
      }
    ],
    "recommendations": [
      "Connect or delete 5 orphan notes",
      "Review 3 stale fleeting notes (consider promoting to permanent)"
    ]
  }
}
```

## Examples

```bash
# Full health check
zkb -T my-kb health

# Just the score
zkb -T my-kb health --score-only

# JSON for automation
zkb -T my-kb --output json health | jq '.data.score'

# Check health of a different tenant
zkb -T research health
```

---

## See Also

- [graph orphans](graph.md#orphans) - Find orphan notes
- [graph broken-links](graph.md#broken-links) - Find broken links
- [metrics](metrics.md) - Detailed knowledge base metrics
- [promote](promote.md) - Promote fleeting notes to permanent
