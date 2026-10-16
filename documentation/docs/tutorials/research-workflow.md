# Research Paper Workflow

This tutorial demonstrates how to use zkb for academic research and literature management.

## Overview

The research workflow in zkb helps you:

1. Track reading status of sources
2. Take structured literature notes
3. Build citation networks
4. Synthesize insights across sources

## Setting Up a Research Project

Create a dedicated tenant for your research:

```bash
# Create a research tenant
zkb tenant create phd-research --description "PhD research on knowledge graphs"

# Or use a structure note in an existing tenant for the project
zkb -T my-kb note create "Research: Knowledge Graphs" --note-type structure \
  -c "# Research: Knowledge Graphs

Research project structure note for knowledge graph literature.

## Literature Notes
(links to processed notes)

## Synthesis
(links to synthesis notes)

#research #knowledge-graphs"
```

## Adding Literature Notes

When you find a paper or book, create a literature note with source metadata:

```bash
zkb -T phd-research note create "Smith 2024 - KG Construction" \
  --note-type literature \
  --source-url "https://doi.org/10.1234/nature.2024.12345" \
  --source-authors "Jane Smith, John Doe" \
  -c "# Smith 2024 - Knowledge Graph Construction from Unstructured Text

**Published:** Nature 2024

## Abstract

This paper presents a novel approach to...

## Why I'm Reading

Relevant to my research on automated knowledge extraction.

#literature #knowledge-graphs #nlp"
```

## The Reading Pipeline

### Track Status

As you work through sources, update their status:

```bash
# When you start reading
zkb -T phd-research research status smith-2024-kg-construction reading

# After taking notes
zkb -T phd-research research status smith-2024-kg-construction processed

# After verifying and cross-referencing
zkb -T phd-research research status smith-2024-kg-construction verified
```

### Monitor Progress

View your pipeline:

```bash
zkb -T phd-research research pipeline
```

```
Research Pipeline Status:

Unread:     12  ████████████
Reading:     2  ██
Processed:   8  ████████
Verified:    5  █████
Archived:    3  ███
─────────────────────────────────
Total:      30
```

List sources by status:

```bash
# What's waiting to be read?
zkb -T phd-research research list --status unread

# What am I currently reading?
zkb -T phd-research research list --status reading
```

## Taking Detailed Literature Notes

For each source, create detailed literature notes:

```bash
zkb -T phd-research note create "Smith 2024 - Key Ideas" \
  --note-type literature \
  --source-url "https://doi.org/10.1234/nature.2024.12345" \
  --source-authors "Jane Smith, John Doe" \
  -c "# Smith 2024 - Key Ideas

Source: [[^smith-2024-kg-construction]]

## Main Contribution

The authors propose a pipeline for extracting knowledge graphs from
unstructured text using transformer-based NLP. Key innovation is the
use of attention patterns for relation extraction.

## Method

1. Named entity recognition with BERT
2. Relation extraction via attention analysis
3. Knowledge graph construction with graph neural networks

## Key Results

- 87% F1 on benchmark dataset
- Outperforms previous methods by 12%
- Works across multiple domains

## Limitations (as noted by authors)

- Requires large training data
- Struggles with implicit relations
- Limited to English text

## My Thoughts

This connects to [[transformer-attention-patterns]]. The limitation
on implicit relations is exactly what [[jones-2023-implicit]] addresses.

Could combine with [[automated-fact-checking]] for verification.

## Quotes

> \"Attention mechanisms naturally capture semantic relationships
> between entities.\" (p. 5)

## Connections

- Builds on [[vaswani-2017-attention]] attention mechanism
- Compares to [[johnson-2022-baseline]] baseline
- Addresses gap identified in [[review-2023-kg]]

#literature #knowledge-graphs #nlp #transformers"
```

## Promoting Literature Notes to Permanent

When you have distilled a key insight from literature, promote it:

```bash
# Promote a literature note to permanent when the insight is clear
zkb -T phd-research promote smith-2024-key-ideas \
  --to permanent \
  --context "Core insight: attention patterns as relation extractors"
```

## Building Citation Networks

Use citation links (`[[^slug]]`) to track references:

```bash
zkb -T phd-research note create "KG Construction Methods Comparison" \
  --note-type permanent \
  -c "# KG Construction Methods Comparison

Comparing approaches to knowledge graph construction.

## Rule-Based Approaches

Traditional methods [[^chen-2018-rules]] [[^wang-2019-patterns]] use hand-crafted rules.

Pros:
- Interpretable
- No training data needed

Cons:
- Labor intensive
- Domain specific

## Neural Approaches

Modern methods [[^smith-2024-kg-construction]] [[^jones-2023-implicit]] use deep learning.

Pros:
- Better accuracy
- Transfer across domains

Cons:
- Requires training data
- Less interpretable

## Hybrid Approaches

Emerging work [[^lee-2024-hybrid]] combines both.

## My Synthesis

The field is moving toward hybrid approaches. [[smith-2024-kg-construction]] shows
neural methods excel at extraction, while [[chen-2018-rules]] patterns
remain useful for verification.

#knowledge-graphs #synthesis"
```

View citation networks:

```bash
# What does this note cite?
zkb -T phd-research research citations kg-construction-methods-comparison

# What cites this source?
zkb -T phd-research research citing smith-2024-kg-construction
```

## Quality Assessment

Track your confidence in sources:

```bash
# Set confidence and reliability scores
zkb -T phd-research research set-source smith-2024-kg-construction \
  --confidence 4 \
  --reliability 5

zkb -T phd-research research set-source blog-post-xyz \
  --confidence 2 \
  --reliability 3
```

Scale:

| Score | Confidence | Reliability |
|-------|-----------|-------------|
| 1 | Very uncertain | Unreliable |
| 2 | Some doubts | Questionable |
| 3 | Moderate | Average |
| 4 | High | Good |
| 5 | Very confident | Excellent |

## Archiving Completed Sources

When you're done with a source:

```bash
# Archive irrelevant or fully processed sources
zkb -T phd-research research archive old-paper

# Unarchive if needed later
zkb -T phd-research research archive old-paper --undo
```

Archived sources don't appear in pipeline views.

## Writing with Citations

When writing papers or reports, your notes become invaluable:

```bash
# Find all notes citing a source
zkb -T phd-research research citing key-paper

# Search your literature notes
zkb -T phd-research search "knowledge extraction" --tag literature

# Find connections between topics
zkb -T phd-research graph path transformer-attention kg-construction

# Use synthesis to find gaps in your coverage
zkb -T phd-research synthesize gaps
```

## Complete Workflow Example

### 1. Discover a Paper

Found a relevant paper on Google Scholar.

### 2. Create a Literature Note

```bash
zkb -T phd-research note create "Recent Paper 2024" \
  --note-type literature \
  --source-url "https://arxiv.org/abs/..." \
  --source-authors "Author Name"
```

### 3. Queue for Reading

Status is `unread` by default. View your queue:

```bash
zkb -T phd-research research list --status unread
```

### 4. Start Reading

```bash
zkb -T phd-research research status recent-paper-2024 reading
```

### 5. Take Notes

```bash
zkb -T phd-research note edit recent-paper-2024
```

### 6. Mark Processed

```bash
zkb -T phd-research research status recent-paper-2024 processed
```

### 7. Verify Later

After cross-referencing:

```bash
zkb -T phd-research research status recent-paper-2024 verified
```

### 8. Promote to Permanent

When the insight is distilled:

```bash
zkb -T phd-research promote recent-paper-2024 \
  --to permanent \
  --context "Key finding: novel approach to X"
```

### 9. Connect to Existing Knowledge

Update your permanent notes with new connections:

```bash
zkb -T phd-research note edit kg-construction-methods-comparison
# Add: "Recent work [[^recent-paper-2024]] extends this by..."
```

## Exporting for Papers

Generate citation data:

```bash
# JSON output for processing
zkb -T phd-research --output json research citing smith-2024-kg-construction

# All literature notes
zkb -T phd-research --output json note list --note-type literature
```

## Use Synthesis to Stay on Top

```bash
# Full synthesis agenda for your research
zkb -T phd-research synthesize agenda

# Discover potential connections you missed
zkb -T phd-research synthesize gaps

# Check research health
zkb -T phd-research health
```

## Tips for Researchers

1. **Create literature notes early** - Even before reading, add to your queue
2. **Link everything** - Citations create a knowledge graph
3. **Write in your words** - Don't just collect quotes
4. **Promote when ready** - Use the fleeting-to-literature-to-permanent workflow
5. **Track confidence** - Not all sources are equal
6. **Process regularly** - Don't let the reading pile grow
7. **Use structure notes** - Organize by research topic
8. **Run health checks** - Keep your knowledge base in good shape

## Common Patterns

### Literature Review

```
Structure: Literature Review Topic
  Permanent: Theme 1 Synthesis
    [[^source1]] literature notes
    [[^source2]] literature notes
  Permanent: Theme 2 Synthesis
    [[^source3]] literature notes
    [[^source4]] literature notes
  Permanent: Overall Findings
```

### Research Project

```
Structure: Project Name
  Background
    (literature notes)
  Methodology
    (permanent notes on methods)
  Results
    (permanent notes on findings)
```

## Next Steps

- [Zettelkasten Tutorial](zettelkasten.md) - Core methodology
- [Daily Notes Tutorial](daily-notes.md) - Research journaling
- [Research CLI Reference](../cli/research.md) - All research commands
