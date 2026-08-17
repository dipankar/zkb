# Building a Zettelkasten with zkb

This tutorial walks through building a complete Zettelkasten knowledge base using zkb.

## What is Zettelkasten?

The Zettelkasten ("slip box") method was developed by German sociologist Niklas Luhmann, who used it to write over 70 books and 400 articles. The key principles are:

1. **Atomic notes** - One idea per note
2. **Linking** - Connect notes explicitly
3. **Emergence** - Structure emerges from connections
4. **Writing as thinking** - The act of writing forces understanding

## Setup

First, create and initialize your vault:

```bash
zkb init my-zettelkasten
cd my-zettelkasten
```

## Capture: Fleeting Notes

When an idea strikes, capture it immediately as a fleeting note:

```bash
zkb note create --title "Interesting thought about X" --type fleeting \
  --content "Just read about X in article Y. Seems related to Z. Process later."
```

Fleeting notes are:

- Quick and rough
- Temporary (to be processed)
- Your inbox for ideas

**Practice:** Create 3 fleeting notes about topics you're interested in.

## Process: From Fleeting to Permanent

Regularly process your fleeting notes. For each one, ask:

1. What's the core idea?
2. How does it connect to what I already know?
3. Is it worth making permanent?

Convert valuable fleeting notes to permanent notes:

```bash
# First, review fleeting notes
zkb note list --note-type fleeting

# Process one into a permanent note
zkb note create --title "Atomic Notes Principle" --type permanent \
  --content "Each note should capture exactly one idea. This constraint:

- Forces clarity of thought
- Makes notes reusable as building blocks
- Enables unexpected connections

When a note covers multiple ideas, split it.

Related: [[evergreen-notes]] | [[note-taking-principles]]"
```

Then delete or archive the original fleeting note:

```bash
zkb note delete interesting-thought-about-x
```

## Connect: Building the Web

The power of Zettelkasten is in connections. Every permanent note should link to related notes:

```bash
zkb note create --title "Writing is Thinking" --type permanent \
  --content "The act of writing forces engagement with ideas. You cannot write about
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

## Organize: Hub Notes

As your Zettelkasten grows, create hub notes (Maps of Content) as entry points:

```bash
zkb note create --title "Knowledge Management" --type hub \
  --content "# Knowledge Management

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

#pkm #hub"
```

Hub notes:

- Are mostly links
- Provide navigation
- Can be hierarchical (hubs linking to hubs)

## Research: Literature Notes

When reading a book or paper, create literature notes:

```bash
# First, create the source
zkb note create --title "How to Take Smart Notes" --type source
zkb research set-source how-to-take-smart-notes \
  --authors "Sönke Ahrens" \
  --date "2017" \
  --publisher "CreateSpace"

# Then create literature notes
zkb note create --title "Smart Notes - Chapter 1" --type literature \
  --content "# Smart Notes - Chapter 1

Source: [[^how-to-take-smart-notes]]

## Key Ideas

1. Writing is not the output of thinking, it IS thinking
2. Most note-taking systems fail because they're collector-focused
3. The Zettelkasten flips this - it's creation-focused

## My Thoughts

This resonates with [[writing-is-thinking]]. The emphasis on
externalizing thought connects to [[extended-mind-thesis]].

#literature #zettelkasten"
```

## Discover: Explore Your Graph

Use zkb's graph features to discover connections:

```bash
# Find neighbors of a note
zkb graph neighbors atomic-notes-principle --depth 2

# Find path between seemingly unrelated notes
zkb graph path writing-is-thinking extended-mind-thesis

# Find orphans (notes that need connecting)
zkb graph orphans

# Find broken links (notes to create)
zkb graph broken-links
```

## Daily Practice

### Morning

1. Process fleeting notes from yesterday
2. Review backlinks to recent notes
3. Create one new permanent note

```bash
# Review yesterday's captures
zkb note list --note-type fleeting

# Process into permanent notes
zkb note edit interesting-thought

# Check backlinks
zkb backlinks atomic-notes-principle --with-context
```

### During the Day

Capture ideas as they come:

```bash
zkb note create --title "Quick idea" --type fleeting --content "..."
```

### Weekly

1. Review pipeline statistics
2. Update hub notes
3. Process literature notes

```bash
# What needs processing?
zkb research pipeline

# Unprocessed literature
zkb research list --status unread
```

## Example Structure

After a month, your Zettelkasten might look like:

```
Permanent Notes (50+)
├── Concepts
│   ├── atomic-notes-principle
│   ├── writing-is-thinking
│   └── emergence-in-complex-systems
├── Insights
│   ├── connection-creativity-ideas
│   └── memory-extended-environment
└── Arguments
    └── why-linking-beats-tagging

Hub Notes (5-10)
├── knowledge-management
├── creativity
└── writing

Literature Notes (20+)
├── smart-notes-chapter-1
├── smart-notes-chapter-2
└── deep-work-key-ideas

Source Notes (15+)
├── ahrens2017
├── newport2016
└── luhmann1981

Fleeting Notes (5-10 in inbox)
└── (always processing!)
```

## Tips for Success

1. **Process daily** - Don't let fleeting notes pile up
2. **Link generously** - When in doubt, add a link
3. **Write for your future self** - Make notes self-contained
4. **Trust emergence** - Structure will develop naturally
5. **Don't over-organize** - Tags and hubs are secondary to links
6. **Review backlinks** - They reveal unexpected connections

## Common Mistakes

| Mistake | Solution |
|---------|----------|
| Notes too long | Split into atomic pieces |
| Too few links | Every note should have 2-3+ links |
| Over-categorizing | Let structure emerge from links |
| Not processing fleeting | Schedule daily processing time |
| Collecting without thinking | Write in your own words |

## Next Steps

- [Research Workflow Tutorial](research-workflow.md) - Deep dive into literature processing
- [Daily Notes Tutorial](daily-notes.md) - Building a journaling habit
- [CLI Reference](../cli/index.md) - All zkb commands
