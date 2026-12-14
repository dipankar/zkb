# MCP Server

zkb includes a built-in [Model Context Protocol](https://modelcontextprotocol.io/) (MCP) server that allows AI assistants to interact with your knowledge base directly.

## Synopsis

```bash
zkb mcp [OPTIONS]
```

## Options

| Option | Description | Default |
|--------|-------------|---------|
| `--root <ROOT>` | Root directory for tenant registry | `~/.zkb/` |

## Description

The MCP server exposes zkb functionality through the Model Context Protocol over stdio transport. AI assistants (such as Claude) can create notes, search, promote notes, check health, run synthesis, and more -- all without leaving the conversation.

## Available Tools

The MCP server exposes the following tools to connected AI agents:

### Tenant Management

| Tool | Description |
|------|-------------|
| `list_tenants` | List all tenants (knowledge bases) with metadata |
| `create_tenant` | Create a new tenant |

### Note Operations

| Tool | Description |
|------|-------------|
| `create_note` | Create a new note (permanent, fleeting, literature, structure) |
| `get_note` | Get a note by slug or ID with full content, tags, and links |
| `update_note` | Update a note's title, content, or tags |
| `delete_note` | Delete a note by slug or ID |
| `list_notes` | List notes with optional filtering by type and tag |

### Search & Retrieval

| Tool | Description |
|------|-------------|
| `search` | Full-text search across notes |
| `retrieve_context` | Context retrieval: full-text search, then expand one hop via links |
| `backlinks` | Show incoming links to a specific note |

### Quality & Synthesis

| Tool | Description |
|------|-------------|
| `health` | Knowledge base health report with quality score (0-100) |
| `synthesize_agenda` | Full synthesis agenda: gaps, transitive connections, stale notes |
| `synthesize_gaps` | Find notes sharing tags but not linked |
| `synthesize_walk` | Random walk through the knowledge graph |

### Promotion & Metrics

| Tool | Description |
|------|-------------|
| `promote` | Promote a note to a higher type (e.g., fleeting to permanent) |
| `metrics_compute` | Compute graph metrics (PageRank, degree centrality) |

### Git

| Tool | Description |
|------|-------------|
| `git_reconcile` | Reconcile the vault after git checkout/merge/pull (strategies: report, import, overwrite) |
| `git_status` | Git status for the vault: branch, commit, clean/dirty, drift and conflict counts |

### Results and errors

Successful tools return JSON text. A failed call (unknown tenant, note not
found, invalid `note_type`, `to_type` or `strategy`, vault locked by another
writer, ...) is returned as a tool result with `isError: true` and the body
`{"error": {"message": "..."}}`. Invalid values are rejected rather than
replaced with defaults; `git_reconcile` defaults to `import` when `strategy`
is omitted, the same as `zkb git reconcile`.

## Integration with Claude Desktop

Add zkb to your Claude Desktop MCP configuration (`claude_desktop_config.json`):

```json
{
  "mcpServers": {
    "zkb": {
      "command": "zkb",
      "args": ["mcp"]
    }
  }
}
```

## Integration with Claude Code

Add zkb to your Claude Code MCP settings (`.claude/settings.json`):

```json
{
  "mcpServers": {
    "zkb": {
      "command": "zkb",
      "args": ["mcp"]
    }
  }
}
```

## Example Session

Once connected, an AI assistant can interact with your knowledge base:

1. **List tenants** to discover available knowledge bases
2. **Search** for relevant notes
3. **Retrieve context** with one-hop link expansion for richer results
4. **Create notes** to capture new ideas
5. **Promote** fleeting notes to permanent
6. **Check health** to identify knowledge base quality issues
7. **Synthesize** to discover gaps and connection opportunities

## See Also

- [serve](server.md#serve) - HTTP REST server
- [tenant](tenant.md) - Tenant management CLI
- [health](health.md) - Health check CLI
- [synthesize](synthesize.md) - Synthesis CLI
