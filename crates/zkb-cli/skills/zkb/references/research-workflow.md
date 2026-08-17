# Research Workflow

zkb includes a research workflow system for tracking reading progress, managing citations, and organizing source materials.

## Research Status Pipeline

Notes (especially source/literature types) move through a status pipeline:

```
unread → reading → processed → verified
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
zkb research status my-source-note reading

# Mark as processed
zkb research status my-source-note processed

# Mark as verified
zkb research status my-source-note verified
```

### Viewing Pipeline

```bash
# Show pipeline statistics
zkb research pipeline

# List notes by status
zkb research list --status unread
zkb research list --status reading
zkb research list --status processed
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
zkb research citations my-analysis-note

# What cites this source? (incoming citations)
zkb research citing my-source-note
```

### Citation vs Regular Links

| Syntax | Type | Purpose |
|--------|------|---------|
| `[[note]]` | Wiki link | General connection |
| `[[^note]]` | Citation | Formal reference to source |

## Source Metadata

Track bibliographic information for source notes:

```bash
zkb research set-source my-source-note \
  --url "https://example.com/paper.pdf" \
  --authors "Alice Smith, Bob Jones" \
  --date "2026-01-15" \
  --confidence 4 \
  --reliability 5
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
zkb research archive my-source-note

# Unarchive
zkb research archive my-source-note --undo

# List archived notes
zkb research list --archived
```

## Typical Research Workflow

1. **Import/Create Source**
   ```bash
   zkb note create "Paper: AI Ethics" --type source
   zkb research set-source paper-ai-ethics --url "https://..." --authors "..."
   ```

2. **Start Reading**
   ```bash
   zkb research status paper-ai-ethics reading
   ```

3. **Take Literature Notes**
   ```bash
   zkb note create "Notes on AI Ethics Paper" --type literature
   # In content: [[^paper-ai-ethics]]
   ```

4. **Mark Processed**
   ```bash
   zkb research status paper-ai-ethics processed
   ```

5. **Create Permanent Notes**
   ```bash
   zkb note create "AI systems need human oversight" --type permanent
   # In content: Based on [[^paper-ai-ethics]], ...
   ```

6. **Verify and Archive**
   ```bash
   zkb research status paper-ai-ethics verified
   zkb research archive paper-ai-ethics
   ```

## JSON Output

```bash
# Pipeline stats as JSON
zkb --output json research pipeline

# Citations as JSON
zkb --output json research citations my-note
```
