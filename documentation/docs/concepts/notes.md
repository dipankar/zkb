# Note Types

zkb implements six note types following the Zettelkasten methodology. Each type serves a specific purpose in building your knowledge base.

## Permanent Notes

**Type identifier:** `permanent`

Permanent notes are the core of your knowledge base. They contain refined, evergreen ideas that you've processed and written in your own words.

**Characteristics:**

- One idea per note
- Written in your own words
- Self-contained and context-independent
- Heavily linked to other notes
- Timeless - should remain relevant

**Example:**

```bash
zkb note create --title "Atomic Notes Principle" --type permanent
```

```markdown
# Atomic Notes Principle

Each note should capture exactly one idea. This constraint forces clarity
and makes notes more reusable as building blocks for larger works.

When a note tries to cover multiple ideas, split it. Better to have many
small, focused notes than few large, unfocused ones.

Related: [[evergreen-notes]] | [[note-linking]]
```

## Fleeting Notes

**Type identifier:** `fleeting`

Fleeting notes are quick captures - temporary thoughts, ideas, or observations that need processing later.

**Characteristics:**

- Captured quickly, minimal formatting
- Temporary - should be processed or deleted
- Raw thoughts, not refined
- Inbox for your knowledge base

**Example:**

```bash
zkb note create --title "Idea: Graph clustering" --type fleeting \
  --content "What if we could auto-detect topic clusters in the note graph?"
```

!!! tip "Process regularly"
    Review fleeting notes regularly. Convert valuable ideas to permanent notes, delete the rest.

## Literature Notes

**Type identifier:** `literature`

Literature notes capture your understanding of external sources - books, papers, articles, videos.

**Characteristics:**

- Tied to a specific source
- Written in your own words (not quotes)
- Capture the ideas that matter to you
- Link to source notes for citations

**Example:**

```bash
zkb note create --title "How to Take Smart Notes - Key Ideas" --type literature
```

```markdown
# How to Take Smart Notes - Key Ideas

Source: [[^ahrens2017]]

Ahrens argues that the Zettelkasten is not just a note-taking system but
a thinking tool. The act of writing notes forces you to understand and
engage with ideas.

Key insight: Writing is not the output of thinking, it's the medium of
thinking itself.

See also: [[writing-as-thinking]] | [[zettelkasten-workflow]]
```

## Hub Notes

**Type identifier:** `hub`

Hub notes (also called index notes or MOCs - Maps of Content) are entry points that organize and connect related notes.

**Characteristics:**

- Mostly links to other notes
- Provide structure and navigation
- Entry points to topic areas
- Can have multiple levels

**Example:**

```bash
zkb note create --title "Knowledge Management" --type hub
```

```markdown
# Knowledge Management

Entry point for personal knowledge management topics.

## Methods
- [[zettelkasten-method]]
- [[evergreen-notes]]
- [[building-a-second-brain]]

## Tools
- [[obsidian-review]]
- [[roam-research-review]]
- [[zkb-workflow]]

## Principles
- [[atomic-notes-principle]]
- [[progressive-summarization]]
- [[linking-vs-filing]]
```

## Analysis Notes

**Type identifier:** `analysis`

Analysis notes synthesize ideas from multiple sources. They're where you develop original thinking by combining and comparing concepts.

**Characteristics:**

- Draw from multiple sources
- Your own synthesis and conclusions
- May contain comparisons, critiques
- Higher-level thinking

**Example:**

```bash
zkb note create --title "Comparing PKM Methods" --type analysis
```

```markdown
# Comparing PKM Methods

Both Zettelkasten [[^luhmann1981]] and Building a Second Brain [[^forte2022]]
emphasize capture and connection, but differ in key ways:

| Aspect | Zettelkasten | BASB |
|--------|--------------|------|
| Focus | Thinking | Productivity |
| Unit | Atomic note | Project |
| Structure | Emergent | Predefined |

My synthesis: Use Zettelkasten principles for knowledge work, BASB's
project organization for actionable tasks.
```

## Source Notes

**Type identifier:** `source`

Source notes hold bibliographic and reference metadata for external sources. They're the targets of citation links.

**Characteristics:**

- Metadata about a source
- Target of `[[^slug]]` citation links
- May include URL, authors, dates
- Research workflow tracking

**Example:**

```bash
zkb note create --title "Ahrens 2017" --type source
```

```markdown
# Ahrens 2017

**Title:** How to Take Smart Notes
**Author:** Sönke Ahrens
**Year:** 2017
**Publisher:** CreateSpace

The definitive guide to the Zettelkasten method for modern knowledge workers.
```

Set source metadata:

```bash
zkb research set-source ahrens2017 \
  --authors "Sönke Ahrens" \
  --date "2017" \
  --publisher "CreateSpace"
```

## Choosing the Right Type

| Scenario | Recommended Type |
|----------|-----------------|
| Processing a book or paper | `literature` + `source` |
| Quick idea capture | `fleeting` |
| Refined, standalone insight | `permanent` |
| Organizing a topic area | `hub` |
| Comparing multiple sources | `analysis` |
| Storing citation metadata | `source` |

## Note Type in Commands

Specify note type when creating:

```bash
zkb note create --title "My Note" --type permanent
```

Filter by type when listing:

```bash
zkb note list --type fleeting
```
