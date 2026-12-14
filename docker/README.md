# Docker

The backend runs on its own: development and production each have a Dockerfile and a Compose file here. Run every command from `apps/backend`.

## Environment

Each place the app runs has its own env file, copied from its example:

| File | Used by | `DATABASE_URL` points to |
| --- | --- | --- |
| `.env` | `cargo run`, `cargo test`, `sqlx-cli` on the host | `localhost:5432` (the dev `backend-db` service) |
| `docker/dev/.env` | `docker/dev/compose.yaml`, also the root repo's stack | `backend-db:5432` (Compose service name) |
| `docker/prod/.env` | `docker/prod/compose.yaml` | the production database |

```bash
cp .env.example .env
cp docker/dev/.env.example docker/dev/.env
```

| Key | Notes |
| --- | --- |
| `APP_PORT` | Defaults to `8000` |
| `RUST_LOG` | Log filter in `tracing` `EnvFilter` syntax, e.g. `info` or `info,tower_http=debug`. Defaults to `info` when unset or invalid |
| `POSTGRES_USER`, `POSTGRES_PASSWORD`, `POSTGRES_DB` | Only in `docker/dev/.env`; create the dev database. Keep them in sync with `DATABASE_URL` in `.env` and `docker/dev/.env` |
| `DATABASE_URL` | Connection string the app and `cargo test` use |
| `APP_URL` | Public URL of the frontend, used for links in emails |
| `MEDIA_PUBLIC_URL` | Public base URL of the public media bucket; an avatar's URL is this plus its key. Development uses RustFS on `localhost:9000` (also served at `http://media.dreamday.local` by the root stack) |
| `S3_ENDPOINT`, `S3_REGION`, `S3_ACCESS_KEY_ID`, `S3_SECRET_ACCESS_KEY` | S3-compatible storage the backend writes to. Development points at the dev `backend-rustfs` service |
| `S3_PUBLIC_ENDPOINT` | Storage endpoint the browser reaches; presigned URLs for private images are signed for this host. Development uses `http://localhost:9000` |
| `S3_PUBLIC_BUCKET`, `S3_PRIVATE_BUCKET` | Bucket for publicly served images (anonymous read) and bucket for private and replaced images (no anonymous access) |
| `RUSTFS_ACCESS_KEY`, `RUSTFS_SECRET_KEY` | Only in `docker/dev/.env`; the dev RustFS credentials. Keep them equal to `S3_ACCESS_KEY_ID` and `S3_SECRET_ACCESS_KEY`. `backend-storage-init` creates both buckets and makes the public one readable at startup |
| `SMTP_URL`, `SMTP_FROM` | Mail server as a `smtp://` or `smtps://` URL, and the sender. Development sends to the dev `backend-mailpit` service |
| `DATA_ENCRYPTION_KEY`, `DATA_HMAC_KEY` | 32 random bytes in base64 each; generate every key with `openssl rand -base64 32` and never commit one. Personal data is encrypted with them; the app refuses to start without them. Each environment gets its own pair; back up the production pair outside the server, because losing it makes stored personal data unreadable |

## Development

```bash
docker compose -f docker/dev/compose.yaml up --build
```

- API: <http://localhost:8000>
- Postgres: `localhost:5432` (also used by `cargo test` on the host)
- Mailpit inbox: <http://localhost:8025>

The source tree is bind-mounted into the container, and `watchexec` recompiles and restarts the API whenever `src/`, `migrations/`, `Cargo.toml` or `Cargo.lock` changes. After changing dependencies, also rebuild with `up --build` so they are cached in the image instead of being recompiled each time the container is recreated.

```bash
docker compose -f docker/dev/compose.yaml down
```

## Production

Production does not start a database; `DATABASE_URL` in `docker/prod/.env` must point to one. Migrations run when the app starts.

```bash
cp docker/prod/.env.example docker/prod/.env
docker compose -f docker/prod/compose.yaml up --build -d
docker compose -f docker/prod/compose.yaml logs -f
docker compose -f docker/prod/compose.yaml down
```

The API is published on port `8000`.

## SQL queries

`sqlx::query!` checks SQL against the schema while compiling. Builds read the cached results in `.sqlx/` (`.cargo/config.toml` sets `SQLX_OFFLINE=true`), so CI and Docker builds need no database. After adding or changing a query or a migration, refresh the cache against a migrated database and commit it:

```bash
sqlx migrate run
cargo sqlx prepare -- --all-targets
```
