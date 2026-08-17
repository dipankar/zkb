# Quick Start

Get up and running with zkb in 5 minutes.

## Initialize Your Vault

A **vault** is a directory that contains your knowledge base. Create one:

```bash
zkb init my-knowledge-base
cd my-knowledge-base
```

This creates:

```
my-knowledge-base/
├── .zkb/
│   ├── zkb.db       # SQLite database
│   └── cas/         # Content-addressed storage
└── notes/           # Your markdown notes
```

## Create Your First Note

Create a permanent note (your core knowledge):

```bash
zkb note create --title "What is Zettelkasten" --type permanent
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

## Create More Notes

Create a few more notes to link together:

```bash
# A fleeting note (quick capture)
zkb note create --title "Idea: Graph visualization" --type fleeting \
  --content "Would be cool to visualize note connections as a graph."

# A literature note (about a source)
zkb note create --title "How to Take Smart Notes" --type literature \
  --content "Book by Sönke Ahrens about the Zettelkasten method. [[^ahrens2017]]"

# A hub note (index/entry point)
zkb note create --title "Knowledge Management" --type hub \
  --content "Entry point for PKM topics.\n\n- [[what-is-zettelkasten]]\n- [[how-to-take-smart-notes]]"
```

## List and View Notes

```bash
# List all notes
zkb note list

# View a specific note
zkb note show what-is-zettelkasten
```

## Search Your Notes

```bash
# Full-text search
zkb search "zettelkasten"

# Search titles only
zkb search --title-only "knowledge"
```

## Explore Connections

```bash
# Find backlinks (notes that link to this one)
zkb backlinks what-is-zettelkasten

# Find neighbors in the graph
zkb graph neighbors what-is-zettelkasten

# Find orphaned notes (no links in or out)
zkb graph orphans
```

## Work with Tags

Add tags in your note content using `#tag` syntax:

```markdown
This note is about #productivity and #writing.
```

Then explore:

```bash
# List all tags
zkb tag list

# Find notes with a tag
zkb tag notes productivity
```

## Start the Web Server

For a REST API interface:

```bash
zkb serve
# Server running at http://localhost:3847
```

Try it:

```bash
curl http://localhost:3847/api/notes | jq
```

## Next Steps

- Read about [Note Types](../concepts/notes.md) to understand the Zettelkasten structure
- Learn the [Linking Syntax](../concepts/links.md) for connecting notes
- Explore the full [CLI Reference](../cli/index.md)
- Try the [Zettelkasten Tutorial](../tutorials/zettelkasten.md) for a complete workflow
