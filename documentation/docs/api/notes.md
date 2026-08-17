# Notes API

Endpoints for managing notes.

## List Notes

`GET /api/notes`

List all notes with optional filtering and pagination.

### Query Parameters

| Parameter | Type | Description | Default |
|-----------|------|-------------|---------|
| `limit` | int | Maximum results | 20 |
| `offset` | int | Skip N results | 0 |
| `note_type` | string | Filter by type | - |
| `tag` | string | Filter by tag | - |
| `sort` | string | Sort order: `updated`, `created`, `title` | `updated` |

### Response

```json
{
  "success": true,
  "data": [
    {
      "id": "01HXYZ123456789ABCDEF",
      "title": "My Note",
      "slug": "my-note",
      "note_type": "permanent",
      "tags": ["productivity", "ideas"],
      "created_at": "2024-01-15T10:30:00Z",
      "updated_at": "2024-01-15T14:45:00Z"
    }
  ],
  "meta": {
    "total": 156,
    "limit": 20,
    "offset": 0,
    "has_more": true
  }
}
```

### Examples

```bash
# List all notes
curl http://localhost:3847/api/notes

# Filter by type
curl "http://localhost:3847/api/notes?note_type=fleeting"

# Filter by tag
curl "http://localhost:3847/api/notes?tag=productivity"

# Sort by title
curl "http://localhost:3847/api/notes?sort=title"

# Paginate
curl "http://localhost:3847/api/notes?limit=10&offset=20"
```

---

## Create Note

`POST /api/notes`

Create a new note.

### Request Body

```json
{
  "title": "Note Title",
  "content": "Note content with [[links]]",
  "tags": ["tag1", "tag2"],
  "note_type": "permanent"
}
```

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `title` | string | Yes | Note title |
| `content` | string | Yes | Markdown content |
| `tags` | array | No | Tag list |
| `note_type` | string | No | Note type (default: `permanent`) |

### Note Types

- `permanent` - Core knowledge notes
- `fleeting` - Quick captures
- `literature` - Notes about sources
- `hub` - Index notes
- `analysis` - Synthesis notes
- `source` - Reference metadata

### Response

```json
{
  "success": true,
  "data": {
    "id": "01HXYZ123456789ABCDEF",
    "title": "Note Title",
    "slug": "note-title",
    "note_type": "permanent",
    "tags": ["tag1", "tag2"],
    "created_at": "2024-01-15T10:30:00Z",
    "updated_at": "2024-01-15T10:30:00Z"
  }
}
```

### Example

```bash
curl -X POST http://localhost:3847/api/notes \
  -H "Content-Type: application/json" \
  -d '{
    "title": "New Idea",
    "content": "This relates to [[other-note]].",
    "tags": ["ideas"],
    "note_type": "fleeting"
  }'
```

---

## Get Note

`GET /api/notes/:id`

Get a single note by ID or slug.

### Path Parameters

| Parameter | Description |
|-----------|-------------|
| `id` | Note ID or slug |

### Response

```json
{
  "success": true,
  "data": {
    "id": "01HXYZ123456789ABCDEF",
    "title": "My Note",
    "slug": "my-note",
    "content": "Note content with [[links]] and references [[^source]].",
    "note_type": "permanent",
    "tags": ["productivity"],
    "outgoing_links": [
      {
        "target_slug": "links",
        "target_title": "Links Note",
        "display_text": null,
        "exists": true
      }
    ],
    "backlinks": [
      {
        "source_id": "01HXYZ...",
        "source_slug": "other-note",
        "source_title": "Other Note",
        "context": "...relates to [[my-note]]..."
      }
    ],
    "created_at": "2024-01-15T10:30:00Z",
    "updated_at": "2024-01-15T14:45:00Z"
  }
}
```

### Response Fields

| Field | Description |
|-------|-------------|
| `id` | Unique note ID (ULID) |
| `title` | Note title |
| `slug` | URL-friendly identifier |
| `content` | Full markdown content |
| `note_type` | Note type |
| `tags` | Array of tag names |
| `outgoing_links` | Links from this note |
| `backlinks` | Links to this note |
| `created_at` | Creation timestamp |
| `updated_at` | Last modification timestamp |

### Link Info

```json
{
  "target_slug": "target-note",
  "target_title": "Target Note Title",
  "display_text": "custom text",
  "exists": true
}
```

### Backlink Info

```json
{
  "source_id": "01HXYZ...",
  "source_slug": "source-note",
  "source_title": "Source Note Title",
  "context": "...surrounding text with [[my-note]]..."
}
```

### Examples

```bash
# By slug
curl http://localhost:3847/api/notes/my-note

# By ID
curl http://localhost:3847/api/notes/01HXYZ123456789ABCDEF
```

---

## Delete Note

`DELETE /api/notes/:id`

Delete a note.

### Path Parameters

| Parameter | Description |
|-----------|-------------|
| `id` | Note ID or slug |

### Response

```json
{
  "success": true,
  "data": true
}
```

### Error Response (Not Found)

HTTP 404:

```json
{
  "success": false,
  "error": {
    "code": "not_found",
    "message": "Note not found"
  }
}
```

### Example

```bash
curl -X DELETE http://localhost:3847/api/notes/my-note
```

!!! warning
    Deleting a note may leave broken links in other notes that referenced it.

---

## Working with Links

Links in content are automatically parsed and tracked:

```json
{
  "content": "See [[other-note]] and [[source|custom text]]."
}
```

Outgoing links are included in the note response:

```json
{
  "outgoing_links": [
    {
      "target_slug": "other-note",
      "display_text": null,
      "exists": true
    },
    {
      "target_slug": "source",
      "display_text": "custom text",
      "exists": true
    }
  ]
}
```

## Working with Tags

Tags in content (`#tag`) are extracted and indexed:

```json
{
  "content": "This is about #productivity and #writing."
}
```

Tags appear in the response:

```json
{
  "tags": ["productivity", "writing"]
}
```
