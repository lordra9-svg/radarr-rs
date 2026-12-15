# radarr-rs

A movie automation server written in Rust, inspired by Radarr. The project is
MIT licensed and intentionally starts with a small, testable core: movies, a
SQLite database, TMDB metadata lookup, and a versioned HTTP API.

Metadata uses **TMDB** by default through a replaceable provider trait. Supply
a TMDB v3 API key or v4 read access token with `RADARR_RS_TMDB_API_KEY`.
Without a key the provider reports `configured: false` and metadata calls
return `not_implemented`. Set `RADARR_RS_METADATA_PROVIDER=none` to disable
metadata entirely.

All `/api/v1` routes except `auth/status`, `auth/setup`, `auth/login` and
`auth/logout` require authentication: either a session cookie from
`POST /api/v1/auth/login` or an `X-Api-Key` header. On a fresh database, call
`POST /api/v1/auth/setup` once to create the first user. The API key is
generated on first use and logged.

## Status

Implemented:

- Axum HTTP server with tracing and authentication middleware
- SQLite storage with migrations
- Movie CRUD (TMDB id, title, original title, sort title, year, overview, studio, runtime, genres, monitored, minimum availability, quality profile id)
- System status and health endpoints
- Empty queue endpoints
- TMDB metadata provider (search, movie details) behind a provider trait, with an unconfigured fallback
- Naming helpers: escaped braces, case-insensitive tokens, apostrophe-stripped search fallback, 255-byte truncation
- Video container classification (MKV/M2TS/TS, MP4/M4V/MOV, AVI/WMV)
- URL path resolution with dot segments, Unicode-normalized path comparison and absolute library path validation
- Session-cookie and API-key authentication with first-run setup
- Integration tests covering the API

Planned:

- Radarr v3-compatible API surface
- Alternative metadata providers behind the same trait
- Indexers and download clients
- Import pipeline and file organization
- Quality and metadata profiles
- Scheduler and task queue

## Run

```bash
cargo run
```

Defaults:

- Listen: `0.0.0.0:7878`
- Database: `sqlite://data/radarr-rs.db?mode=rwc`

Environment:

| Variable | Default |
|---|---|
| `RADARR_RS_HOST` | `0.0.0.0` |
| `RADARR_RS_PORT` | `7878` |
| `RADARR_RS_DATABASE_URL` | `sqlite://data/radarr-rs.db?mode=rwc` |
| `RADARR_RS_METADATA_PROVIDER` | `tmdb` (`none` disables metadata) |
| `RADARR_RS_TMDB_API_KEY` | unset (required for TMDB lookups) |
| `RADARR_RS_TMDB_URL` | `https://api.themoviedb.org/3` |
| `RADARR_RS_API_KEY` | generated on first use and stored in the database |
| `RADARR_RS_SECURE_COOKIES` | `false` (set `true` behind HTTPS) |

## API

```text
GET    /health

POST   /api/v1/auth/setup
POST   /api/v1/auth/login
POST   /api/v1/auth/logout
GET    /api/v1/auth/status
GET    /api/v1/auth/me

GET    /api/v1/system/status
GET    /api/v1/system/health

GET    /api/v1/movie
POST   /api/v1/movie
GET    /api/v1/movie/{id}
PUT    /api/v1/movie/{id}
DELETE /api/v1/movie/{id}

GET    /api/v1/metadata/status
GET    /api/v1/metadata/search?q=...
GET    /api/v1/metadata/movie/{tmdbId}

GET    /api/v1/queue
```

Example:

```bash
curl -X POST http://localhost:7878/api/v1/auth/setup \
  -H 'content-type: application/json' \
  -d '{"username":"admin","password":"a-long-password"}'

curl -X POST http://localhost:7878/api/v1/movie \
  -H 'x-api-key: <key>' \
  -H 'content-type: application/json' \
  -d '{"tmdbId":603,"title":"The Matrix","year":1999,"runtime":136}'
```

## Static musl build

```bash
rustup target add x86_64-unknown-linux-musl
MUSL_CC=/path/to/x86_64-linux-musl-gcc ./scripts/build-musl.sh
```

The result is a static-pie binary at
`target/x86_64-unknown-linux-musl/release/radarr-rs`. On distributions with
`musl-tools`, `MUSL_CC=musl-gcc`.

## Test

```bash
cargo test
```

## Architecture

```text
HTTP (Axum)  ->  services  ->  repository traits  ->  SQLite implementation
```

- **API** handlers only translate HTTP to service calls and DTOs. They contain no SQL.
- **Services** hold domain rules: validation, sort titles, timestamps.
- **Repositories** are traits. `repositories/sqlite` is one implementation; a Postgres or in-memory implementation only needs new repository types and a new bootstrap function.
- **AppState** holds service objects, not a database pool.
- `bootstrap::sqlite_state` is the composition root that wires SQLite repositories into services.
- **Metadata** is a provider trait; TMDB is the default implementation and other providers can be added without changing services or API handlers.

## Layout

```text
src/
  api/             HTTP handlers, routing and request DTOs
  bootstrap.rs     composition root (SQLite state)
  config.rs        environment configuration
  db.rs            SQLite pool and migrations
  error.rs         API error mapping
  media.rs         movie container helpers
  metadata/        provider trait, TMDB provider and unconfigured stub
  models.rs        domain/output models
  naming.rs        naming pattern and filename helpers
  paths.rs         path validation and Unicode comparison
  repositories/    repository traits + SQLite implementation
  services/        domain services (no HTTP, no SQL)
  state.rs         AppState built from services
  url.rs           URL path helpers
migrations/        SQLite schema
tests/             HTTP integration tests
```
