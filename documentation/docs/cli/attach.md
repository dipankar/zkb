# attach

Attachment management for files stored in pack files alongside your knowledge base.

## Synopsis

```bash
zkb -T <tenant> attach <SUBCOMMAND>
```

## Subcommands

- [upload](#upload) - Upload a file to the pack
- [download](#download) - Download an attachment
- [list](#list) - List attachments
- [delete](#delete) - Delete an attachment

---

## upload

Upload a file as an attachment into the pack file.

### Synopsis

```bash
zkb -T <tenant> attach upload <FILE> [OPTIONS]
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
zkb -T my-kb attach upload paper.pdf

# Upload and link to a note
zkb -T my-kb attach upload diagram.png --note my-note

# Specify MIME type
zkb -T my-kb attach upload data.bin --mime-type application/octet-stream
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
zkb -T my-kb --output json attach upload paper.pdf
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

!!! note
    Files are stored inside a pack file, not as loose files on disk. This keeps the vault self-contained and portable.

---

## download

Download an attachment from the pack file to local filesystem.

### Synopsis

```bash
zkb -T <tenant> attach download <ID> [OPTIONS]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `<ID>` | Attachment ID |

### Options

| Option | Description |
|--------|-------------|
| `--dest <PATH>` | Destination path (defaults to original filename in current directory) |

### Examples

```bash
# Download to current directory
zkb -T my-kb attach download 01HXYZ...

# Download to specific directory
zkb -T my-kb attach download 01HXYZ... --dest ./downloads/

# Download with new name
zkb -T my-kb attach download 01HXYZ... --dest ./my-paper.pdf
```

### Output

```
Downloaded: paper.pdf -> ./paper.pdf
```

---

## list

List all attachments in the pack file.

### Synopsis

```bash
zkb -T <tenant> attach list [OPTIONS]
```

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `--note <SLUG>` | Filter by linked note | - |
| `-l, --limit <N>` | Maximum results | 50 |

### Examples

```bash
# List all attachments
zkb -T my-kb attach list

# Filter by note
zkb -T my-kb attach list --note my-note

# Limit results
zkb -T my-kb attach list --limit 10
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
zkb -T my-kb --output json attach list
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

## delete

Delete an attachment permanently from the pack file.

### Synopsis

```bash
zkb -T <tenant> attach delete <ID> [OPTIONS]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `<ID>` | Attachment ID |

### Options

| Option | Description |
|--------|-------------|
| `-y, --yes`, `--force` | Skip confirmation prompt (required when stdin is not a terminal) |

### Examples

```bash
# Delete with confirmation
zkb -T my-kb attach delete 01HXYZ...

# Delete without confirmation
zkb -T my-kb attach delete 01HXYZ... --force
```

!!! warning
    Deleted attachments cannot be recovered. The file is permanently removed from the pack file.

---

## Referencing Attachments

In note content, reference attachments by ID:

```markdown
See the attached diagram: ![diagram](attachment:01HXYZ...)

Or as a link: [Download PDF](attachment:01HXYZ...)
```

---

## Storage

Attachments are stored inside a pack file within the vault. This provides several benefits:

- **Portability** - The entire vault (notes + attachments) is self-contained
- **Integrity** - Pack files include checksums for data integrity
- **Efficiency** - Reduced filesystem overhead compared to loose files

---

## See Also

- [note](note.md) - Note operations
- [backup](backup.md) - Backup and restore the vault including attachments
