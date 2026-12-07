# TRACE — Transaction Reconciliation, Assurance & Control Engine

Full-stack station financial reconciliation platform built with **Laravel for Rust**, **MySQL**, **Inertia v3**, **React 19**, **TypeScript**, and **Tailwind CSS v4**.

## Key Modules
- **Station Operations Dashboard** (`/dashboard`) — Live overview across all 5 registries with daily trends, payment mix, and cross-registry reconciliation.
- **Shift Deposit Registry** (`/shift-deposits`) — Depository bank, slip reference, source, and cash/cheque tracking.
- **Shift Collection Registry** (`/shift-collections`) — 2-step customer collection workflow with 436+ credit customers, SOA/CR/AR, Maya, and check tracking.
- **Bank Pickup Registry** (`/bank-pickups`) — Armored pickup tracking (`In-transit` / `Deposited`) with weekday due settlement.
- **VDS Registry** (`/vds-registry`) — Validated Deposit Slip ledger with bank deposit timestamps.
- **Daily Sales Report (DSR)** (`/dsr-fuel-sales`) — Cash accounting, live over/short variance, cashless tenders, and reconciling items.
- **Master Data (LoVs) & User Management** (`/master-data`, `/users`) — Admin-managed MySQL lists of values and station-scoped RBAC.

## Quick Start

```sh
npm install
laravel migrate:fresh --seed
npm run dev
```

Default seeded admin credentials:
- Username / Email: `admin` or `admin@trace.local`
- Password: `admin`

See [docs/README.md](docs/README.md) for full architecture, database schema, routing, frontend, and operations documentation.
