# Research Paper Workflow

This tutorial demonstrates how to use zkb for academic research and literature management.

## Overview

The research workflow in zkb helps you:

1. Track reading status of sources
2. Take structured literature notes
3. Build citation networks
4. Synthesize insights across sources

## Setting Up a Research Project

Create a dedicated vault or hub for your research:

```bash
# Option 1: Dedicated vault
zkb init phd-research
cd phd-research

# Option 2: Hub note in existing vault
zkb note create --title "Research: Knowledge Graphs" --type hub \
  --content "# Research: Knowledge Graphs

Research project hub for knowledge graph literature.

## Sources
(links to source notes)

## Literature Notes
(links to processed notes)

## Analysis
(links to synthesis notes)

#research #knowledge-graphs"
```

## Adding Sources

When you find a paper or book, create a source note:

```bash
zkb note create --title "Smith 2024" --type source \
  --content "# Smith 2024

**Title:** Knowledge Graph Construction from Unstructured Text
**Authors:** Jane Smith, John Doe
**Published:** Nature 2024
**DOI:** 10.1234/nature.2024.12345

## Abstract

This paper presents a novel approach to...

## Why I'm Reading

Relevant to my research on automated knowledge extraction.

#source #knowledge-graphs #nlp"
```

Set the bibliographic metadata:

```bash
zkb research set-source smith2024 \
  --authors "Jane Smith, John Doe" \
  --date "2024-03" \
  --url "https://doi.org/10.1234/nature.2024.12345" \
  --publisher "Nature"
```

## The Reading Pipeline

### Track Status

As you work through sources, update their status:

```bash
# When you start reading
zkb research status smith2024 reading

# After taking notes
zkb research status smith2024 processed

# After verifying and cross-referencing
zkb research status smith2024 verified
```

### Monitor Progress

View your pipeline:

```bash
zkb research pipeline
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
zkb research list --status unread

# What am I currently reading?
zkb research list --status reading
```

## Taking Literature Notes

For each source, create detailed literature notes:

```bash
zkb note create --title "Smith 2024 - Key Ideas" --type literature \
  --content "# Smith 2024 - Key Ideas

Source: [[^smith2024]]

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
on implicit relations is exactly what [[jones2023]] addresses.

Could combine with [[automated-fact-checking]] for verification.

## Quotes

> \"Attention mechanisms naturally capture semantic relationships
> between entities.\" (p. 5)

## Connections

- Builds on [[vaswani2017]] attention mechanism
- Compares to [[johnson2022]] baseline
- Addresses gap identified in [[review2023]]

#literature #knowledge-graphs #nlp #transformers"
```

## Building Citation Networks

Use citation links (`[[^slug]]`) to track references:

```bash
zkb note create --title "Analysis: KG Construction Methods" --type analysis \
  --content "# Analysis: KG Construction Methods

Comparing approaches to knowledge graph construction.

## Rule-Based Approaches

Traditional methods [[^chen2018]] [[^wang2019]] use hand-crafted rules.

Pros:
- Interpretable
- No training data needed

Cons:
- Labor intensive
- Domain specific

## Neural Approaches

Modern methods [[^smith2024]] [[^jones2023]] use deep learning.

Pros:
- Better accuracy
- Transfer across domains

Cons:
- Requires training data
- Less interpretable

## Hybrid Approaches

Emerging work [[^lee2024]] combines both.

## My Synthesis

The field is moving toward hybrid approaches. [[smith2024]] shows
neural methods excel at extraction, while [[chen2018]] patterns
remain useful for verification.

#analysis #knowledge-graphs #synthesis"
```

View citation networks:

```bash
# What does this note cite?
zkb research citations analysis-kg-construction-methods

# What cites this source?
zkb research citing smith2024
```

## Quality Assessment

Track your confidence in sources:

```bash
# Set confidence and reliability scores
zkb research set-source smith2024 \
  --confidence 4 \
  --reliability 5

zkb research set-source blog-post-xyz \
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
zkb research archive old-paper

# Unarchive if needed later
zkb research archive old-paper --undo
```

Archived sources don't appear in pipeline views.

## Writing with Citations

When writing papers or reports, your notes become invaluable:

```bash
# Find all notes citing a source
zkb research citing key-paper

# Search your literature notes
zkb search "knowledge extraction" --tag literature

# Find connections between topics
zkb graph path transformer-attention kg-construction
```

## Complete Workflow Example

### 1. Discover a Paper

Found a relevant paper on Google Scholar.

### 2. Create Source Note

```bash
zkb note create --title "Recent Paper 2024" --type source
zkb research set-source recent-paper-2024 \
  --authors "Author Name" \
  --date "2024" \
  --url "https://arxiv.org/abs/..."
```

### 3. Queue for Reading

Status is `unread` by default. View your queue:

```bash
zkb research list --status unread
```

### 4. Start Reading

```bash
zkb research status recent-paper-2024 reading
```

### 5. Take Notes

```bash
zkb note create --title "Recent Paper 2024 Notes" --type literature
zkb note edit recent-paper-2024-notes
```

### 6. Mark Processed

```bash
zkb research status recent-paper-2024 processed
```

### 7. Verify Later

After cross-referencing:

```bash
zkb research status recent-paper-2024 verified
```

### 8. Connect to Analysis

Update your analysis notes:

```bash
zkb note edit analysis-kg-construction-methods
# Add: "Recent work [[^recent-paper-2024]] extends this by..."
```

## Exporting for Papers

Generate citation data:

```bash
# JSON output for processing
zkb --output json research citing smith2024

# All sources
zkb --output json note list --note-type source
```

## Tips for Researchers

1. **Create sources early** - Even before reading, add to your queue
2. **Link everything** - Citations create a knowledge graph
3. **Write in your words** - Don't just collect quotes
4. **Use analysis notes** - Synthesize across sources
5. **Track confidence** - Not all sources are equal
6. **Process regularly** - Don't let the reading pile grow
7. **Use hub notes** - Organize by research topic

## Common Patterns

### Literature Review

```
Hub: Literature Review Topic
├── Analysis: Theme 1
│   ├── [[^source1]] notes
│   └── [[^source2]] notes
├── Analysis: Theme 2
│   ├── [[^source3]] notes
│   └── [[^source4]] notes
└── Synthesis: Overall findings
```

### Research Project

```
Hub: Project Name
├── Background
│   └── (literature notes)
├── Methodology
│   └── (method analysis)
├── Results
│   └── (findings synthesis)
└── Sources
    └── (source notes)
```

## Next Steps

- [Zettelkasten Tutorial](zettelkasten.md) - Core methodology
- [Daily Notes Tutorial](daily-notes.md) - Research journaling
- [Research CLI Reference](../cli/research.md) - All commands
