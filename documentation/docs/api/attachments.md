# Attachments API

Endpoints for managing file attachments.

## List Attachments

`GET /api/attachments`

List all attachments.

### Query Parameters

| Parameter | Type | Description | Default |
|-----------|------|-------------|---------|
| `limit` | int | Maximum results | 20 |
| `offset` | int | Skip N results | 0 |

### Response

```json
{
  "success": true,
  "data": [
    {
      "id": "01HXYZ123456789ABCDEF",
      "filename": "paper.pdf",
      "mime_type": "application/pdf",
      "size_bytes": 1258291,
      "note_id": "01HXYZ...",
      "created_at": "2024-01-15T10:30:00Z"
    }
  ]
}
```

### Example

```bash
curl http://localhost:3847/api/attachments
```

---

## Upload Attachment

`POST /api/attachments`

Upload a file as an attachment.

### Query Parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `filename` | string | Yes | Original filename |
| `note_id` | string | No | Link to note |
| `mime_type` | string | No | MIME type (auto-detected if omitted) |

### Request Body

Raw file bytes.

### Response

```json
{
  "success": true,
  "data": {
    "id": "01HXYZ123456789ABCDEF",
    "filename": "paper.pdf",
    "mime_type": "application/pdf",
    "size_bytes": 1258291,
    "note_id": null,
    "created_at": "2024-01-15T10:30:00Z"
  }
}
```

### Example

```bash
# Upload file
curl -X POST "http://localhost:3847/api/attachments?filename=paper.pdf" \
  --data-binary @paper.pdf

# Upload and link to note
curl -X POST "http://localhost:3847/api/attachments?filename=diagram.png&note_id=my-note" \
  --data-binary @diagram.png

# With explicit MIME type
curl -X POST "http://localhost:3847/api/attachments?filename=data.bin&mime_type=application/octet-stream" \
  --data-binary @data.bin
```

---

## Get Attachment

`GET /api/attachments/:id`

Get attachment metadata (not file content).

### Path Parameters

| Parameter | Description |
|-----------|-------------|
| `id` | Attachment ID |

### Response

```json
{
  "success": true,
  "data": {
    "id": "01HXYZ123456789ABCDEF",
    "filename": "paper.pdf",
    "mime_type": "application/pdf",
    "size_bytes": 1258291,
    "note_id": "01HXYZ...",
    "created_at": "2024-01-15T10:30:00Z"
  }
}
```

### Example

```bash
curl http://localhost:3847/api/attachments/01HXYZ123456789ABCDEF
```

---

## Download Attachment

`GET /api/attachments/:id/download`

Download the attachment file content.

### Path Parameters

| Parameter | Description |
|-----------|-------------|
| `id` | Attachment ID |

### Response

Raw file bytes with appropriate status code.

### Example

```bash
# Download to file
curl -o paper.pdf http://localhost:3847/api/attachments/01HXYZ.../download

# Stream to stdout
curl http://localhost:3847/api/attachments/01HXYZ.../download > output.pdf
```

---

## Delete Attachment

`DELETE /api/attachments/:id`

Delete an attachment.

### Path Parameters

| Parameter | Description |
|-----------|-------------|
| `id` | Attachment ID |

### Response

```json
{
  "success": true,
  "data": true
}
```

### Example

```bash
curl -X DELETE http://localhost:3847/api/attachments/01HXYZ123456789ABCDEF
```

---

## Link Attachment to Note

`PUT /api/attachments/:id/link`

Associate an attachment with a note.

### Path Parameters

| Parameter | Description |
|-----------|-------------|
| `id` | Attachment ID |

### Request Body

```json
{
  "note_id": "01HXYZ..."
}
```

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `note_id` | string | Yes | Note ID or slug |

### Response

```json
{
  "success": true,
  "data": true
}
```

### Example

```bash
curl -X PUT http://localhost:3847/api/attachments/01HXYZ.../link \
  -H "Content-Type: application/json" \
  -d '{"note_id": "my-note"}'
```

---

## Get Note Attachments

`GET /api/notes/:id/attachments`

List attachments linked to a specific note.

### Path Parameters

| Parameter | Description |
|-----------|-------------|
| `id` | Note ID or slug |

### Response

```json
{
  "success": true,
  "data": [
    {
      "id": "01HXYZ123456789ABCDEF",
      "filename": "diagram.png",
      "mime_type": "image/png",
      "size_bytes": 45678,
      "note_id": "01HXYZ...",
      "created_at": "2024-01-15T10:30:00Z"
    }
  ]
}
```

### Example

```bash
curl http://localhost:3847/api/notes/my-note/attachments
```

---

## Response Fields

### Attachment Object

| Field | Type | Description |
|-------|------|-------------|
| `id` | string | Unique attachment ID |
| `filename` | string | Original filename |
| `mime_type` | string | MIME type (may be null) |
| `size_bytes` | int | File size in bytes |
| `note_id` | string | Linked note ID (may be null) |
| `created_at` | string | Creation timestamp (ISO 8601) |

## JavaScript Example

```javascript
// Upload a file
async function uploadAttachment(file, noteId = null) {
  const params = new URLSearchParams({ filename: file.name });
  if (noteId) params.set('note_id', noteId);

  const response = await fetch(`/api/attachments?${params}`, {
    method: 'POST',
    body: file
  });

  return response.json();
}

// List note attachments
async function getNoteAttachments(noteId) {
  const response = await fetch(`/api/notes/${noteId}/attachments`);
  return response.json();
}

// Download attachment
async function downloadAttachment(id, filename) {
  const response = await fetch(`/api/attachments/${id}/download`);
  const blob = await response.blob();

  // Trigger download
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = filename;
  a.click();
}
```
