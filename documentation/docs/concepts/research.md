# Research Workflow

zkb includes a research workflow system for tracking the processing status of literature notes and their sources.

## The Pipeline

Literature notes progress through four statuses:

```
unread --> reading --> processed --> verified
```

| Status | Meaning |
|--------|---------|
| **unread** | Not yet started |
| **reading** | Currently reading/reviewing |
| **processed** | Read and notes taken |
| **verified** | Cross-checked, high confidence |

The pipeline applies to **literature** notes -- the note type used for capturing ideas from external sources.

## Managing Research Status

### Set Status

```bash
zkb research status -T research my-literature-note reading
```

### View Status

When you show a note, research status is displayed:

```bash
zkb note show -T research my-literature-note
```

### Archive Notes

Archive completed or irrelevant research:

```bash
zkb research archive -T research my-literature-note
```

Archived notes are hidden from pipeline views but not deleted.

## Pipeline Overview

View your research pipeline:

```bash
zkb research pipeline -T research
```

Output:

```
Research Pipeline Status:

Unread:     15
Reading:     3
Processed:  42
Verified:   28
Archived:   10
-----------------
Total:      98
```

## List by Status

```bash
# List unread literature notes
zkb research list -T research --status unread

# List what you're currently reading
zkb research list -T research --status reading

# List archived
zkb research list -T research --archived
```

## Source Metadata

Track bibliographic information on literature notes:

```bash
zkb research set-source -T research my-literature-note \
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
zkb research citations -T research my-note
```

Output:

```
Citations from "my-note":

[[^ahrens2017]] - "How to Take Smart Notes"
  Context: "As Ahrens argues..."
  Line: 15
  Resolved: Yes

[[^luhmann1981]] - "Kommunikation mit Zettelkasten"
  Context: "The original paper..."
  Line: 23
  Resolved: Yes
```

### Track What Cites a Source

See which notes cite a given literature note:

```bash
zkb research citing -T research ahrens2017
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

### 1. Create a Literature Note

```bash
zkb note create -T research --title "Smith 2024 Notes" --type literature \
  --source-url "https://example.com/paper.pdf" \
  --source-authors "Jane Smith" \
  --content "Key ideas from the paper on knowledge graphs."
```

### 2. Set Additional Metadata

```bash
zkb research set-source -T research smith-2024-notes \
  --date "2024" \
  --doi "10.1234/example"
```

### 3. Start Reading

```bash
zkb research status -T research smith-2024-notes reading
```

### 4. Take Notes

Edit the literature note with your paraphrased understanding:

```markdown
# Smith 2024 Notes

Source: [[^smith2024]]

Key ideas from the paper:

- Knowledge graphs enable emergent connections
- Graph density correlates with insight generation

See also: [[knowledge-graphs]] | [[emergent-structure]]
```

### 5. Mark as Processed

```bash
zkb research status -T research smith-2024-notes processed
```

### 6. Promote to Permanent

Once you have distilled the ideas into your own atomic insights, promote:

```bash
zkb note promote -T research smith-2024-notes --to permanent
```

### 7. Verify Later

After cross-checking with other sources:

```bash
zkb research status -T research smith-2024-notes verified
```

## API Access

Research metadata is included in note responses:

```bash
curl http://localhost:3847/api/notes/smith-2024-notes | jq '.data'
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
