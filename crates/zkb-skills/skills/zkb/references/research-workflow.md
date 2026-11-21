# Research Workflow

zkb includes a research workflow system for tracking reading progress, managing citations, and organizing source materials.

## Research Status Pipeline

Notes (especially literature types) move through a status pipeline:

```
unread -> reading -> processed -> verified
```

### Status Definitions

| Status | Meaning |
|--------|---------|
| `unread` | Not yet started |
| `reading` | Currently reading/reviewing |
| `processed` | Notes taken, initial processing done |
| `verified` | Fully reviewed and validated |

### Setting Status

```bash
# Mark as reading
zkb -T my-kb research status my-literature-note reading

# Mark as processed
zkb -T my-kb research status my-literature-note processed

# Mark as verified
zkb -T my-kb research status my-literature-note verified
```

### Viewing Pipeline

```bash
# Show pipeline statistics
zkb -T my-kb research pipeline

# List notes by status
zkb -T my-kb research list --status unread
zkb -T my-kb research list --status reading
zkb -T my-kb research list --status processed
```

## Citations

Citation links use the `[[^source]]` syntax to create explicit citation relationships.

### Citation Syntax

In your note content:
```markdown
According to [[^source-paper]], the research shows...

Multiple sources support this: [[^paper-one]], [[^paper-two]].
```

### Viewing Citations

```bash
# What does this note cite? (outgoing citations)
zkb -T my-kb research citations my-note

# What cites this source? (incoming citations)
zkb -T my-kb research citing my-literature-note
```

### Citation vs Regular Links

| Syntax | Type | Purpose |
|--------|------|---------|
| `[[note]]` | reference | General connection |
| `[[^note]]` | citation | Formal reference to source |

## Source Metadata

Track bibliographic information for literature notes:

```bash
zkb -T my-kb research set-source my-literature-note \
  --url "https://example.com/paper.pdf" \
  --authors "Alice Smith, Bob Jones" \
  --date "2026-01-15" \
  --confidence 4 \
  --reliability 5
```

You can also set source metadata at creation time:

```bash
zkb -T my-kb note create "Paper: AI Ethics" --note-type literature \
  --source-url "https://example.com/paper.pdf" \
  --source-authors "Alice Smith, Bob Jones"
```

### Metadata Fields

| Field | Description |
|-------|-------------|
| `--url` | Source URL or DOI |
| `--authors` | Comma-separated author names |
| `--date` | Publication date |
| `--confidence` | Your confidence in claims (1-5) |
| `--reliability` | Source trustworthiness (1-5) |

### Confidence Scale
1. Very uncertain - unverified claims
2. Somewhat uncertain - limited evidence
3. Moderate confidence - reasonable evidence
4. High confidence - strong evidence
5. Very confident - well-established

### Reliability Scale
1. Questionable - unknown or dubious source
2. Low reliability - potential bias or errors
3. Moderate - generally reliable
4. High reliability - reputable source
5. Authoritative - highly trusted, peer-reviewed

## Archiving

Archive completed research to keep active lists clean:

```bash
# Archive a note
zkb -T my-kb research archive my-literature-note

# Unarchive
zkb -T my-kb research archive my-literature-note --undo

# List archived notes
zkb -T my-kb research list --archived
```

## Promoting Notes

As research matures, promote notes up the type hierarchy:

```bash
# Promote fleeting capture to literature note
zkb -T my-kb promote my-fleeting-note --to literature \
  --context "Added source metadata and summary"

# Promote literature note to permanent insight
zkb -T my-kb promote my-literature-note --to permanent \
  --context "Distilled core insight from research"

# Discard a fleeting note that's no longer relevant
zkb -T my-kb promote my-note --discard
```

## Typical Research Workflow

1. **Create Literature Note**
   ```bash
   zkb -T my-kb note create "Paper: AI Ethics" --note-type literature \
     --source-url "https://..." --source-authors "Smith, Jones"
   ```

2. **Start Reading**
   ```bash
   zkb -T my-kb research status paper-ai-ethics reading
   ```

3. **Take Fleeting Notes While Reading**
   ```bash
   zkb -T my-kb note create "Thought on AI oversight" --note-type fleeting \
     --content "AI systems need human oversight because... [[^paper-ai-ethics]]"
   ```

4. **Mark Processed**
   ```bash
   zkb -T my-kb research status paper-ai-ethics processed
   ```

5. **Promote Insights to Permanent Notes**
   ```bash
   zkb -T my-kb promote thought-on-ai-oversight --to permanent \
     --context "Core insight from AI Ethics paper"
   ```

6. **Verify and Archive**
   ```bash
   zkb -T my-kb research status paper-ai-ethics verified
   zkb -T my-kb research archive paper-ai-ethics
   ```

## JSON Output

```bash
# Pipeline stats as JSON
zkb -T my-kb -o json research pipeline

# Citations as JSON
zkb -T my-kb -o json research citations my-note
```
