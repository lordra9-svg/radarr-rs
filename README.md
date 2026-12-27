# radarr-rs

A movie automation server written in Rust, inspired by Radarr. The project is
MIT licensed and intentionally starts with a small, testable core: movies, a
SQLite database, TMDB metadata lookup, and a versioned HTTP API.

The public API targets **Radarr v3 compatibility** under `/api/v3`.
Implemented so far:

- `GET /api/v3/system/status` (Radarr `SystemResource` shape)
- `GET /api/v3/movie` (optional `tmdbId` filter) and `POST /api/v3/movie`
- `GET /api/v3/movie/{id}`, `PUT /api/v3/movie/{id}`, `DELETE /api/v3/movie/{id}`
- `GET /api/v3/movie/lookup?term=...` and `GET /api/v3/movie/lookup/tmdb?tmdbId=...`
- `GET /api/v3/indexer`, `POST /api/v3/indexer`, `GET /api/v3/indexer/{id}`,
  `PUT /api/v3/indexer/{id}`, `DELETE /api/v3/indexer/{id}`
- `GET /api/v3/indexer/schema` and `POST /api/v3/indexer/test` (Newznab/Torznab templates, validation without persistence)
- `GET /api/v3/queue` (empty Radarr paging envelope)
- Radarr v3 style `MovieResource` and `IndexerResource` responses, validation failure arrays, and masked secret fields (secret-like names, including `_`/`-` variants, with any non-empty value)

First-run setup and session auth are radarr-rs extensions under
`/api/v3/auth`: `status`, `setup`, `login`, `logout`, and `me`. All other
`/api/v3` routes require either a session cookie or an `X-Api-Key` header.
On a fresh database, call `POST /api/v3/auth/setup` once to create the first
user. The API key is generated on first use and logged.

Metadata uses **TMDB** by default through a replaceable provider trait. Supply
a TMDB v3 API key or v4 read access token with `RADARR_RS_TMDB_API_KEY`.
Without a key the provider reports itself as unconfigured and lookup calls
return `501 Not Implemented`. Set `RADARR_RS_METADATA_PROVIDER=none` to
disable metadata entirely.

## Status

Implemented:

- Axum HTTP server with tracing and authentication middleware
- SQLite storage with migrations
- Radarr v3-compatible movie CRUD with `MovieResource`, validation arrays, 201/202 status codes and lookup resources
- Prowlarr-style provider indexer CRUD with `IndexerResource`, schema templates, validation-only test endpoint and masked secrets
- System status resource compatible with Radarr v3
- TMDB metadata provider (search, movie details including IMDb id) behind a provider trait, with an unconfigured fallback
- Naming helpers: escaped braces, case-insensitive tokens, apostrophe-stripped search fallback, scene-search normalization (elision apostrophes, accents, separators), 255-byte truncation
- Release-title parsing: primary title, release year (including underscore-separated title years), edition markers, and language tags including Spanish `Spa` vs `Spa (Latino)`
- Video container classification (MKV/M2TS/TS, MP4/M4V/MOV, AVI/WMV)
- URL path resolution with dot segments, Unicode-normalized path comparison and absolute library path validation
- Session-cookie and API-key authentication with first-run setup
- Integration tests covering the API

Planned:

- More Radarr v3 resources: `rootfolder`, `qualityprofile`, `tag`, `history`, `command`
- Alternative metadata providers behind the same trait
- Download clients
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

POST   /api/v3/auth/setup
POST   /api/v3/auth/login
POST   /api/v3/auth/logout
GET    /api/v3/auth/status
GET    /api/v3/auth/me

GET    /api/v3/system/status

GET    /api/v3/movie
POST   /api/v3/movie
GET    /api/v3/movie/{id}
PUT    /api/v3/movie/{id}
DELETE /api/v3/movie/{id}

GET    /api/v3/movie/lookup?term=...
GET    /api/v3/movie/lookup/tmdb?tmdbId=...

GET    /api/v3/indexer
POST   /api/v3/indexer
GET    /api/v3/indexer/schema
POST   /api/v3/indexer/test
GET    /api/v3/indexer/{id}
PUT    /api/v3/indexer/{id}
DELETE /api/v3/indexer/{id}

GET    /api/v3/queue
```

Example:

```bash
curl -X POST http://localhost:7878/api/v3/auth/setup \
  -H 'content-type: application/json' \
  -d '{"username":"admin","password":"a-long-password"}'

curl -X POST http://localhost:7878/api/v3/movie \
  -H 'x-api-key: <key>' \
  -H 'content-type: application/json' \
  -d '{"tmdbId":603,"title":"The Matrix","year":1999,"runtime":136,"minimumAvailability":"released"}'
```

## Database migrations and rollback

Radarr v3 adds migration `0003` (`imdb_id`, `root_folder_path`, and `release_date` on movies, all nullable) and migration `0004` (the `indexer` table). The server binds its listener before connecting to and migrating SQLite, so a port-bind failure cannot leave the database upgraded and unserved. The database backup is still recommended before upgrading.

SQLx records applied migrations in `_sqlx_migrations`. Once `0004` is applied, an older binary that only embeds earlier migrations rejects the database at startup. To restore the earlier binary, stop the server, restore a verified pre-upgrade backup of the SQLite database, and start the earlier binary; preserving writes made after the upgrade requires restoring them separately. Because the snapshot can also restore sessions that were logged out after the backup, invalidate sessions before starting the earlier binary, for example by running `DELETE FROM sessions;` against the restored database. Restarting the updated binary preserves the upgraded database.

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
  api/             HTTP handlers, routing, Radarr v3 resources and request DTOs
  bootstrap.rs     composition root (SQLite state)
  config.rs        environment configuration
  db.rs            SQLite pool and migrations
  error.rs         API error and validation failure mapping
  media.rs         movie container helpers
  metadata/        provider trait, TMDB provider and unconfigured stub
  models.rs        domain/output models
  languages.rs     Radarr v3 language identifiers
  naming.rs        naming pattern, filename and scene-search helpers
  parser.rs        release title, year, edition and language parsing
  paths.rs         path validation and Unicode comparison
  repositories/    repository traits + SQLite implementation
  services/        domain services (no HTTP, no SQL)
  state.rs         AppState built from services
  url.rs           URL path helpers
migrations/        SQLite schema
tests/             HTTP integration tests
```
