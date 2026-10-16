# Note Types

zkb implements four note types following strict Zettelkasten methodology (Ahrens 2017, Kadavy 2021). Each type serves a specific purpose in building your knowledge base.

## Permanent Notes

**Type identifier:** `permanent` (default)

Permanent notes are the core of your knowledge base. They contain refined, evergreen ideas that you have processed and written in your own words. Each permanent note captures exactly one atomic idea.

**Characteristics:**

- One idea per note (atomicity principle)
- Written in your own words
- Self-contained and context-independent
- Heavily linked to other notes
- Timeless -- should remain relevant indefinitely

**Example:**

```bash
zkb note create -T research --title "Atomic Notes Principle" --type permanent
```

```markdown
# Atomic Notes Principle

Each note should capture exactly one idea. This constraint forces clarity
and makes notes more reusable as building blocks for larger works.

When a note tries to cover multiple ideas, split it. Better to have many
small, focused notes than few large, unfocused ones.

Related: [[evergreen-notes]] | [[note-linking]]
```

!!! warning "Quality gate"
    When you create a permanent note, zkb checks for quality issues and emits warnings:

    - **No outgoing links** -- permanent notes should connect to related ideas
    - **Too long** -- notes exceeding 300 words trigger an atomicity warning
    - **Orphan** -- no links in either direction means the note is disconnected from the graph

## Fleeting Notes

**Type identifier:** `fleeting`

Fleeting notes are quick captures -- temporary thoughts, ideas, or observations that need processing later. They serve as an inbox for your knowledge base.

**Characteristics:**

- Captured quickly, minimal formatting
- Temporary -- should be processed or deleted
- Raw thoughts, not refined
- Inbox for your knowledge base

**Example:**

```bash
zkb note create -T research --title "Idea: Graph clustering" --type fleeting \
  --content "What if we could auto-detect topic clusters in the note graph?"
```

!!! tip "Process regularly"
    Review fleeting notes regularly. Promote valuable ideas to literature or permanent notes, discard the rest. Fleeting notes older than 3 days trigger a staleness warning.

## Literature Notes

**Type identifier:** `literature`

Literature notes capture your understanding of external sources -- books, papers, articles, videos. They are paraphrased in your own words and always reference their source.

**Characteristics:**

- Tied to a specific source
- Written in your own words (not direct quotes)
- Capture the ideas that matter to you
- Include source URL and/or authors via `--source-url` and `--source-authors`
- Use citation links `[[^slug]]` to reference the source

**Example:**

```bash
zkb note create -T research --title "How to Take Smart Notes - Key Ideas" \
  --type literature \
  --source-url "https://example.com/ahrens2017" \
  --source-authors "Sonke Ahrens"
```

```markdown
# How to Take Smart Notes - Key Ideas

Source: [[^ahrens2017]]

Ahrens argues that the Zettelkasten is not just a note-taking system but
a thinking tool. The act of writing notes forces you to understand and
engage with ideas.

Key insight: Writing is not the output of thinking, it is the medium of
thinking itself.

See also: [[writing-as-thinking]] | [[zettelkasten-workflow]]
```

!!! warning "Quality gate"
    Literature notes without a source URL or source authors trigger a `LiteratureWithoutSource` warning.

## Structure Notes

**Type identifier:** `structure`

Structure notes (also called index notes or Maps of Content) are meta-notes that organize clusters of permanent notes. They provide entry points and navigation paths through topic areas.

**Characteristics:**

- Mostly links to other notes
- Provide structure and navigation to topic areas
- Entry points for browsing the knowledge base
- Create `structure` link types to organized content
- Can have multiple levels of hierarchy

**Example:**

```bash
zkb note create -T research --title "Knowledge Management" --type structure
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

## Promotion Workflow

Notes follow a natural maturation path. zkb supports promoting notes from lower-fidelity types to higher-fidelity types:

```
fleeting --> literature --> permanent
fleeting --> permanent
```

The allowed promotions are:

| From | To | Use case |
|------|-----|----------|
| `fleeting` | `literature` | Raw idea turns into source-backed notes |
| `fleeting` | `permanent` | Raw idea refined into an atomic insight |
| `literature` | `permanent` | Source notes distilled into your own ideas |

Promote a note:

```bash
zkb note promote -T research my-fleeting-note --to permanent
```

Promotion records are tracked: the new note stores a `promoted_from` reference to the original note ID and a `promoted_at` timestamp. A full audit trail is kept in the `promotion_history` table.

!!! note "Structure notes cannot be promoted"
    Structure notes serve an organizational role and are not part of the promotion pipeline.

## Folgezettel Addressing

zkb supports Luhmann-style Folgezettel IDs for organizing thought threads. These are branching addresses that encode the position of a note within a line of reasoning.

**Format:** Alternating numbers and lowercase letters.

| Folgezettel ID | Depth | Meaning |
|----------------|-------|---------|
| `1` | 1 | First top-level thread |
| `1a` | 2 | First branch from note 1 |
| `1a1` | 3 | Continuation of branch 1a |
| `1a1b` | 4 | Second branch from 1a1 |
| `2` | 1 | Second top-level thread |

Assign a Folgezettel ID when creating a note:

```bash
zkb note create -T research --title "My Idea" --type permanent --folgezettel 1a1
```

Folgezettel IDs are unique across the tenant. A `continuation` link type connects notes in a Folgezettel sequence, forming thought threads that can be traversed in order.

## Choosing the Right Type

| Scenario | Recommended Type |
|----------|-----------------|
| Quick idea capture | `fleeting` |
| Processing a book or paper | `literature` |
| Refined, standalone insight | `permanent` |
| Organizing a topic area | `structure` |

## Note Type in Commands

Specify note type when creating:

```bash
zkb note create -T myknowledge --title "My Note" --type permanent
```

Filter by type when listing:

```bash
zkb note list -T myknowledge --type fleeting
```

The `--tenant` (or `-T`) flag selects which knowledge base to operate on. See [Storage](storage.md) for how tenants are managed.
