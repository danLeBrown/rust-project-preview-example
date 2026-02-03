# Rust Project Preview Example

A minimal Rust API backend used as an example for preview tooling. It demonstrates:

- **Health & readiness** – `/health`, `/ready`, `/ping`, `/stats`
- **PostgreSQL** – migrations, admin seeder on startup
- **Redis** – used in readiness check
- **Environment** – `.env` via `dotenvy` with `DATABASE_URL` and `REDIS_URL`

## Prerequisites

- Rust (e.g. `rustup`)
- PostgreSQL
- Redis

## Setup

1. Copy env and set URLs:

   ```bash
   cp .env.example .env
   # Edit .env: set DATABASE_URL and REDIS_URL
   ```

2. Create the database (if needed):

   ```bash
   createdb preview_example
   ```

3. Run the app:

   ```bash
   cargo run
   ```

The app runs migrations and the admin seeder on startup, then listens on `http://0.0.0.0:8080`.

## Endpoints

| Path     | Method | Description                          |
|----------|--------|--------------------------------------|
| `/health`| GET    | Simple health (status, service name) |
| `/ready` | GET    | Readiness (DB + Redis up)            |
| `/ping`  | GET    | Simple pong                          |
| `/stats` | GET    | Demo “accepting requests” response   |

## Env vars

- **`DATABASE_URL`** – Postgres connection string (e.g. `postgres://user:pass@host:5432/dbname`)
- **`REDIS_URL`** – Redis connection string (e.g. `redis://localhost:6379/`)

Values are loaded from `.env` when present.
