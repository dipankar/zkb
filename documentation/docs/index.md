# zkb Documentation

Welcome to **zkb** - a fast, offline-first CLI for building interconnected knowledge bases using the Zettelkasten methodology.

## What is zkb?

zkb (Zettelkasten Knowledge Base) is a command-line tool designed for researchers, writers, and knowledge workers who want to build a personal knowledge management system. It implements the proven Zettelkasten method, which emphasizes:

- **Atomic notes** - Each note captures a single idea
- **Linking** - Notes are connected through explicit links
- **Emergence** - Knowledge structures emerge from connections over time

## Key Features

### Note Types

zkb supports 6 note types following Zettelkasten principles:

| Type | Purpose |
|------|---------|
| **Permanent** | Core knowledge notes - refined, evergreen ideas |
| **Fleeting** | Quick captures - temporary thoughts to process later |
| **Literature** | Notes about sources - books, papers, articles |
| **Hub** | Index notes - entry points to topic clusters |
| **Analysis** | Synthesis notes - combining ideas from multiple sources |
| **Source** | Reference metadata - citations and bibliographic data |

### Linking System

Connect notes using wiki-style syntax:

```markdown
This idea relates to [[other-note]] and builds on [[another-note|a previous concept]].

For academic sources, use citation links: [[^smith2024]] discusses this topic.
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

### REST API

Build integrations with the built-in HTTP server.

## Quick Start

```bash
# Initialize a new vault
zkb init my-knowledge-base
cd my-knowledge-base

# Create your first note
zkb note create --title "My First Idea" --type permanent

# Start exploring
zkb note list
zkb search "idea"
zkb graph neighbors my-first-idea
```

## Getting Help

- [Installation Guide](getting-started/installation.md) - How to install zkb
- [Quick Start Tutorial](getting-started/quickstart.md) - Get up and running in 5 minutes
- [CLI Reference](cli/index.md) - Complete command documentation
- [API Reference](api/index.md) - HTTP API documentation

## Philosophy

zkb is built on these principles:

1. **Offline-first** - Your data lives locally, no cloud required
2. **Plain text friendly** - Notes are Markdown, easily portable
3. **Scriptable** - JSON output mode for automation
4. **Fast** - SQLite + BLAKE3 for performance
5. **Simple** - Do one thing well: manage a knowledge base
