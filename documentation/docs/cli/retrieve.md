# retrieve

Gather context for a query: full-text matches plus the notes they link to.

## Synopsis

```bash
zkb -T <tenant> retrieve <QUERY> [OPTIONS]
```

## Description

The `retrieve` command is built for handing context to an AI agent in one call. It runs in two steps:

1. **Primary matches** - an FTS5 full-text search for `<QUERY>`, ranked by relevance, up to `--limit` notes.
2. **Supporting context** - for each primary match, up to 5 notes it links to (one hop), skipping notes already included.

Each returned note carries its full content, a `retrieval_method` (`fts` or `link_hop_1`) and a relevance score. Linked notes inherit half the relevance of the note that linked to them.

Use `search` when you only want ranked matches; use `retrieve` when you want the surrounding linked notes as well.

## Arguments

| Argument | Description |
|----------|-------------|
| `<QUERY>` | Full-text search query (FTS5 syntax) |

## Options

| Option | Description | Default |
|--------|-------------|---------|
| `-l, --limit <N>` | Maximum number of primary matches | 10 |

Global options such as `-o json` apply.

## Examples

```bash
# Context for a topic
zkb -T my-kb retrieve "attention in transformers"

# Fewer primary matches
zkb -T my-kb retrieve "consensus" --limit 3

# JSON for an agent or script
zkb -T my-kb -o json retrieve "zettelkasten"
```

## Output

### Human Format

```
=== Context Retrieval: "zettelkasten" ===

Primary matches (2):
  [fts] Zettelkasten Method (zettelkasten-method)
    A note-taking method built on atomic, linked notes...

  [fts] Atomic Notes (atomic-notes)
    Each note should capture exactly one idea...

Supporting context (1):
  [link_hop_1] Note-Taking Systems (note-taking-systems)

Total notes considered: 3
```

### JSON Format

With `-o json`, the output is `{"success": true, "data": {...}}`, where `data` has `primary` and `supporting` arrays of notes (each with `note`, `content`, `retrieval_method`, `relevance`) and a `total_considered` count.

## MCP

The same operation is exposed to agents as the `retrieve_context` MCP tool.

---

## See Also

- [search](search.md) - Full-text search
- [note show](note.md#show) - Show a single note
- [backlinks](search.md#backlinks) - Find notes linking to a note
