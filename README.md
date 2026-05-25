# Rust Next Data Stack

A compact starter repo for practicing a Rust server, a TypeScript Next.js App Router frontend, Postgres, and ClickHouse under one root.

## Stack choices

- Rust REST framework: Axum. It is ergonomic, async-first, and sits on Tokio, Tower, and Hyper.
- Postgres crate: SQLx. It keeps SQL visible, supports async Postgres well, and can grow into compile-time checked queries.
- Frontend: Next.js App Router with TypeScript and Tailwind CSS.
- Analytics store: ClickHouse using the official Docker image and official Rust client.

## Layout

```text
backend/              Axum API
frontend/             Next.js App Router UI
infra/postgres/       Postgres init SQL
infra/clickhouse/     ClickHouse init SQL
docker-compose.yml    Full local stack
```

## Run everything

```bash
docker compose up --build
```

Then open:

- Frontend: http://localhost:3000
- Backend health: http://localhost:8080/health
- Postgres: `postgres://app:app@localhost:5432/app`
- ClickHouse HTTP: http://localhost:8123

## Run locally during development

Start only the databases:

```bash
docker compose up postgres clickhouse
```

Run the backend:

```bash
cd backend
cp ../.env.example .env
cargo run
```

Run the frontend:

```bash
cd frontend
NEXT_PUBLIC_API_URL=http://localhost:8080 pnpm dev
```

## Test

Run backend tests:

```bash
cd backend
cargo test
```

Run frontend lint/build checks:

```bash
cd frontend
pnpm lint
pnpm build
```

Run Playwright E2E tests for the current Next.js pages:

```bash
cd frontend
pnpm test:e2e
```

## API

- `GET /health`: checks Postgres and ClickHouse connectivity.
- `POST /api/events`: accepts `{ "message": "..." }`, writes to Postgres, and mirrors to ClickHouse.
- `GET /api/summary`: returns event counts from both stores.
