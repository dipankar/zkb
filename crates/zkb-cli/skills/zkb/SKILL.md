---
name: zkb
description: Multi-tenant Zettelkasten Knowledge Base CLI. Use when creating/linking/searching notes, running synthesis queries, checking knowledge health, managing tenants, promoting notes, computing metrics, attaching files, or interacting via MCP server. Supports 4 note types (permanent, fleeting, literature, structure), typed links, Folgezettel addressing, multi-hop retrieval, and S3 backup.
version: 2.0.0
tags: [zettelkasten, notes, knowledge-base, cli, multi-tenant, mcp]
---

# zkb - Multi-Tenant Zettelkasten Knowledge Base CLI

zkb is a fast, offline-first CLI for building interconnected knowledge bases. It uses SQLite storage per tenant and pack files for attachments. Every data command requires a tenant via `-T <tenant>`.

## Quick Start

```bash
# Create a tenant
zkb tenant create research

# Create notes
zkb -T research note create "Atomic Idea" --type permanent --tag cognition
zkb -T research note create "Quick thought" --type fleeting
zkb -T research note create "Paper Summary" --type literature --parent atomic-idea

# Check knowledge health
zkb -T research health
```

## Core Concepts

### Note Types (4 only)

| Type | Purpose |
|------|---------|
| **permanent** | Core atomic ideas and insights (highest quality) |
| **fleeting** | Quick captures to triage later |
| **literature** | Notes from external sources |
| **structure** | Index / Map-of-Content notes that organize others |

### Link Types (4 only)

| Type | Purpose |
|------|---------|
| **reference** | General connection (default) |
| **citation** | Cites a source or literature note |
| **continuation** | Extends a line of thought |
| **structure** | Structural/organizational link |

### Promotion Workflow

Notes move up in quality: **fleeting** -> **literature** -> **permanent**. Promote with:

```bash
zkb -T <tenant> promote <slug> --to permanent
```

### Folgezettel Addressing

Use `--parent <slug>` when creating a note to place it as a child in the Folgezettel tree.

## Command Reference

| Command | Example | Purpose |
|---------|---------|---------|
| `tenant create` | `zkb tenant create lab` | Create a new tenant |
| `note create` | `zkb -T t note create "Title" --type permanent` | Create a note |
| `note edit` | `zkb -T t note edit <slug>` | Edit a note |
| `note delete` | `zkb -T t note delete <slug>` | Delete a note |
| `note list` | `zkb -T t note list` | List notes |
| `note show` | `zkb -T t note show <slug>` | Show note content |
| `link` | `zkb -T t link <from> <to> --type citation` | Create a link |
| `search` | `zkb -T t search "query"` | Full-text search |
| `retrieve` | `zkb -T t retrieve "query"` | Multi-hop retrieval |
| `health` | `zkb -T t health` | Quality health score (0-100) |
| `synthesize` | `zkb -T t synthesize agenda` | Synthesis engine |
| `promote` | `zkb -T t promote <slug> --to permanent` | Promote note type |
| `metrics compute` | `zkb -T t metrics compute` | Compute graph metrics |
| `attach upload` | `zkb -T t attach upload <slug> <file>` | Upload attachment |
| `attach download` | `zkb -T t attach download <slug> <name>` | Download attachment |
| `attach list` | `zkb -T t attach list <slug>` | List attachments |
| `backup create` | `zkb -T t backup create` | S3 backup |
| `backup restore` | `zkb -T t backup restore <id>` | Restore from S3 |
| `backup list` | `zkb -T t backup list` | List backups |
| `mcp` | `zkb mcp` | Start MCP server |

### Synthesize Sub-commands

`zkb -T <tenant> synthesize <mode>` where mode is one of:

- **agenda** - Generate an action agenda from notes
- **gaps** - Find knowledge gaps
- **transitive** - Discover transitive connections
- **walk** - Random walk exploration
- **tags** - Tag-based synthesis
- **explore** - Open-ended exploration

## MCP Server

Start the MCP server (stdio transport, 18 tools):

```bash
zkb mcp
```

Configure in your MCP client (e.g. Claude Desktop `claude_desktop_config.json`):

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

## Global Options

```bash
-T <tenant>       # Tenant name (required for all data commands)
--output json     # JSON output for scripting
--verbose         # Debug logging
```

## Detailed References

See `references/` directory for comprehensive documentation on each feature area.
