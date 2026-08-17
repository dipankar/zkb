# Research Workflow

zkb includes a research workflow system for tracking the processing status of literature and sources.

## The Pipeline

Research notes progress through four statuses:

```
unread → reading → processed → verified
```

| Status | Meaning |
|--------|---------|
| **unread** | Not yet started |
| **reading** | Currently reading/reviewing |
| **processed** | Read and notes taken |
| **verified** | Cross-checked, high confidence |

## Managing Research Status

### Set Status

```bash
zkb research status my-source-note reading
```

### View Status

When you show a note, research status is displayed:

```bash
zkb note show my-source-note
```

### Archive Notes

Archive completed or irrelevant research:

```bash
zkb research archive my-source-note
```

Archived notes are hidden from pipeline views but not deleted.

## Pipeline Overview

View your research pipeline:

```bash
zkb research pipeline
```

Output:

```
Research Pipeline Status:

Unread:     15
Reading:     3
Processed:  42
Verified:   28
Archived:   10
─────────────────
Total:      98
```

## List by Status

```bash
# List unread notes
zkb research list --status unread

# List what you're currently reading
zkb research list --status reading

# List archived
zkb research list --archived
```

## Source Metadata

Track bibliographic information for sources:

```bash
zkb research set-source my-source \
  --url "https://example.com/paper" \
  --authors "Jane Smith" \
  --authors "John Doe" \
  --date "2024-01" \
  --doi "10.1234/example" \
  --publisher "Academic Press" \
  --confidence 80 \
  --reliability 90
```

### Metadata Fields

| Field | Description |
|-------|-------------|
| `url` | Source URL |
| `authors` | Author names (multiple allowed) |
| `date` | Publication date |
| `doi` | Digital Object Identifier |
| `publisher` | Publisher name |
| `confidence` | Your confidence in the source (0-100) |
| `reliability` | Source reliability rating (0-100) |

## Citations

### Track What a Note Cites

See which sources a note references:

```bash
zkb research citations my-note
```

Output:

```
Citations from "my-note":

[[^ahrens2017]] - "How to Take Smart Notes"
  Context: "As Ahrens argues..."
  Line: 15
  Resolved: Yes

[[^luhmann1981]] - "Kommunikation mit Zettelkästen"
  Context: "The original paper..."
  Line: 23
  Resolved: Yes
```

### Track What Cites a Source

See which notes cite a source:

```bash
zkb research citing ahrens2017
```

Output:

```
Notes citing "ahrens2017":

literature-review (Literature Review Notes)
  Context: "[[^ahrens2017]] discusses..."
  Line: 42

zettelkasten-workflow (My Zettelkasten Workflow)
  Context: "Based on [[^ahrens2017|Ahrens' method]]..."
  Line: 8
```

## Workflow Example

### 1. Add a Source

```bash
# Create a source note
zkb note create --title "Smith 2024" --type source \
  --content "# Smith 2024\n\nPaper on knowledge graphs."

# Set metadata
zkb research set-source smith2024 \
  --authors "Jane Smith" \
  --date "2024" \
  --url "https://example.com/paper.pdf"
```

### 2. Start Reading

```bash
zkb research status smith2024 reading
```

### 3. Take Literature Notes

```bash
zkb note create --title "Smith 2024 Notes" --type literature \
  --content "Key ideas from [[^smith2024]]:\n\n- Point one\n- Point two"
```

### 4. Mark as Processed

```bash
zkb research status smith2024 processed
```

### 5. Verify Later

After cross-checking with other sources:

```bash
zkb research status smith2024 verified
```

## API Access

Research metadata is included in note responses:

```bash
curl http://localhost:3847/api/notes/smith2024 | jq '.data'
```

Pipeline stats:

```bash
curl http://localhost:3847/api/research/pipeline | jq
```

```json
{
  "success": true,
  "data": {
    "unread": 15,
    "reading": 3,
    "processed": 42,
    "verified": 28,
    "archived": 10,
    "total": 98
  }
}
```
