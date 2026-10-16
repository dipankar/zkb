# research

Research workflow management for tracking reading and source processing.

## Synopsis

```bash
zkb -T <tenant> research <SUBCOMMAND>
```

## Subcommands

- [status](#status) - Set research status
- [archive](#archive) - Archive/unarchive notes
- [pipeline](#pipeline) - View pipeline statistics
- [list](#list) - List notes by status
- [citing](#citing) - Show notes citing a source
- [citations](#citations) - Show citations from a note
- [set-source](#set-source) - Set source metadata

---

## status

Set the research status for a note.

### Synopsis

```bash
zkb -T <tenant> research status <NOTE> <STATUS>
```

### Arguments

| Argument | Description |
|----------|-------------|
| `<NOTE>` | Note slug or ID |
| `<STATUS>` | New status: `unread`, `reading`, `processed`, `verified` |

### Status Workflow

```
unread -> reading -> processed -> verified
```

| Status | Meaning |
|--------|---------|
| `unread` | Not yet started |
| `reading` | Currently reading/reviewing |
| `processed` | Read and notes taken |
| `verified` | Cross-checked, high confidence |

### Examples

```bash
# Start reading
zkb -T my-kb research status smith2024 reading

# Mark as processed
zkb -T my-kb research status smith2024 processed

# Mark as verified
zkb -T my-kb research status smith2024 verified
```

### Output

```
Set status of "smith2024" to "reading"
```

---

## archive

Archive or unarchive a note.

### Synopsis

```bash
zkb -T <tenant> research archive <NOTE> [OPTIONS]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `<NOTE>` | Note slug or ID |

### Options

| Option | Description |
|--------|-------------|
| `--undo` | Unarchive instead of archive |

### Examples

```bash
# Archive a note
zkb -T my-kb research archive old-paper

# Unarchive
zkb -T my-kb research archive old-paper --undo
```

### Output

```
Archived note "old-paper"
```

!!! note
    Archived notes are hidden from pipeline views but not deleted. Use this for completed or irrelevant research.

---

## pipeline

View research pipeline statistics.

### Synopsis

```bash
zkb -T <tenant> research pipeline
```

### Output

```
Research Pipeline Status:

Unread:     15  ################
Reading:     3  ###
Processed:  42  ##########################################
Verified:   28  ############################
Archived:   10  ##########
-----------------------------------
Total:      98
```

### JSON Output

```bash
zkb -T my-kb --output json research pipeline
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

---

## list

List notes by research status.

### Synopsis

```bash
zkb -T <tenant> research list [OPTIONS]
```

### Options

| Option | Description |
|--------|-------------|
| `--status <STATUS>` | Filter by status: `unread`, `reading`, `processed`, `verified` |
| `--archived` | Show only archived notes |

### Examples

```bash
# List unread
zkb -T my-kb research list --status unread

# List what you're reading
zkb -T my-kb research list --status reading

# List archived
zkb -T my-kb research list --archived
```

### Output

```
Research notes (status: unread):

01HXYZ...  smith2024         Smith 2024 Paper
01HXYZ...  jones2023         Jones 2023 Study
01HXYZ...  new-paper         New Paper to Read

3 notes found
```

---

## citing

Show notes that cite a specific source.

### Synopsis

```bash
zkb -T <tenant> research citing <NOTE>
```

### Arguments

| Argument | Description |
|----------|-------------|
| `<NOTE>` | Literature note slug or ID |

### Examples

```bash
zkb -T my-kb research citing smith2024
```

### Output

```
Notes citing "smith2024":

From: literature-review (Literature Review)
  Context: "As Smith argues [[^smith2024]], the methodology..."
  Line: 42

From: my-permanent-note (My Permanent Note)
  Context: "Building on [[^smith2024|Smith's work]]..."
  Line: 15

2 notes cite this source
```

### JSON Output

```bash
zkb -T my-kb --output json research citing smith2024
```

```json
{
  "success": true,
  "data": [
    {
      "source_id": "01HXYZ...",
      "source_slug": "literature-review",
      "source_title": "Literature Review",
      "context": "As Smith argues [[^smith2024]], the methodology...",
      "line_number": 42
    }
  ]
}
```

---

## citations

Show citations (outgoing references) from a note.

### Synopsis

```bash
zkb -T <tenant> research citations <NOTE>
```

### Arguments

| Argument | Description |
|----------|-------------|
| `<NOTE>` | Note slug or ID |

### Examples

```bash
zkb -T my-kb research citations my-permanent-note
```

### Output

```
Citations from "my-permanent-note":

[[^smith2024]] - "Smith 2024 Paper"
  Context: "Building on [[^smith2024|Smith's work]]..."
  Line: 15
  Resolved: Yes

[[^jones2023]] - "Jones 2023 Study"
  Context: "According to [[^jones2023]]..."
  Line: 28
  Resolved: Yes

[[^missing-ref]] - (not found)
  Context: "See also [[^missing-ref]]..."
  Line: 45
  Resolved: No
```

---

## set-source

Set bibliographic metadata for a literature note.

### Synopsis

```bash
zkb -T <tenant> research set-source <NOTE> [OPTIONS]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `<NOTE>` | Note slug or ID |

### Options

| Option | Description |
|--------|-------------|
| `--url <URL>` | Source URL |
| `--authors <NAMES>` | Author names (comma-separated) |
| `--date <DATE>` | Publication date |
| `--confidence <N>` | Your confidence score (1-5) |
| `--reliability <N>` | Source reliability (1-5) |

### Examples

```bash
# Set all metadata
zkb -T my-kb research set-source smith2024 \
  --url "https://example.com/paper.pdf" \
  --authors "Jane Smith, John Doe" \
  --date "2024-03" \
  --confidence 4 \
  --reliability 5

# Set partial metadata
zkb -T my-kb research set-source blog-post \
  --url "https://blog.example.com/article" \
  --confidence 2
```

### Output

```
Updated source metadata for "smith2024"
```

### Viewing Metadata

Source metadata appears when showing a note:

```bash
zkb -T my-kb note show smith2024 --meta
```

```
Title: Smith 2024 Paper
Type: literature
Status: processed

Source Metadata:
  URL: https://example.com/paper.pdf
  Authors: Jane Smith, John Doe
  Date: 2024-03
  Confidence: 4/5
  Reliability: 5/5
```

---

## Research Workflow Example

### 1. Create Literature Note

```bash
zkb -T my-kb note create "Smith 2024" --note-type literature \
  --source-url "https://example.com/paper" \
  --source-authors "Jane Smith"
zkb -T my-kb research set-source smith2024 \
  --date "2024" \
  --reliability 5
```

### 2. Start Reading

```bash
zkb -T my-kb research status smith2024 reading
```

### 3. Take Notes

```bash
zkb -T my-kb note create "Key Ideas from Smith 2024" --note-type permanent \
  --content "Key ideas from [[^smith2024]]:\n\n1. First point\n2. Second point"
```

### 4. Mark Processed

```bash
zkb -T my-kb research status smith2024 processed
```

### 5. Verify

After cross-referencing:

```bash
zkb -T my-kb research status smith2024 verified
```

### 6. Track Progress

```bash
zkb -T my-kb research pipeline
```

---

## See Also

- [backlinks](search.md#backlinks) - All backlinks to a note
- [note](note.md) - Note operations
- [synthesize](synthesize.md) - Synthesis tools for connecting ideas
