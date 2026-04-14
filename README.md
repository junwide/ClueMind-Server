# ClueMind Server

[中文](./README_CN.md)

A lightweight HTTP API server for [ClueMind](https://github.com/junwide/ClueMind), providing Drop CRUD (material capture) for mobile clients and browser extensions.

Review and framework assembly are done on the desktop app. This server handles only remote material collection.

## Features

- Pure Rust, built on Axum 0.7
- SQLite storage with FTS5 full-text search
- Bearer Token auth with constant-time comparison (timing-attack resistant)
- 5 material types: text, URL, image, file, voice
- Multipart file upload with configurable size limit
- Configurable CORS (multi-origin support)
- Single binary deployment, no external dependencies

## Quick Start

### Build

```bash
cargo build --release
```

### Run

```bash
# Token is required
CLUEMIND_TOKEN=my-secret-token ./target/release/cluemind-server

# With custom config
CLUEMIND_HOST=0.0.0.0 \
CLUEMIND_PORT=3817 \
CLUEMIND_TOKEN=my-secret-token \
CLUEMIND_DATA_DIR=./data \
CLUEMIND_MAX_UPLOAD_SIZE=52428800 \
CLUEMIND_CORS_ORIGINS="https://app.example.com,chrome-extension://abc" \
./target/release/cluemind-server
```

Output on startup:

```
ClueMind Server v0.3.0 listening on 0.0.0.0:3817
Health check: http://0.0.0.0:3817/health
```

## Configuration

| Environment Variable | Default | Description |
|---------------------|---------|-------------|
| `CLUEMIND_HOST` | `0.0.0.0` | Listen address |
| `CLUEMIND_PORT` | `3817` | Listen port |
| `CLUEMIND_TOKEN` | *(required)* | Bearer Token for authentication |
| `CLUEMIND_DATA_DIR` | `./data` | Data storage directory |
| `CLUEMIND_MAX_UPLOAD_SIZE` | `52428800` (50MB) | Max upload size in bytes |
| `CLUEMIND_CORS_ORIGINS` | *(empty)* | Comma-separated allowed CORS origins. Empty = allow all (dev only) |

## API Endpoints

All endpoints except `/health` require the auth header:

```
Authorization: Bearer <your-token>
```

### Health Check

```
GET /health
```

No auth required. Response:

```json
{ "status": "ok", "version": "0.3.0" }
```

### Create Text Drop

```
POST /api/v1/drops/text
Content-Type: application/json

{ "text": "Some notes" }
```

### Create URL Drop

```
POST /api/v1/drops/url
Content-Type: application/json

{ "url": "https://example.com", "title": "Example Site" }
```

### Create Image Drop

```
POST /api/v1/drops/image
Content-Type: multipart/form-data

file: <image file>
ocr_text: <optional, OCR text>
```

### Create File Drop

```
POST /api/v1/drops/file
Content-Type: multipart/form-data

file: <any file>
file_type: <optional, MIME type>
```

### Create Voice Drop

```
POST /api/v1/drops/voice
Content-Type: multipart/form-data

file: <audio file>
transcription: <optional, transcribed text>
```

### Get Drop

```
GET /api/v1/drops/:id
```

### List Drops

```
GET /api/v1/drops?status=raw&limit=50&offset=0
```

Parameters:

| Parameter | Default | Description |
|-----------|---------|-------------|
| `status` | all | Filter by status: `raw` / `processed` / `archived` |
| `limit` | 50 | Items per page (max 200) |
| `offset` | 0 | Offset |

Response:

```json
{
  "items": [...],
  "total": 42,
  "limit": 50,
  "offset": 0
}
```

### Search Drops

```
GET /api/v1/drops/search?q=keyword&limit=50&offset=0
```

FTS5 prefix-match search across all drop content.

### Update Drop

```
PUT /api/v1/drops/:id
Content-Type: application/json

{
  "content": { ... },
  "metadata": { "tags": ["tag1"] },
  "status": "processed"
}
```

Only content, tags, and status are updatable.

### Delete Drop

```
DELETE /api/v1/drops/:id
```

Returns `204 No Content`.

## Error Responses

All errors follow a unified format:

```json
{
  "error": {
    "kind": "validation",
    "message": "Description of the error"
  }
}
```

| kind | HTTP Status | Description |
|------|-------------|-------------|
| `auth` | 401 | Authentication failed |
| `validation` | 422 | Invalid request parameters |
| `not_found` | 404 | Resource not found |
| `upload` | 400 | File upload error |
| `database` / `io` / `serialization` | 500 | Internal error (details hidden from client) |

## Data Model

### Drop

```json
{
  "id": "uuid",
  "content": { "type": "text", "text": "..." },
  "metadata": {
    "source": "manual",
    "tags": [],
    "relatedFrameworkIds": []
  },
  "createdAt": "2025-01-01T00:00:00Z",
  "updatedAt": "2025-01-01T00:00:00Z",
  "status": "raw"
}
```

### Content Types (tagged union)

| type | Fields |
|------|--------|
| `text` | `text` |
| `url` | `url`, `title` (optional) |
| `image` | `path`, `ocrText` (optional) |
| `file` | `path`, `fileType` |
| `voice` | `path`, `transcription` (optional) |

### Status

| Value | Description |
|-------|-------------|
| `raw` | Unprocessed material |
| `processed` | Processed |
| `archived` | Archived |

## Data Storage

```
data/
├── index.db              # SQLite database (with FTS index)
└── assets/
    ├── images/           # Image files
    ├── files/            # General files
    └── voice/            # Voice recordings
```

## Testing

```bash
cargo test        # Run all tests (unit + integration)
cargo clippy      # Lint check
```

The project includes 38 tests covering model serialization, database operations, and API endpoints.

## Tech Stack

| Component | Technology |
|-----------|------------|
| HTTP Framework | Axum 0.7 |
| Async Runtime | Tokio |
| Database | SQLite (rusqlite, bundled) |
| Full-text Search | FTS5 |
| Serialization | serde + serde_json |
| Auth | Bearer Token + subtle (constant-time comparison) |
| HTTP Middleware | tower-http (CORS, tracing) |

## License

Private
