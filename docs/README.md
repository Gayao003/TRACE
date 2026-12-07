# TRACE Documentation

**TRACE** (**Transaction Reconciliation, Assurance & Control Engine**) is a full-stack station cash, deposit, collection, bank pickup, VDS, and Daily Sales Report (DSR) reconciliation platform built with **Laravel for Rust**, **MySQL**, **Inertia v3**, **React**, **TypeScript**, and **Tailwind CSS v4**.

## Documentation Index

| Document | Contents |
| --- | --- |
| [Architecture & MVC Structure](architecture.md) | MVC layers, folder layout, domain actions, policies, and Inertia request lifecycle |
| [Database Schema & Migrations](database-schema.md) | MySQL tables, columns, indexes, decimal precision, and idempotent seeders |
| [Routing, Handlers & Authorization](routing-and-handlers.md) | Web/API route map, resource handlers, input validation, and station RBAC |
| [Frontend & UI Guide](frontend-guide.md) | Inertia v3 pages, shared layout, Tailwind v4 design tokens, and Excel export |
| [Setup & Operations](setup-and-operations.md) | Local MySQL configuration, migrations, seeding, development servers, and testing |
