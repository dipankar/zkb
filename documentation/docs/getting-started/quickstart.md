# Quick Start

Get up and running with zkb in 5 minutes.

## Create a Tenant

A **tenant** is an isolated knowledge base. Each tenant has its own SQLite database and pack file for attachments. Create one:

```bash
zkb tenant create myproject --description "My research project"
```

This registers the tenant in the global registry at `~/.zkb/tenants.db` and creates a vault directory at `~/.zkb/myproject/`.

List your tenants:

```bash
zkb tenant list
```

## Create Your First Note

Create a permanent note (your core knowledge):

```bash
zkb -T myproject note create "What is Zettelkasten" --note-type permanent
```

This opens your `$EDITOR`. Write some content:

```markdown
The Zettelkasten is a personal knowledge management system developed by
Niklas Luhmann. It emphasizes atomic notes, explicit linking, and
emergent structure.

Key principles:
- One idea per note
- Link notes together
- Let structure emerge

See also: [[note-taking-methods]]
```

Save and close your editor.

You can also pass content inline or via stdin:

```bash
# Inline content
zkb -T myproject note create "Quick thought" --note-type fleeting \
  -c "An idea I want to capture before I forget."

# From stdin
echo "Content from a pipe" | zkb -T myproject note create "Piped note" --stdin
```

## Create More Notes

Create a few more notes to build connections:

```bash
# A fleeting note (quick capture, review within days)
zkb -T myproject note create "Idea: Graph visualization" --note-type fleeting \
  -c "Would be cool to visualize note connections as a graph."

# A literature note (about a source)
zkb -T myproject note create "How to Take Smart Notes" --note-type literature \
  --source-authors "Sönke Ahrens" \
  -c "Book about the Zettelkasten method. [[^ahrens2017]]"

# A structure note (index/entry point that organizes other notes)
zkb -T myproject note create "Knowledge Management" --note-type structure \
  -c "Entry point for PKM topics.\n\n- [[what-is-zettelkasten]]\n- [[how-to-take-smart-notes]]"
```

The four note types in zkb are:

| Type | Purpose |
|------|---------|
| **permanent** | Core knowledge, well-developed ideas |
| **fleeting** | Quick captures, to be reviewed and promoted or discarded |
| **literature** | Notes about external sources (books, papers, articles) |
| **structure** | Index notes that organize and link other notes |

## List and View Notes

```bash
# List all notes
zkb -T myproject note list

# View a specific note
zkb -T myproject note show what-is-zettelkasten
```

## Search Your Notes

```bash
# Full-text search
zkb -T myproject search "zettelkasten"

# Multi-hop context retrieval (follows links for richer results)
zkb -T myproject retrieve "knowledge management"
```

## Check Knowledge Base Health

The health command scores your knowledge base on linking density, orphan notes, stale fleeting notes, and atomicity:

```bash
zkb -T myproject health
```

```
Health Score: 72/100

Issues:
  - 1 fleeting note older than 3 days (promote or discard)
  - 1 orphan note with no links
  - 0 notes exceed 300-word atomicity limit

Suggestions:
  - Review fleeting notes and promote to permanent
  - Link orphan notes to related topics
```

## Run Synthesis

Discover gaps and opportunities in your knowledge base:

```bash
# Full synthesis agenda (great for AI agents)
zkb -T myproject synthesize agenda

# Find notes that share tags but are not linked
zkb -T myproject synthesize gaps

# Find dangling references (ideas to explore)
zkb -T myproject synthesize explore
```

## Attach Files

zkb stores attachments in a compact pack file (no loose files on disk):

```bash
# Upload an attachment
zkb -T myproject attach upload paper.pdf

# Link it to a note
zkb -T myproject attach link <attachment-id> <note-id>

# List attachments
zkb -T myproject attach list
```

## Work with Tags

Add tags in your note content using `#tag` syntax, or via the CLI:

```bash
# Add tags when creating a note
zkb -T myproject note create "My Tagged Note" -t productivity -t writing \
  -c "This note is about productivity and writing."

# List all tags
zkb -T myproject tag list

# Find notes with a tag
zkb -T myproject tag notes productivity
```

## Start the MCP Server

zkb includes a Model Context Protocol (MCP) server for AI agent integration. This lets tools like Claude Desktop interact with your knowledge base directly:

```json
{
  "mcpServers": {
    "zkb": {
      "command": "zkb",
      "args": ["mcp", "-T", "myproject"]
    }
  }
}
```

Or run it manually:

```bash
zkb -T myproject mcp
```

The MCP server exposes note creation, search, retrieval, health, and synthesis as tools that AI agents can call.

## Start the REST Server

For a REST API interface:

```bash
zkb -T myproject serve
# Server running at http://localhost:3847
```

Try it:

```bash
curl http://localhost:3847/api/notes | jq
```

## Use Environment Variables

Instead of passing `-T myproject` on every command, set the tenant via an environment variable:

```bash
export ZKB_TENANT=myproject

# Now all commands use "myproject" automatically
zkb note list
zkb health
zkb search "zettelkasten"
```

## Next Steps

- Read about [Note Types](../concepts/notes.md) to understand the Zettelkasten structure
- Learn the [Linking Syntax](../concepts/links.md) for connecting notes
- Explore the full [CLI Reference](../cli/index.md)
- Try the [Zettelkasten Tutorial](../tutorials/zettelkasten.md) for a complete workflow
