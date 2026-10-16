# graph

Graph analysis commands for exploring note connections.

## Synopsis

```bash
zkb -T <tenant> graph <SUBCOMMAND>
```

## Subcommands

- [neighbors](#neighbors) - Explore connected notes
- [path](#path) - Find path between notes
- [orphans](#orphans) - Find unconnected notes
- [broken-links](#broken-links) - Find links to non-existent notes
- [export](#export) - Export graph data

---

## neighbors

Show notes connected to a given note.

### Synopsis

```bash
zkb -T <tenant> graph neighbors <NOTE> [OPTIONS]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `<NOTE>` | Note slug or ID |

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `-d, --depth <N>` | Traversal depth | 1 |
| `--direction <DIR>` | Direction: `outgoing`, `incoming`, `both` | `both` |

### Examples

```bash
# Direct neighbors
zkb -T my-kb graph neighbors my-note

# Two levels deep
zkb -T my-kb graph neighbors my-note --depth 2

# Only outgoing links
zkb -T my-kb graph neighbors my-note --direction outgoing

# Only incoming links (backlinks)
zkb -T my-kb graph neighbors my-note --direction incoming
```

### Output

```
Neighbors of "my-note" (depth=1, direction=both):

Outgoing:
  -> other-note (Other Note Title)
  -> another-note (Another Title)

Incoming:
  <- linking-note (A Linking Note)
```

---

## path

Find a path between two notes through their links.

### Synopsis

```bash
zkb -T <tenant> graph path <FROM> <TO> [OPTIONS]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `<FROM>` | Source note slug or ID |
| `<TO>` | Target note slug or ID |

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `--max-length <N>` | Maximum path length | 5 |

### Examples

```bash
# Find any path
zkb -T my-kb graph path source-note target-note

# Allow longer paths
zkb -T my-kb graph path source-note target-note --max-length 10
```

### Output

```
Path from "source-note" to "target-note":

source-note
  -> intermediate-note
    -> target-note

Path length: 2
```

If no path exists:

```
No path found from "source-note" to "target-note" within 5 steps.
```

---

## orphans

Find notes with no incoming or outgoing links.

### Synopsis

```bash
zkb -T <tenant> graph orphans
```

### Output

```
Orphan notes (no links):

01HXYZ...  standalone-note     A Standalone Note
01HXYZ...  isolated-idea       An Isolated Idea

2 orphan notes found
```

### Use Cases

- Find notes that need to be connected
- Identify candidates for deletion
- Review recently created notes

### Examples

```bash
# List orphans
zkb -T my-kb graph orphans

# JSON output
zkb -T my-kb --output json graph orphans | jq '.data | length'
```

---

## broken-links

Find links that point to non-existent notes.

### Synopsis

```bash
zkb -T <tenant> graph broken-links
```

### Output

```
Broken links:

In: my-note (My Note Title)
  -> [[nonexistent-note]] (line 15)
  -> [[typo-slug]] (line 23)

In: another-note (Another Title)
  -> [[missing-reference]] (line 8)

3 broken links in 2 notes
```

### Use Cases

- Clean up dead references
- Find notes you intended to create
- Fix typos in link slugs

### Examples

```bash
# List broken links
zkb -T my-kb graph broken-links

# JSON output
zkb -T my-kb --output json graph broken-links

# Fix by creating missing notes
zkb -T my-kb note create "Missing Reference" --note-type permanent
```

---

## export

Export the complete graph structure.

### Synopsis

```bash
zkb -T <tenant> graph export [OPTIONS]
```

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `--format <FMT>` | Output format: `json`, `dot` | `json` |

### JSON Format

```bash
zkb -T my-kb graph export --format json
```

```json
{
  "nodes": [
    {
      "id": "01HXYZ...",
      "slug": "my-note",
      "title": "My Note",
      "note_type": "permanent",
      "tags": ["productivity"]
    }
  ],
  "edges": [
    {
      "source": "01HXYZ...",
      "target": "01HXYZ...",
      "link_type": "reference",
      "link_text": null
    }
  ]
}
```

### DOT Format

For visualization with Graphviz:

```bash
zkb -T my-kb graph export --format dot
```

```dot
digraph knowledge_graph {
    rankdir=LR;
    node [shape=box];

    "my-note" [label="My Note"];
    "other-note" [label="Other Note"];
    "my-note" -> "other-note";
}
```

### Visualization

```bash
# Export and visualize
zkb -T my-kb graph export --format dot > graph.dot
dot -Tpng graph.dot -o graph.png
```

---

## Link Types

Links between notes have one of four types:

| Type | Description |
|------|-------------|
| `reference` | General reference between notes |
| `citation` | Citation of a source or literature note |
| `continuation` | Continuation of an idea or argument |
| `structure` | Structural link (e.g., from a structure note to its children) |

---

## See Also

- [backlinks](search.md#backlinks) - Note-specific backlinks
- [search](search.md) - Text-based search
- [metrics](metrics.md) - Knowledge base metrics
