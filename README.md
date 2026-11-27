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

Interactive docs and request builder: `/docs`.

**Live data from CheapShark** (all `GET` unless noted; cached 5 min, store list 1 h):

| Path | Description |
|---|---|
| `/deals/live` | Search deals. Filters: `storeId`, `title`, `exact`, `lowerPrice`, `upperPrice`, `metacritic`, `steamRating`, `minimumReviewCount`, `maxAge`, `steamAppId`, `aaa`, `steamworks`, `onSale`, `sortBy`, `desc`, `pageNumber`, `pageSize`. Returns `{items, pageNumber, pageSize, totalPages}` |
| `/deals/live/{dealId}` | One deal with game info, cheaper stores and all-time low |
| `/games?title=` or `?steamAppId=` | Search games (`limit`, `exact`), each with its cheapest deal |
| `/games/{gameId}` | Game with all current deals and all-time low |
| `/games/batch?ids=1,2,3` | Up to 25 games at once |
| `/stores` | Tracked stores with absolute logo URLs |
| `/stores/last-change` | Last update time per store |
| `PUT /alerts` | Create/update a price alert `{email, gameId, price}` |
| `DELETE /alerts` | Delete an alert `{email, gameId}` |
| `POST /alerts/manage` | Email a management link `{email}` |
| `/alerts` | List alerts; send the key from that email in the `X-Alerts-Key` header |

Notes on the live data:
- `dealId`s are returned decoded; URL-encode them in paths. Send users to a deal through its `redirectUrl` (CheapShark's terms require this).
- Prices are USD. Timestamps are unix seconds.
- CheapShark rate limits; on `429` the API passes through `Retry-After`. Set `CHEAPSHARK_USER_AGENT` (e.g. `MyApp/1.0 (you@example.com)`) as CheapShark requests.

**Stored deals** (Postgres):

| Method | Path | Description |
|---|---|---|
| GET | `/deals` | Query: `limit` (1-100), `offset`, `isOnSale`. Returns `{items,total,limit,offset}` |
| POST | `/deals` | Create (201) |
| GET | `/deals/{id}` | Fetch one |
| PUT | `/deals/{id}` | Replace |
| PATCH | `/deals/{id}` | Partial update |
| DELETE | `/deals/{id}` | Delete (204) |

`GET /health` is a liveness check. Errors are `{"code": "...", "message": "..."}` with 400 / 404 / 429 / 502 / 500.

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
