# Building a Zettelkasten with zkb

This tutorial walks through building a complete Zettelkasten knowledge base using zkb.

## What is Zettelkasten?

The Zettelkasten ("slip box") method was developed by German sociologist Niklas Luhmann, who used it to write over 70 books and 400 articles. The key principles are:

1. **Atomic notes** - One idea per note
2. **Linking** - Connect notes explicitly
3. **Emergence** - Structure emerges from connections
4. **Writing as thinking** - The act of writing forces understanding

## Setup

First, create a tenant (isolated knowledge base) for your Zettelkasten:

```bash
# Create a tenant for your knowledge base
zkb tenant create my-zettelkasten --description "Personal Zettelkasten"

# Verify it was created
zkb tenant list
```

All subsequent commands use the `-T` flag to target this tenant.

## Capture: Fleeting Notes

When an idea strikes, capture it immediately as a fleeting note:

```bash
zkb -T my-zettelkasten note create "Interesting thought about X" \
  --note-type fleeting \
  -c "Just read about X in article Y. Seems related to Z. Process later."
```

Fleeting notes are:

- Quick and rough
- Temporary (to be processed or discarded)
- Your inbox for ideas

**Practice:** Create 3 fleeting notes about topics you're interested in.

## Process: From Fleeting to Permanent

Regularly process your fleeting notes. For each one, ask:

1. What's the core idea?
2. How does it connect to what I already know?
3. Is it worth making permanent?

Use the **promote** command to convert valuable fleeting notes to permanent notes:

```bash
# Review fleeting notes
zkb -T my-zettelkasten note list --note-type fleeting

# Promote a fleeting note to permanent
zkb -T my-zettelkasten promote interesting-thought-about-x \
  --to permanent \
  --context "Core insight about atomic note-taking"

# Or discard notes that aren't worth keeping
zkb -T my-zettelkasten promote stale-idea --discard
```

After promoting, edit the note to refine the content:

```bash
zkb -T my-zettelkasten note edit interesting-thought-about-x
```

Make the note self-contained and add links to related notes:

```markdown
Each note should capture exactly one idea. This constraint:

- Forces clarity of thought
- Makes notes reusable as building blocks
- Enables unexpected connections

When a note covers multiple ideas, split it.

Related: [[evergreen-notes]] | [[note-taking-principles]]
```

## Connect: Building the Web

The power of Zettelkasten is in connections. Every permanent note should link to related notes:

```bash
zkb -T my-zettelkasten note create "Writing is Thinking" \
  --note-type permanent \
  -c "The act of writing forces engagement with ideas. You cannot write about
something you don't understand [[^ahrens2017]].

This supports the [[atomic-notes-principle]] - forcing one idea per note
clarifies thinking.

It also explains why [[progressive-summarization]] works - each pass
deepens understanding.

#writing #thinking #methodology"
```

**Best Practices:**

- Link forward (to existing notes)
- Link backward (update old notes to link to new ones)
- Use meaningful link text when helpful

## Organize: Structure Notes

As your Zettelkasten grows, create structure notes (Maps of Content) as entry points:

```bash
zkb -T my-zettelkasten note create "Knowledge Management" \
  --note-type structure \
  -c "# Knowledge Management

Entry point for PKM and note-taking concepts.

## Methods
- [[zettelkasten-method]]
- [[evergreen-notes]]
- [[progressive-summarization]]

## Principles
- [[atomic-notes-principle]]
- [[writing-is-thinking]]
- [[linking-over-filing]]

## Tools
- [[zkb-workflow]]
- [[obsidian-review]]

#pkm #structure"
```

Structure notes:

- Are mostly links
- Provide navigation and orientation
- Can be hierarchical (structure notes linking to other structure notes)

## Research: Literature Notes

When reading a book or paper, create literature notes:

```bash
# Create a literature note with source metadata
zkb -T my-zettelkasten note create "Smart Notes - Chapter 1" \
  --note-type literature \
  --source-url "https://example.com/ahrens2017" \
  --source-authors "Sonke Ahrens" \
  -c "# Smart Notes - Chapter 1

## Key Ideas

1. Writing is not the output of thinking, it IS thinking
2. Most note-taking systems fail because they are collector-focused
3. The Zettelkasten flips this - it is creation-focused

## My Thoughts

This resonates with [[writing-is-thinking]]. The emphasis on
externalizing thought connects to [[extended-mind-thesis]].

#literature #zettelkasten"
```

Later, promote valuable literature notes to permanent notes when you have distilled the core insight:

```bash
zkb -T my-zettelkasten promote smart-notes-chapter-1 \
  --to permanent \
  --context "Distilled insight: creation over collection"
```

## Check Your Knowledge Base Health

Periodically run a health check to identify issues:

```bash
zkb -T my-zettelkasten health
```

```
Knowledge Base Health Report
============================

Score: 72 / 100

Issues:
  - 5 orphan notes (no incoming or outgoing links)
  - 3 broken links (targets do not exist)
  - 8 fleeting notes older than 7 days (process or discard)

Suggestions:
  - Link orphan notes to related topics
  - Create missing link targets or fix references
  - Process stale fleeting notes
```

Use `--score-only` for a quick numeric check:

```bash
zkb -T my-zettelkasten health --score-only
```

## Discover: Synthesis and Exploration

Use zkb's synthesis features to discover connections you might have missed:

```bash
# Find notes that share tags but aren't linked (potential connections)
zkb -T my-zettelkasten synthesize gaps

# Find transitive connections (A->B->C but not A->C)
zkb -T my-zettelkasten synthesize transitive

# Random walk for serendipitous discovery
zkb -T my-zettelkasten synthesize walk --steps 5

# Full synthesis agenda
zkb -T my-zettelkasten synthesize agenda

# Find dangling references (ideas mentioned but not yet created)
zkb -T my-zettelkasten synthesize explore
```

## Explore Your Graph

Use zkb's graph features to navigate your knowledge base:

```bash
# Find neighbors of a note
zkb -T my-zettelkasten graph neighbors atomic-notes-principle --depth 2

# Find path between seemingly unrelated notes
zkb -T my-zettelkasten graph path writing-is-thinking extended-mind-thesis

# Find orphans (notes that need connecting)
zkb -T my-zettelkasten graph orphans

# Find broken links (notes to create)
zkb -T my-zettelkasten graph broken-links
```

## Daily Practice

### Morning

1. Process fleeting notes from yesterday
2. Review backlinks to recent notes
3. Create one new permanent note

```bash
# Review yesterday's captures
zkb -T my-zettelkasten note list --note-type fleeting

# Promote or discard each one
zkb -T my-zettelkasten promote interesting-thought --to permanent
zkb -T my-zettelkasten promote stale-note --discard

# Check backlinks
zkb -T my-zettelkasten backlinks atomic-notes-principle --with-context
```

### During the Day

Capture ideas as they come:

```bash
zkb -T my-zettelkasten note create "Quick idea" --note-type fleeting -c "..."
```

### Weekly

1. Run a health check
2. Review synthesis suggestions
3. Update structure notes

```bash
# How healthy is the knowledge base?
zkb -T my-zettelkasten health

# What connections am I missing?
zkb -T my-zettelkasten synthesize agenda

# Explore tag co-occurrences
zkb -T my-zettelkasten synthesize tags
```

## Example Structure

After a month, your Zettelkasten might look like:

```
Permanent Notes (50+)
  Concepts
    atomic-notes-principle
    writing-is-thinking
    emergence-in-complex-systems
  Insights
    connection-creativity-ideas
    memory-extended-environment
  Arguments
    why-linking-beats-tagging

Structure Notes (5-10)
  knowledge-management
  creativity
  writing

Literature Notes (20+)
  smart-notes-chapter-1
  smart-notes-chapter-2
  deep-work-key-ideas

Fleeting Notes (5-10 in inbox)
  (always processing!)
```

## Tips for Success

1. **Process daily** - Don't let fleeting notes pile up
2. **Link generously** - When in doubt, add a link
3. **Write for your future self** - Make notes self-contained
4. **Trust emergence** - Structure will develop naturally
5. **Don't over-organize** - Tags and structure notes are secondary to links
6. **Review backlinks** - They reveal unexpected connections
7. **Use health checks** - Let zkb tell you what needs attention
8. **Promote deliberately** - The fleeting-to-permanent workflow builds quality

## Common Mistakes

| Mistake | Solution |
|---------|----------|
| Notes too long | Split into atomic pieces |
| Too few links | Every note should have 2-3+ links |
| Over-categorizing | Let structure emerge from links |
| Not processing fleeting | Schedule daily processing time; use `promote --discard` |
| Collecting without thinking | Write in your own words |
| Ignoring health score | Run `zkb health` weekly |

## Next Steps

- [Research Workflow Tutorial](research-workflow.md) - Deep dive into literature processing
- [Daily Notes Tutorial](daily-notes.md) - Building a journaling habit
- [CLI Reference](../cli/index.md) - All zkb commands
