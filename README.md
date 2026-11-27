# Game Deals

Small Rust (axum + sqlx) API for stored and live game deals. Live data comes from [CheapShark](https://apidocs.cheapshark.com/).

## Run

```bash
cp .env.example .env        # set DATABASE_URL
createdb game_deals
cargo run                   # migrations run on startup
```

Interactive docs: <http://localhost:3000/docs> (spec at `/api-docs/openapi.json`).

## API

| Method | Path | Description |
|---|---|---|
| GET | `/health` | Liveness check |
| GET | `/deals` | Stored deals. Query: `limit` (1-100), `offset`, `isOnSale`. Returns `{items,total,limit,offset}` |
| POST | `/deals` | Create (201) |
| GET | `/deals/{id}` | Fetch one |
| PUT | `/deals/{id}` | Replace |
| PATCH | `/deals/{id}` | Partial update |
| DELETE | `/deals/{id}` | Delete (204) |
| GET | `/deals/live` | Live CheapShark deals. Query: `storeId` (1), `upperPrice` (15), `pageSize` (15) |

Errors are `{"code": "...", "message": "..."}` with 400 / 404 / 502 / 500.

## Test

Tests need a Postgres server they can create databases on (`sqlx::test`):

```bash
DATABASE_URL=postgres://localhost/postgres cargo test
```

## Docker

```bash
docker build -t game-deals .
docker run -p 3000:3000 -e DATABASE_URL=... game-deals
```

> The schema is new (`migrations/`). It is not compatible with the table the old LoopBack app auto-created, so use a fresh database.
