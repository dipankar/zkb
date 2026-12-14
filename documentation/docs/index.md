# zkb Documentation

Welcome to **zkb** - a strict Zettelkasten CLI designed for AI agents. Knowledge bases are stored locally in SQLite, each tenant is isolated, and an MCP server is built in.

## What is zkb?

zkb (Zettelkasten Knowledge Base) is a command-line tool designed for researchers, writers, and knowledge workers who want to build a personal knowledge management system. It implements the proven Zettelkasten method, which emphasizes:

- **Atomic notes** - Each note captures a single idea
- **Linking** - Notes are connected through explicit links
- **Emergence** - Knowledge structures emerge from connections over time

## Key Features

### Multi-Tenant Knowledge Bases

zkb supports multiple isolated knowledge bases (tenants) from a single installation. Each tenant has its own notes, links, tags, and configuration:

```bash
zkb tenant create work-notes --description "Work knowledge base"
zkb tenant create research --description "Academic research"
zkb -T work-notes note create "My First Idea" --note-type permanent
```

### Note Types

zkb supports 4 note types following Zettelkasten principles:

| Type | Purpose |
|------|---------|
| **Permanent** | Core knowledge notes - refined, evergreen ideas |
| **Fleeting** | Quick captures - temporary thoughts to process later |
| **Literature** | Notes about sources - books, papers, articles (with source metadata) |
| **Structure** | Index notes - entry points to topic clusters (Maps of Content) |

### Promotion Workflow

Notes progress through a deliberate workflow. Capture quickly as fleeting, then promote when ready:

```bash
# Capture a quick idea
zkb -T my-kb note create "Quick thought" --note-type fleeting -c "..."

# Later, promote to permanent
zkb -T my-kb promote quick-thought --to permanent --context "Refined into core insight"

# Or discard if not worth keeping
zkb -T my-kb promote stale-idea --discard
```

### Linking System

Connect notes using wiki-style syntax:

```markdown
This idea relates to [[other-note]] and builds on [[another-note|a previous concept]].

For academic sources, use citation links: [[^smith2024]] discusses this topic.
```

### Health Checks

Monitor your knowledge base quality with a health score (0-100):

```bash
zkb -T my-kb health
```

The health report identifies orphan notes, broken links, stale fleeting notes, and other issues that need attention.

### Synthesis and Discovery

Discover hidden connections and gaps in your knowledge:

```bash
# Find notes sharing tags but not linked
zkb -T my-kb synthesize gaps

# Full synthesis agenda
zkb -T my-kb synthesize agenda

# Random walk for serendipitous discovery
zkb -T my-kb synthesize walk
```

### Research Workflow

Track reading and processing status for literature:

```
unread → reading → processed → verified
```

### Full-Text Search

SQLite FTS5-powered search across all notes with relevance ranking.

### Graph Analysis

Explore your knowledge graph:

- Find neighbors of any note
- Discover paths between ideas
- Identify orphaned notes
- Detect broken links
- Compute PageRank and centrality metrics

### MCP Server

zkb includes a built-in [Model Context Protocol](https://modelcontextprotocol.io/) server for AI assistant integration. Connect Claude Desktop, Claude Code, or any MCP-compatible client to interact with your knowledge base conversationally:

```bash
zkb mcp
```

### REST API

Build integrations with the built-in HTTP server.

### Backup and Restore

Back up your knowledge bases to S3-compatible storage:

```bash
zkb -T my-kb backup create --s3-bucket my-backups
zkb -T my-kb backup restore --s3-bucket my-backups
```

## Quick Start

```bash
# Create a tenant (knowledge base)
zkb tenant create my-kb --description "My knowledge base"

# Create your first note
zkb -T my-kb note create "My First Idea" --note-type permanent

# Start exploring
zkb -T my-kb note list
zkb -T my-kb search "idea"
zkb -T my-kb graph neighbors my-first-idea

# Check health
zkb -T my-kb health
```

## Getting Help

- [Installation Guide](getting-started/installation.md) - How to install zkb
- [Quick Start Tutorial](getting-started/quickstart.md) - Get up and running in 5 minutes
- [CLI Reference](cli/index.md) - Complete command documentation
- [MCP Server](cli/mcp.md) - AI assistant integration
- [API Reference](api/index.md) - HTTP API documentation

## Philosophy

zkb is built on these principles:

1. **Offline-first** - Your data lives locally, no cloud required
2. **Plain text friendly** - Notes are Markdown, easily portable
3. **Scriptable** - JSON output mode for automation
4. **Fast** - SQLite + BLAKE3 for performance
5. **Simple** - Do one thing well: manage a knowledge base
6. **Multi-tenant** - Separate knowledge bases for separate concerns
