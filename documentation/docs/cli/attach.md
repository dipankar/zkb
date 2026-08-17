# attach

Attachment management for files associated with notes.

## Synopsis

```bash
zkb attach <SUBCOMMAND>
```

## Subcommands

- [upload](#upload) - Upload a file
- [download](#download) - Download an attachment
- [list](#list) - List attachments
- [link](#link) - Link attachment to a note
- [unlink](#unlink) - Remove attachment-note link
- [delete](#delete) - Delete an attachment

---

## upload

Upload a file as an attachment.

### Synopsis

```bash
zkb attach upload <FILE> [OPTIONS]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `<FILE>` | Path to file to upload |

### Options

| Option | Description |
|--------|-------------|
| `--note <SLUG>` | Link to note by slug or ID |
| `--mime-type <TYPE>` | MIME type (auto-detected if not specified) |

### Examples

```bash
# Upload a file
zkb attach upload paper.pdf

# Upload and link to a note
zkb attach upload diagram.png --note my-note

# Specify MIME type
zkb attach upload data.bin --mime-type application/octet-stream
```

### Output

```
Uploaded: paper.pdf
ID: 01HXYZ...
Size: 1.2 MB
MIME: application/pdf
```

### JSON Output

```bash
zkb --output json attach upload paper.pdf
```

```json
{
  "success": true,
  "data": {
    "id": "01HXYZ...",
    "filename": "paper.pdf",
    "mime_type": "application/pdf",
    "size_bytes": 1258291,
    "note_id": null,
    "created_at": "2024-01-15T10:30:00Z"
  }
}
```

---

## download

Download an attachment to local filesystem.

### Synopsis

```bash
zkb attach download <ID> [OPTIONS]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `<ID>` | Attachment ID |

### Options

| Option | Description |
|--------|-------------|
| `-o, --output <PATH>` | Output path (defaults to original filename in current directory) |

### Examples

```bash
# Download to current directory
zkb attach download 01HXYZ...

# Download to specific path
zkb attach download 01HXYZ... --output ./downloads/

# Download with new name
zkb attach download 01HXYZ... --output ./my-paper.pdf
```

### Output

```
Downloaded: paper.pdf → ./paper.pdf
```

---

## list

List all attachments.

### Synopsis

```bash
zkb attach list [OPTIONS]
```

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `--note <SLUG>` | Filter by linked note | - |
| `-l, --limit <N>` | Maximum results | 50 |

### Examples

```bash
# List all attachments
zkb attach list

# Filter by note
zkb attach list --note my-note

# Limit results
zkb attach list --limit 10
```

### Output

```
ID                           FILENAME             SIZE       MIME              NOTE
01HXYZ...                    paper.pdf            1.2 MB     application/pdf   research-note
01HXYZ...                    diagram.png          45 KB      image/png         architecture
01HXYZ...                    data.csv             120 KB     text/csv          -
```

### JSON Output

```bash
zkb --output json attach list
```

```json
{
  "success": true,
  "data": [
    {
      "id": "01HXYZ...",
      "filename": "paper.pdf",
      "mime_type": "application/pdf",
      "size_bytes": 1258291,
      "note_id": "01HXYZ...",
      "created_at": "2024-01-15T10:30:00Z"
    }
  ]
}
```

---

## link

Link an existing attachment to a note.

### Synopsis

```bash
zkb attach link <ID> <NOTE>
```

### Arguments

| Argument | Description |
|----------|-------------|
| `<ID>` | Attachment ID |
| `<NOTE>` | Note slug or ID |

### Examples

```bash
zkb attach link 01HXYZ... my-note
```

### Output

```
Linked attachment "paper.pdf" to note "my-note"
```

---

## unlink

Remove the link between an attachment and its note.

### Synopsis

```bash
zkb attach unlink <ID>
```

### Arguments

| Argument | Description |
|----------|-------------|
| `<ID>` | Attachment ID |

### Examples

```bash
zkb attach unlink 01HXYZ...
```

### Output

```
Unlinked attachment "paper.pdf" from its note
```

!!! note
    This only removes the association. The attachment file is not deleted.

---

## delete

Delete an attachment permanently.

### Synopsis

```bash
zkb attach delete <ID> [OPTIONS]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `<ID>` | Attachment ID |

### Options

| Option | Description |
|--------|-------------|
| `--force` | Skip confirmation prompt |

### Examples

```bash
# Delete with confirmation
zkb attach delete 01HXYZ...

# Delete without confirmation
zkb attach delete 01HXYZ... --force
```

!!! warning
    Deleted attachments cannot be recovered. The file is permanently removed from the vault.

---

## Referencing Attachments

In note content, reference attachments by ID:

```markdown
See the attached diagram: ![diagram](attachment:01HXYZ...)

Or as a link: [Download PDF](attachment:01HXYZ...)
```

---

## Storage Location

Attachments are stored in:

```
.zkb/attachments/<id>/<original-filename>
```

The original filename is preserved for reference.

---

## See Also

- [note](note.md) - Note operations
