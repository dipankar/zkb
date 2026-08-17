---
name: zkb
description: Zettelkasten Knowledge Base CLI for creating, linking, searching, and managing interconnected notes. Use when working with zkb vaults, creating notes, searching knowledge bases, managing research workflows, tracking citations, exploring note graphs, or interacting with the zkb REST API. Supports note types (permanent, fleeting, literature, hub, analysis, source), wiki-style linking, full-text search, templates, attachments, and research status tracking.
version: 1.0.0
tags: [zettelkasten, notes, knowledge-base, research, cli]
---

# zkb - Zettelkasten Knowledge Base CLI

zkb is a fast, offline-first CLI for building interconnected personal knowledge bases using the Zettelkasten methodology. It stores notes in a vault with SQLite metadata and content-addressed storage.

## Quick Start

```bash
# Initialize a new vault
zkb init my-knowledge-base
cd my-knowledge-base

# Create notes
zkb note create "My First Note" --type permanent
zkb note create "Quick Thought" --type fleeting --tag idea

# Search and explore
zkb search "keyword"
zkb backlinks my-note-slug
zkb graph neighbors my-note-slug
```

## Core Concepts

### Note Types
- **permanent**: Core atomic ideas and insights
- **fleeting**: Quick captures to process later
- **literature**: Notes from external sources
- **hub**: Index/Map of Content (MOC) notes
- **analysis**: Structured thesis-evidence-conclusion
- **source**: Primary source materials

### Linking
Use wiki-style links in note content:
- `[[target-slug]]` - Link to note
- `[[target-slug|Display Text]]` - Link with custom text
- `[[^source-slug]]` - Citation reference

### Vault Structure
```
my-vault/
├── .zkb/
│   ├── zkb.db           # SQLite metadata
│   ├── config.toml      # Vault configuration
│   └── cas/             # Content-addressed storage
└── notes/               # Readable .md files (optional)
```

## Command Overview

| Command | Purpose |
|---------|---------|
| `note` | Create, edit, delete, list notes |
| `search` | Full-text search |
| `backlinks` | Find notes linking to a note |
| `graph` | Explore note connections |
| `tag` | Manage tags |
| `template` | Create/apply templates |
| `daily` | Daily notes |
| `attach` | File attachments |
| `research` | Research workflow tracking |
| `serve` | Start REST API server |

## Global Options

```bash
--vault <PATH>    # Path to vault (or ZKB_VAULT env var)
--output json     # JSON output for scripting
--verbose         # Debug logging
```

## Detailed References

For comprehensive documentation on each feature area:

- `references/note-operations.md` - Creating, editing, searching, linking notes
- `references/research-workflow.md` - Research status tracking and citations
- `references/graph-operations.md` - Exploring note connections and paths
- `references/daily-notes.md` - Daily note workflow
- `references/templates.md` - Note template creation and usage
- `references/attachments.md` - File attachment management
- `references/api-server.md` - REST API endpoints and usage

## Common Workflows

### Creating a New Note
```bash
zkb note create "Note Title" --type permanent --tag topic
```

### Finding Related Notes
```bash
zkb backlinks my-note        # What links TO this note
zkb graph neighbors my-note  # All connected notes
```

### Research Workflow
```bash
zkb research status paper-title reading    # Mark as reading
zkb research citations my-analysis         # Show what it cites
```

### Using Templates
```bash
zkb template apply meeting-notes "Project Sync" --var "date=2026-02-21"
```
