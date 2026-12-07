# Setup & Operations

## Prerequisites
- **Rust** toolchain (`rust-version = 1.99+`) and `laravel` CLI (`laravel.exe`)
- **Node.js** (`^22.18.0 || ^24.11.0 || >=26.0.0`) and `npm`
- **MySQL 8.x** running locally on `127.0.0.1:3306`

## 1. Environment Configuration
Ensure `.env` points to your local MySQL database:

```ini
APP_NAME=TRACE
APP_ENV=local
APP_DEBUG=true
APP_URL=http://localhost:8000

DB_CONNECTION=mysql
DATABASE_URL=mysql://root@127.0.0.1/trace_db
```

## 2. Database Migration & Seeding
Run fresh migrations and seed the default users, Master Data (LoVs), and sample operational records:

```sh
laravel migrate:fresh --seed
```

To re-run only the seeders later (idempotent):

```sh
laravel db:seed
```

## 3. Running in Development
Start the Rust HTTP server, queue worker, and Vite dev server together:

```sh
npm run dev
```

Or build production frontend assets and run the Rust server directly:

```sh
npm run build
cargo run
```

## 4. Verification & Quality Checks
- Rust compile & lint: `cargo clippy --all-targets`
- Rust formatting: `cargo fmt`
- Rust test suite (runs against MySQL with isolated rolled-back transactions): `cargo test`
- TypeScript check: `npm run types:check`
- Frontend lint & format check: `npm run check`
- Frontend production build: `npm run build`
