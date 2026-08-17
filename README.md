# zkb

![Rust](https://img.shields.io/badge/rust-1.85+-orange.svg)
![License](https://img.shields.io/badge/license-MIT%2FApache--2.0-blue.svg)
![Build](https://img.shields.io/badge/build-passing-brightgreen.svg)

> A fast, offline-first CLI for building interconnected knowledge bases using Zettelkasten methodology

## Features

- **6 Note Types** - Permanent, Fleeting, Literature, Hub, Analysis, and Source notes following Zettelkasten principles
- **Wiki-Style Linking** - Connect notes with `[[slug]]` or `[[slug|display text]]` syntax
- **Citation References** - Track sources with `[[^source]]` citation links
- **Full-Text Search** - SQLite FTS5-powered search across all notes
- **Research Workflow** - Track reading status: unread → reading → processed → verified
- **Content-Addressed Storage** - BLAKE3 hashing ensures data integrity and deduplication
- **Graph Analysis** - Find neighbors, paths, orphans, and broken links
- **REST API Server** - HTTP API for building integrations and UIs
- **JSON Output** - Scriptable output format for all commands
- **Templates** - Create reusable note templates with variable substitution
- **Attachments** - Store and link files to notes
- **Daily Notes** - Quick daily journal entries

## Quick Start

```bash
# Initialize a new vault
zkb init my-knowledge-base
cd my-knowledge-base

# Create your first note
zkb note create --title "My First Note" --type permanent

# Create a note with content
zkb note create --title "Zettelkasten Method" --type permanent \
  --content "The Zettelkasten is a personal tool for thinking and writing."

# Link notes together using [[wiki-links]] in content
zkb note create --title "Note Taking" --type permanent \
  --content "See [[zettelkasten-method]] for the methodology."

# Search your notes
zkb search "zettelkasten"

# View backlinks to a note
zkb backlinks zettelkasten-method

# Start the web server
zkb serve
```

## Installation

### Quick Install

Requires Rust 1.85 or later.

```bash
git clone https://github.com/user/zkb.git
cd zkb
./install.sh
```

### Manual Build

```bash
git clone https://github.com/user/zkb.git
cd zkb
cargo build --release

# Binary will be at target/release/zkb
# Optionally install to PATH:
cargo install --path crates/zkb-cli
```

### Install Script Options

```bash
./install.sh --help           # Show help
./install.sh --debug          # Build in debug mode (faster)
./install.sh --install-dir ~/bin  # Custom install location
```

## Basic Usage

### Note Management

```bash
# Create notes of different types
zkb note create --title "Quick thought" --type fleeting
zkb note create --title "Book Notes" --type literature
zkb note create --title "Topic Index" --type hub

# List all notes
zkb note list

# Show a specific note
zkb note show my-note-slug

# Edit a note (opens $EDITOR)
zkb note edit my-note-slug

# Delete a note
zkb note delete my-note-slug
```

### Search and Discovery

```bash
# Full-text search
zkb search "query terms"

# Search titles only
zkb search --title-only "query"

# Search by tag
zkb search --tag important "query"

# Find backlinks to a note
zkb backlinks my-note-slug --with-context
```

### Graph Operations

```bash
# Find neighboring notes
zkb graph neighbors my-note-slug --depth 2

# Find path between notes
zkb graph path source-note target-note

# Find orphaned notes
zkb graph orphans

# Find broken links
zkb graph broken-links

# Export graph as JSON
zkb graph export --format json
```

### Tags

```bash
# List all tags
zkb tag list

# Find notes with a tag
zkb tag notes important

# Rename a tag
zkb tag rename old-name new-name
```

### Templates

```bash
# List templates
zkb template list

# Create a template
zkb template create meeting-notes

# Apply a template
zkb template apply meeting-notes --var "date=2024-01-15" --var "attendees=Alice, Bob"
```

### Research Workflow

```bash
# Set research status
zkb research status my-source-note reading

# View pipeline statistics
zkb research pipeline

# List notes by status
zkb research list --status unread

# Track citations
zkb research citations my-note-slug
zkb research citing my-source-slug
```

### Attachments

```bash
# Upload a file
zkb attach upload paper.pdf

# Link attachment to a note
zkb attach link <attachment-id> my-note-slug

# Download an attachment
zkb attach download <attachment-id> --output ./downloads/
```

### Web Server

```bash
# Start server on default port 3847
zkb serve

# Custom port and binding
zkb serve --port 8080 --bind 0.0.0.0

# Enable CORS for web clients
zkb serve --cors
```

### Output Formats

```bash
# JSON output for scripting
zkb --output json note list

# Default human-readable output
zkb note list
```

## Documentation

Full documentation is available in the `documentation/` directory:

```bash
cd documentation
pip install mkdocs-material
mkdocs serve
# Visit http://localhost:8000
```

Or view the documentation online at [docs site URL].

## Architecture

zkb is built as a modular Rust workspace:

```
crates/
├── zkb-core      # Note types, parsing, linking
├── zkb-storage   # Vault, SQLite database, CAS
├── zkb-ops       # Operations (create, update, search)
├── zkb-api       # API types and request/response models
├── zkb-server    # Axum HTTP server
└── zkb-cli       # Command-line interface
```

**Key Technologies:**
- **SQLite** with FTS5 for full-text search
- **BLAKE3** for content-addressed storage
- **Axum** for the HTTP server
- **Clap** for CLI argument parsing

## License

Licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.
