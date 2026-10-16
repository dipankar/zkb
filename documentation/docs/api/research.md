# Research API

Endpoints for research workflow management.

## Set Research Status

`PUT /api/notes/:id/research-status`

Set the research status for a note.

### Path Parameters

| Parameter | Description |
|-----------|-------------|
| `id` | Note ID or slug |

### Request Body

```json
{
  "status": "reading"
}
```

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `status` | string | Yes | Status: `unread`, `reading`, `processed`, `verified` |

### Status Values

| Status | Description |
|--------|-------------|
| `unread` | Not yet started |
| `reading` | Currently reading |
| `processed` | Read and notes taken |
| `verified` | Cross-checked, high confidence |

### Response

```json
{
  "success": true,
  "data": {
    "research_status": "reading",
    "archived": false,
    "source": {
      "url": null,
      "authors": [],
      "date": null,
      "confidence": null,
      "reliability": null,
      "doi": null,
      "publisher": null
    }
  }
}
```

### Example

```bash
curl -X PUT http://localhost:3847/api/notes/smith2024/research-status \
  -H "Content-Type: application/json" \
  -d '{"status": "reading"}'
```

---

## Get Citations

`GET /api/notes/:id/citations`

Get outgoing citations from a note (notes this note cites).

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
      "target_slug": "smith2024",
      "target_title": "Smith 2024 Paper",
      "link_text": "Smith's work",
      "context": "As demonstrated in [[^smith2024|Smith's work]]...",
      "line_number": 15,
      "resolved": true
    }
  ]
}
```

### Response Fields

| Field | Type | Description |
|-------|------|-------------|
| `target_slug` | string | Cited note slug |
| `target_title` | string | Cited note title (null if unresolved) |
| `link_text` | string | Display text in citation |
| `context` | string | Surrounding text |
| `line_number` | int | Line number in source note |
| `resolved` | bool | Whether the target note exists |

### Example

```bash
curl http://localhost:3847/api/notes/my-analysis/citations
```

---

## Get Citing Notes

`GET /api/notes/:id/citing`

Get notes that cite this note (incoming citations).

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
      "source_id": "01HXYZ123456789ABCDEF",
      "source_slug": "literature-review",
      "source_title": "Literature Review",
      "context": "According to [[^smith2024]]...",
      "line_number": 42
    }
  ]
}
```

### Response Fields

| Field | Type | Description |
|-------|------|-------------|
| `source_id` | string | Citing note ID |
| `source_slug` | string | Citing note slug |
| `source_title` | string | Citing note title |
| `context` | string | Surrounding text |
| `line_number` | int | Line number of citation |

### Example

```bash
curl http://localhost:3847/api/notes/smith2024/citing
```

---

## Set Source Metadata

`PUT /api/notes/:id/source-meta`

Set bibliographic metadata for a source note.

### Path Parameters

| Parameter | Description |
|-----------|-------------|
| `id` | Note ID or slug |

### Request Body

```json
{
  "url": "https://example.com/paper.pdf",
  "authors": ["Jane Smith", "John Doe"],
  "date": "2024-03",
  "confidence": 4,
  "reliability": 5,
  "doi": "10.1234/example",
  "publisher": "Academic Press"
}
```

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `url` | string | No | Source URL |
| `authors` | array | No | Author names |
| `date` | string | No | Publication date |
| `confidence` | int | No | Confidence score (1-5) |
| `reliability` | int | No | Reliability score (1-5) |
| `doi` | string | No | Digital Object Identifier |
| `publisher` | string | No | Publisher name |

### Response

```json
{
  "success": true,
  "data": {
    "url": "https://example.com/paper.pdf",
    "authors": ["Jane Smith", "John Doe"],
    "date": "2024-03",
    "confidence": 4,
    "reliability": 5,
    "doi": "10.1234/example",
    "publisher": "Academic Press"
  }
}
```

### Example

```bash
curl -X PUT http://localhost:3847/api/notes/smith2024/source-meta \
  -H "Content-Type: application/json" \
  -d '{
    "url": "https://example.com/paper.pdf",
    "authors": ["Jane Smith"],
    "date": "2024",
    "confidence": 4
  }'
```

---

## Research Pipeline

`GET /api/research/pipeline`

Get pipeline statistics showing notes at each research stage.

### Response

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

### Example

```bash
curl http://localhost:3847/api/research/pipeline
```

---

## List Research Notes

`GET /api/research/notes`

List notes filtered by research status.

### Query Parameters

| Parameter | Type | Description | Default |
|-----------|------|-------------|---------|
| `status` | string | Filter by status | `unread` |
| `archived` | bool | Show archived notes | false |

### Status Values

- `unread`
- `reading`
- `processed`
- `verified`

### Response

```json
{
  "success": true,
  "data": [
    {
      "id": "01HXYZ123456789ABCDEF",
      "title": "Smith 2024",
      "slug": "smith2024",
      "note_type": "literature",
      "tags": ["research"],
      "created_at": "2024-01-15T10:30:00Z",
      "updated_at": "2024-01-15T14:45:00Z"
    }
  ]
}
```

### Examples

```bash
# List unread (default)
curl http://localhost:3847/api/research/notes

# List by status
curl "http://localhost:3847/api/research/notes?status=reading"

# List archived
curl "http://localhost:3847/api/research/notes?archived=true"
```

---

## JavaScript Example

```javascript
// Set research status
async function setStatus(noteId, status) {
  const response = await fetch(`/api/notes/${noteId}/research-status`, {
    method: 'PUT',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ status })
  });
  return response.json();
}

// Get pipeline stats
async function getPipelineStats() {
  const response = await fetch('/api/research/pipeline');
  const { data } = await response.json();
  return data;
}

// Set source metadata
async function setSourceMeta(noteId, metadata) {
  const response = await fetch(`/api/notes/${noteId}/source-meta`, {
    method: 'PUT',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(metadata)
  });
  return response.json();
}

// Get citations from a note
async function getCitations(noteId) {
  const response = await fetch(`/api/notes/${noteId}/citations`);
  const { data } = await response.json();
  return data;
}

// Example workflow
async function processSource(noteId) {
  // Start reading
  await setStatus(noteId, 'reading');

  // Later, mark as processed
  await setStatus(noteId, 'processed');

  // After verification
  await setStatus(noteId, 'verified');
}
```

---

## Workflow Example

### 1. Add a Source

```bash
# Create source note
curl -X POST http://localhost:3847/api/notes \
  -H "Content-Type: application/json" \
  -d '{
    "title": "Smith 2024",
    "content": "# Smith 2024\n\nPaper on knowledge graphs.",
    "note_type": "literature"
  }'
```

### 2. Set Metadata

```bash
curl -X PUT http://localhost:3847/api/notes/smith2024/source-meta \
  -H "Content-Type: application/json" \
  -d '{
    "authors": ["Jane Smith"],
    "date": "2024",
    "url": "https://example.com/paper"
  }'
```

### 3. Track Progress

```bash
# Start reading
curl -X PUT http://localhost:3847/api/notes/smith2024/research-status \
  -H "Content-Type: application/json" \
  -d '{"status": "reading"}'
```

### 4. Create Literature Note

```bash
curl -X POST http://localhost:3847/api/notes \
  -H "Content-Type: application/json" \
  -d '{
    "title": "Smith 2024 Notes",
    "content": "Key ideas from [[^smith2024]]:\n\n- Point one\n- Point two",
    "note_type": "literature"
  }'
```

### 5. Check Pipeline

```bash
curl http://localhost:3847/api/research/pipeline | jq
```
