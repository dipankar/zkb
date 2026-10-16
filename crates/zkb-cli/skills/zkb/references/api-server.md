# REST API Server

zkb includes a built-in HTTP REST API server for integration with other tools and applications.

## Starting the Server

```bash
# Default: localhost:3847
zkb -T my-kb serve

# Custom port
zkb -T my-kb serve --port 8080

# Bind to all interfaces (for network access)
zkb -T my-kb serve --bind 0.0.0.0

# Enable CORS for web clients
zkb -T my-kb serve --cors
```

## Base URL

Default: `http://localhost:3847/api`

## Authentication

Currently no authentication. Bind to localhost only in production environments.

## Response Format

All responses follow this structure:

### Success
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

### Error
```json
{
  "success": false,
  "error": {
    "message": "Note not found",
    "code": "NOT_FOUND"
  }
}
```

## Endpoints

### Health Check

```
GET /api/health
```

Returns server status.

### Notes

#### List Notes
```
GET /api/notes
GET /api/notes?limit=20&offset=0
GET /api/notes?note_type=permanent
GET /api/notes?tag=research
```

#### Create Note
```
POST /api/notes
Content-Type: application/json

{
  "title": "Note Title",
  "content": "Note content with [[links]]",
  "note_type": "permanent",
  "tags": ["tag1", "tag2"],
  "source_url": "https://example.com/paper",
  "source_authors": ["Alice Smith"]
}
```

#### Get Note
```
GET /api/notes/{slug}
```

#### Delete Note
```
DELETE /api/notes/{slug}
```

### Search

```
GET /api/search?q=query
GET /api/search?q=query&limit=10
GET /api/search?q=query&title_only=true
```

### Retrieve (Multi-hop Context)

```
GET /api/retrieve?q=query&limit=10
```

Returns search results expanded via link traversal for richer context.

### Stats

```
GET /api/stats
```

Returns vault statistics.

### Health Report

```
GET /api/health-report
```

Returns knowledge base quality score (0-100), orphan count, stale notes, and recommendations.

### Metrics

```
POST /api/metrics/compute
```

Recomputes graph metrics (PageRank, degree centrality) for all notes.

```
GET /api/notes/{slug}/metrics
```

Returns computed metrics for a specific note.

### Attachments

#### List Attachments
```
GET /api/attachments
GET /api/attachments?note={slug}
```

#### Upload Attachment
```
POST /api/attachments
Content-Type: multipart/form-data

file: <binary>
note: optional-note-slug
```

#### Get Attachment Metadata
```
GET /api/attachments/{id}
```

#### Download Attachment
```
GET /api/attachments/{id}/download
```

#### Delete Attachment
```
DELETE /api/attachments/{id}
```

### Research

#### Set Research Status
```
PUT /api/notes/{slug}/research-status
Content-Type: application/json

{
  "status": "reading"
}
```

Valid statuses: `unread`, `reading`, `processed`, `verified`

#### Get Citations
```
GET /api/notes/{slug}/citations
```

#### Get Citing Notes
```
GET /api/notes/{slug}/citing
```

#### Pipeline Statistics
```
GET /api/research/pipeline
```

### Synthesis

#### Synthesis Agenda
```
GET /api/synthesize/agenda
```

Returns gaps, transitive connections, stale notes, and exploration opportunities.

#### Semantic Gaps
```
GET /api/synthesize/gaps?min_tags=2
```

#### Random Walk
```
GET /api/synthesize/walk?steps=10&start=optional-slug
```

## Example Requests

### Create a Note (curl)

```bash
curl -X POST http://localhost:3847/api/notes \
  -H "Content-Type: application/json" \
  -d '{
    "title": "API Created Note",
    "content": "Created via REST API [[linked-note]]",
    "note_type": "permanent",
    "tags": ["api", "test"]
  }'
```

### Search Notes (curl)

```bash
curl "http://localhost:3847/api/search?q=knowledge&limit=10"
```

### Set Research Status (curl)

```bash
curl -X PUT http://localhost:3847/api/notes/my-source/research-status \
  -H "Content-Type: application/json" \
  -d '{"status": "reading"}'
```

### Upload Attachment (curl)

```bash
curl -X POST http://localhost:3847/api/attachments \
  -F "file=@paper.pdf" \
  -F "note=my-literature-note"
```

## MCP Server

zkb also provides an MCP (Model Context Protocol) server for direct AI agent integration. See `mcp-server.md` for details.

```bash
# Start MCP server on stdio
zkb mcp

# With specific root directory
zkb mcp --root ~/.zkb
```

The MCP server exposes the same operations as tools that AI agents (like Claude Desktop) can call directly, without going through the REST API.

## Integration Examples

### Python

```python
import requests

BASE_URL = "http://localhost:3847/api"

# Create note
response = requests.post(f"{BASE_URL}/notes", json={
    "title": "Python Note",
    "content": "Created from Python",
    "note_type": "fleeting"
})
note = response.json()["data"]

# Search
results = requests.get(f"{BASE_URL}/search", params={"q": "Python"}).json()
```

### JavaScript

```javascript
const BASE_URL = 'http://localhost:3847/api';

// Create note
const response = await fetch(`${BASE_URL}/notes`, {
  method: 'POST',
  headers: { 'Content-Type': 'application/json' },
  body: JSON.stringify({
    title: 'JS Note',
    content: 'Created from JavaScript',
    note_type: 'fleeting'
  })
});
const note = await response.json();

// Search
const results = await fetch(`${BASE_URL}/search?q=JavaScript`).then(r => r.json());
```

## Tips

1. **Use CORS**: Enable `--cors` for web applications
2. **Localhost Only**: Don't expose to network without auth
3. **JSON Responses**: All endpoints return JSON
4. **Pagination**: Use `limit` and `offset` for large results
5. **Error Handling**: Check `success` field in responses
6. **MCP for AI**: Use `zkb mcp` for AI agent integration instead of REST
