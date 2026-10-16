# MCP Server

zkb provides an MCP (Model Context Protocol) server for direct AI agent integration. The server uses stdio transport, making it compatible with Claude Desktop and other MCP-aware AI tools.

## Starting the MCP Server

```bash
# Start MCP server (stdio transport)
zkb mcp

# With custom root directory
zkb mcp --root /custom/path
```

The server communicates via stdin/stdout using the MCP protocol. It is not meant to be run interactively -- it is launched by an AI agent host (like Claude Desktop).

## Available MCP Tools

The MCP server exposes these tools to AI agents:

### Tenant Management

| Tool | Description |
|------|-------------|
| `list_tenants` | List all tenants (knowledge bases) with metadata |
| `create_tenant` | Create a new tenant (knowledge base) |

### Note Operations

| Tool | Description | Key Parameters |
|------|-------------|----------------|
| `create_note` | Create a new note | tenant, title, content, note_type, tags, source_url, source_authors |
| `get_note` | Get a note with full content, tags, and links | tenant, note (slug or ID) |
| `update_note` | Update title, content, or tags | tenant, note, title, content, add_tags, remove_tags |
| `delete_note` | Delete a note by slug or ID | tenant, note |
| `list_notes` | List notes with optional filtering | tenant, note_type, tag, limit |
| `backlinks` | Show notes that link to a specific note | tenant, note |

### Search and Retrieval

| Tool | Description | Key Parameters |
|------|-------------|----------------|
| `search` | Full-text search across notes | tenant, query, limit |
| `retrieve_context` | Multi-hop context retrieval (search + link expansion) | tenant, query, max_notes |

### Analysis and Synthesis

| Tool | Description | Key Parameters |
|------|-------------|----------------|
| `health` | Knowledge base health report (score 0-100) | tenant |
| `synthesize_agenda` | Full synthesis agenda (gaps, transitive, stale, explore) | tenant |
| `synthesize_gaps` | Find notes sharing tags but not linked | tenant, min_tags |
| `synthesize_walk` | Random walk for serendipitous discovery | tenant, start, steps |
| `metrics_compute` | Compute graph metrics (PageRank, degree) | tenant |

### Note Lifecycle

| Tool | Description | Key Parameters |
|------|-------------|----------------|
| `promote` | Promote a note to a higher type | tenant, note, to_type, context |

## Claude Desktop Configuration

Add zkb to your Claude Desktop `claude_desktop_config.json`:

### macOS

Edit `~/Library/Application Support/Claude/claude_desktop_config.json`:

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

### Linux

Edit `~/.config/Claude/claude_desktop_config.json`:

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

### With Custom Root

```json
{
  "mcpServers": {
    "zkb": {
      "command": "zkb",
      "args": ["mcp", "--root", "/custom/path/to/zkb"]
    }
  }
}
```

### With Full Path to Binary

If `zkb` is not in your PATH:

```json
{
  "mcpServers": {
    "zkb": {
      "command": "/home/user/.cargo/bin/zkb",
      "args": ["mcp"]
    }
  }
}
```

## How It Works

1. Claude Desktop launches `zkb mcp` as a subprocess
2. The MCP server communicates via JSON-RPC over stdin/stdout
3. Claude sees the available tools and can call them directly
4. Each tool call specifies a `tenant` parameter to select the knowledge base
5. Results are returned as JSON

## Example Agent Interaction

A typical agent session might look like:

1. **Agent calls** `list_tenants()` -- discovers available knowledge bases
2. **Agent calls** `search(tenant="research", query="machine learning")` -- finds relevant notes
3. **Agent calls** `retrieve_context(tenant="research", query="transformer attention")` -- gets deep context with linked notes
4. **Agent calls** `create_note(tenant="research", title="New Insight", content="...", note_type="permanent")` -- creates a new note
5. **Agent calls** `health(tenant="research")` -- checks knowledge base quality

## Server Instructions

The MCP server provides these instructions to the agent:

> Zettelkasten Knowledge Base. Use list_tenants() to see available knowledge bases, then use tenant name in all other tools. Create notes with create_note(), search with search() or retrieve_context(), check quality with health().

## Comparison: MCP vs REST API

| Feature | MCP Server | REST API |
|---------|-----------|----------|
| Transport | stdio (JSON-RPC) | HTTP |
| Client | AI agents (Claude Desktop) | Any HTTP client |
| Auth | Process-level (launched by host) | None (localhost only) |
| Tenant | Per-call parameter | Per-server instance |
| Use case | AI-assisted knowledge management | Web apps, scripts, integrations |

For programmatic access from scripts, use the REST API (`zkb -T my-kb serve`). For AI agent integration, use MCP (`zkb mcp`).
