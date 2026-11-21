# Attachments

Store and manage files attached to notes in your knowledge base.

## Uploading Files

```bash
# Upload a file
zkb -T my-kb attach upload paper.pdf

# Upload and link to a note
zkb -T my-kb attach upload diagram.png --note my-note-slug

# Specify MIME type (auto-detected if not specified)
zkb -T my-kb attach upload data.bin --mime-type application/octet-stream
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
zkb -T my-kb attach list

# Filter by note
zkb -T my-kb attach list --note my-note-slug

# Limit results
zkb -T my-kb attach list --limit 20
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
# Download to current directory (original filename)
zkb -T my-kb attach download <attachment-id>

# Download to specific destination
zkb -T my-kb attach download <attachment-id> --dest ./downloads/

# Download with custom filename
zkb -T my-kb attach download <attachment-id> --dest ./paper.pdf
```

## Linking Attachments

```bash
# Link existing attachment to a note
zkb -T my-kb attach link <attachment-id> my-note-slug

# Unlink attachment from its note
zkb -T my-kb attach unlink <attachment-id>
```

### Link Behavior
- An attachment can be linked to one note
- Unlinking doesn't delete the attachment
- Deleting a note doesn't delete attachments

## Deleting Attachments

```bash
# Delete with confirmation prompt
zkb -T my-kb attach delete <attachment-id>

# Force delete (no confirmation)
zkb -T my-kb attach delete <attachment-id> --force
```

## Storage Architecture

Attachments are stored in a pack file alongside the SQLite database:

```
~/.zkb/tenants/<tenant>/
  .zkb/
    zkb.db              # All metadata (notes, links, attachment records)
    attachments.pack    # Binary pack file for attachment data
    config.toml         # Vault configuration
```

### How It Works
- **Pack file**: Append-only binary format for storing attachment data
- **BLAKE3 hashing**: Each entry is content-addressed with a BLAKE3 hash
- **Deduplication**: Identical files are stored once (same hash)
- **Integrity**: Hashes verify content has not been corrupted
- **Compaction**: Pack file can be compacted to reclaim space from deleted entries

### Single-File Portability
The entire knowledge base (notes, links, attachments) lives in two files: `zkb.db` (SQLite) and `attachments.pack`. This makes backup and migration straightforward.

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
# 1. Create a literature note with source metadata
zkb -T my-kb note create "Paper: Machine Learning Ethics" --note-type literature \
  --source-url "https://example.com/paper.pdf" \
  --source-authors "Alice Smith"

# 2. Upload the paper and link to the note
zkb -T my-kb attach upload paper.pdf --note paper-machine-learning-ethics

# 3. In the note, reference the attachment
# "See attached PDF for full text"
```

### Image Documentation

```bash
# Upload diagram linked to a note
zkb -T my-kb attach upload architecture.png --note system-design

# Reference in note
# "See attached diagram for system architecture"
```

### Batch Upload

```bash
# Upload multiple files
for file in docs/*.pdf; do
  zkb -T my-kb attach upload "$file"
done
```

## JSON Output

```bash
# List as JSON
zkb -T my-kb -o json attach list

# Upload returns attachment info as JSON
zkb -T my-kb -o json attach upload file.pdf
```

## Tips

1. **Link Attachments**: Always link to relevant notes
2. **Use Descriptive Filenames**: Helps with organization
3. **Consider File Size**: Large files increase pack file size
4. **Regular Cleanup**: Delete unused attachments
5. **Backup**: The pack file is included in `zkb backup create`
