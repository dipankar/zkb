# Attachments

Store and manage files attached to notes in your knowledge base.

## Uploading Files

```bash
# Upload a file
zkb attach upload paper.pdf

# Upload and link to a note
zkb attach upload diagram.png --note my-note-slug

# Specify MIME type (auto-detected if not specified)
zkb attach upload data.bin --mime-type application/octet-stream
```

### Supported Files
Any file type can be uploaded. Common uses:
- PDFs (papers, documents)
- Images (diagrams, screenshots)
- Data files (CSV, JSON)
- Archives (ZIP, TAR)

## Listing Attachments

```bash
# List all attachments
zkb attach list

# Filter by note
zkb attach list --note my-note-slug

# Limit results
zkb attach list --limit 20
```

### List Output
Shows for each attachment:
- ID (unique identifier)
- Filename
- MIME type
- Size
- Linked note (if any)
- Upload date

## Downloading

```bash
# Download to current directory
zkb attach download <attachment-id>

# Download to specific path
zkb attach download <attachment-id> --output ./downloads/

# Download with original filename
zkb attach download <attachment-id> --output ./paper.pdf
```

## Linking Attachments

```bash
# Link existing attachment to a note
zkb attach link <attachment-id> my-note-slug

# Unlink attachment from its note
zkb attach unlink <attachment-id>
```

### Link Behavior
- An attachment can be linked to one note
- Unlinking doesn't delete the attachment
- Deleting a note doesn't delete attachments

## Deleting Attachments

```bash
# Delete with confirmation prompt
zkb attach delete <attachment-id>

# Force delete (no confirmation)
zkb attach delete <attachment-id> --force
```

## Storage Architecture

Attachments are stored using content-addressed storage:

```
.zkb/
├── zkb.db              # Attachment metadata
└── cas/                # Content-addressed storage
    └── [blake3-hash]   # Actual file content
```

### Benefits
- **Deduplication**: Identical files stored once
- **Integrity**: BLAKE3 hash verifies content
- **Efficiency**: Fast retrieval by hash

## Referencing in Notes

After attaching a file, reference it in note content:

```markdown
## Attachments

See the attached research paper for details.

Related files:
- Research paper (attachment: abc123)
- Supporting data (attachment: def456)
```

## Workflow Examples

### Research Paper Workflow

```bash
# 1. Upload the paper
zkb attach upload paper.pdf

# 2. Create a source note
zkb note create "Paper: Machine Learning Ethics" --type source

# 3. Link attachment to note
zkb attach link <paper-id> paper-machine-learning-ethics

# 4. In the note, reference the attachment
# "See attached PDF for full text"
```

### Image Documentation

```bash
# Upload diagram
zkb attach upload architecture.png --note system-design

# Reference in note
# "See attached diagram for system architecture"
```

### Batch Upload

```bash
# Upload multiple files
for file in docs/*.pdf; do
  zkb attach upload "$file"
done
```

## JSON Output

```bash
# List as JSON
zkb --output json attach list

# Upload returns attachment info as JSON
zkb --output json attach upload file.pdf
```

## Tips

1. **Link Attachments**: Always link to relevant notes
2. **Use Descriptive Filenames**: Helps with organization
3. **Consider File Size**: Large files increase vault size
4. **Regular Cleanup**: Delete unused attachments
5. **Backup**: Include `.zkb/cas/` in backups
