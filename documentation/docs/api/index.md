# API Overview

zkb provides a REST API for programmatic access to your knowledge base.

## Starting the Server

```bash
zkb serve [OPTIONS]
```

| Option | Description | Default |
|--------|-------------|---------|
| `--port <PORT>` | Port to listen on | 3847 |
| `--bind <ADDR>` | Address to bind | 127.0.0.1 |
| `--cors` | Enable CORS headers | disabled |

```bash
# Default
zkb serve

# Custom port
zkb serve --port 8080

# External access with CORS
zkb serve --bind 0.0.0.0 --cors
```

## Base URL

```
http://localhost:3847/api
```

## Response Format

All endpoints return JSON responses with a consistent structure:

### Success Response

```json
{
  "success": true,
  "data": { ... },
  "meta": {
    "total": 100,
    "limit": 20,
    "offset": 0,
    "has_more": true
  }
}
```

### Error Response

```json
{
  "success": false,
  "error": {
    "code": "not_found",
    "message": "Note not found"
  }
}
```

## Endpoints Summary

### Core

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/health` | Health check |
| GET | `/api/stats` | Vault statistics |
| GET | `/api/search` | Full-text search |

### Notes

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/notes` | List notes |
| POST | `/api/notes` | Create note |
| GET | `/api/notes/:id` | Get note |
| DELETE | `/api/notes/:id` | Delete note |

### Attachments

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/attachments` | List attachments |
| POST | `/api/attachments` | Upload attachment |
| GET | `/api/attachments/:id` | Get attachment metadata |
| GET | `/api/attachments/:id/download` | Download attachment |
| DELETE | `/api/attachments/:id` | Delete attachment |
| PUT | `/api/attachments/:id/link` | Link to note |
| GET | `/api/notes/:id/attachments` | Note attachments |

### Research

| Method | Endpoint | Description |
|--------|----------|-------------|
| PUT | `/api/notes/:id/research-status` | Set research status |
| GET | `/api/notes/:id/citations` | Get citations from note |
| GET | `/api/notes/:id/citing` | Get notes citing this |
| PUT | `/api/notes/:id/source-meta` | Set source metadata |
| GET | `/api/research/pipeline` | Pipeline statistics |
| GET | `/api/research/notes` | List by status |

## Pagination

List endpoints support pagination:

| Parameter | Description | Default |
|-----------|-------------|---------|
| `limit` | Maximum results | 20 |
| `offset` | Skip N results | 0 |

```bash
# First page
curl "http://localhost:3847/api/notes?limit=20&offset=0"

# Second page
curl "http://localhost:3847/api/notes?limit=20&offset=20"
```

Response includes pagination metadata:

```json
{
  "success": true,
  "data": [...],
  "meta": {
    "total": 156,
    "limit": 20,
    "offset": 20,
    "has_more": true
  }
}
```

## Health Check

```bash
curl http://localhost:3847/api/health
```

```json
{
  "success": true,
  "data": {
    "status": "ok"
  }
}
```

## Statistics

```bash
curl http://localhost:3847/api/stats
```

```json
{
  "success": true,
  "data": {
    "note_count": 156,
    "link_count": 423,
    "tag_count": 28,
    "template_count": 5,
    "sequence_count": 0,
    "storage_bytes": 13003571
  }
}
```

## Search

```bash
curl "http://localhost:3847/api/search?q=zettelkasten&limit=10"
```

### Query Parameters

| Parameter | Description | Default |
|-----------|-------------|---------|
| `q` | Search query (required) | - |
| `title_only` | Search titles only | false |
| `tag` | Filter by tag | - |
| `limit` | Maximum results | 20 |
| `offset` | Skip N results | 0 |

### Response

```json
{
  "success": true,
  "data": [
    {
      "id": "01HXYZ...",
      "title": "What is Zettelkasten",
      "slug": "what-is-zettelkasten",
      "snippet": "The **Zettelkasten** method is a personal...",
      "score": 0.95,
      "tags": ["methodology", "pkm"]
    }
  ],
  "meta": {
    "total": 5,
    "limit": 10,
    "offset": 0,
    "has_more": false
  }
}
```

## Error Codes

| HTTP Code | Meaning |
|-----------|---------|
| 200 | Success |
| 400 | Bad request (invalid parameters) |
| 404 | Resource not found |
| 500 | Internal server error |

## Using with curl

```bash
# List notes
curl http://localhost:3847/api/notes | jq

# Create note
curl -X POST http://localhost:3847/api/notes \
  -H "Content-Type: application/json" \
  -d '{"title": "New Note", "content": "Content here", "note_type": "permanent"}'

# Get note
curl http://localhost:3847/api/notes/my-note-slug | jq

# Search
curl "http://localhost:3847/api/search?q=keyword" | jq
```

## Using with JavaScript

```javascript
// List notes
const response = await fetch('http://localhost:3847/api/notes');
const { data, meta } = await response.json();

// Create note
await fetch('http://localhost:3847/api/notes', {
  method: 'POST',
  headers: { 'Content-Type': 'application/json' },
  body: JSON.stringify({
    title: 'New Note',
    content: 'Content here',
    note_type: 'permanent'
  })
});
```
