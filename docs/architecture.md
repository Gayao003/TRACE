# TRACE Architecture & MVC Structure

TRACE follows the **Laravel for Rust** resource-oriented MVC architecture backed by **MySQL** and **Inertia v3**.

## Directory Layout

```text
TRACE/
├── database/
│   ├── migrations/              # Forward-only Rust schema migrations (MySQL)
│   ├── schema/                  # Optional squashed SQL schema
│   └── seeders/                 # Idempotent Rust database seeders (no Excel/CSV dumps)
├── docs/                        # System architecture, schema, routing, and setup docs
├── public/
│   └── trace-logo.png           # TRACE brand asset
├── resources/
│   ├── css/app.css              # Tailwind CSS v4 entry point and @theme tokens
│   ├── js/
│   │   ├── app.tsx              # Inertia v3 client entry point + ToastProvider
│   │   ├── components/          # Reusable UI primitives, PageShell, ConfirmationModal
│   │   ├── layouts/             # TraceLayout, Sidebar, Header (global station filter)
│   │   ├── lib/                 # Formatting & Tailwind class helpers
│   │   ├── pages/               # Inertia React pages mapped 1:1 to Rust handlers
│   │   ├── services/            # Styled Excel export service (xlsx-js-style + jszip)
│   │   └── types/               # Shared TypeScript interfaces matching Rust JSON props
│   └── views/app.html           # Root HTML template
├── src/
│   ├── actions/                 # Reusable multi-step domain operations
│   ├── config/                  # Typed application config sections
│   ├── console/                 # Console commands & schedule
│   ├── events/ & listeners/     # Domain events and listeners
│   ├── http/
│   │   ├── handlers/            # Resource-oriented HTTP controllers
│   │   └── middleware/          # HandleInertiaRequests (shared auth & LOV props)
│   ├── models/                  # #[model] structs, #[policy] RBAC, and #[factory] builders
│   ├── routes/                  # web.rs, api.rs, channels.rs
│   ├── support/                 # Master LOV defaults & shared domain metadata
│   ├── app.rs                   # Application::configure() bootstrap
│   ├── lib.rs                   # Crate root exports
│   └── testing.rs               # Isolated test application configuration
└── tests/                       # HTTP feature tests (#[laravel::test])
```

## MVC Responsibilities

### 1. Models (`src/models/`)
Each model file owns three cohesive concerns ordered top-down:
1. **Model & Enums (`#[model]`, `#[derive(Enum)]`)**: Strongly typed database rows with `Decimal` for monetary figures, `civil::Date` for calendar dates, `Json<T>` for structured lists, and `#[serde(rename_all = "camelCase")]` for clean frontend serialization.
2. **Authorization Policy (`#[policy]`)**: Compile-time checked permissions (`ShiftDepositPolicy`, `UserPolicy`, etc.) enforcing active-account checks, admin overrides, and per-station access.
3. **Factory (`#[factory]`)**: Deterministic test/seed builders with named states (`User::factory().admin()`, `BankPickup::factory().deposited()`).

### 2. Controllers / Handlers (`src/http/handlers/`)
Handlers remain thin and resource-oriented:
- Standard CRUD actions: `index`, `store`, `update`, `destroy`.
- Non-CRUD operations live in focused sub-resource modules (`settled_bank_pickups::store`, `restored_master_lovs::store`).
- Request bodies are validated via `Valid<T>` (`#[laravel::input]`) and query strings via `Query<T>` (`#[laravel::query]`).

### 3. Views (`resources/js/pages/` + `resources/js/layouts/`)
Server handlers render Inertia pages (`inertia::render("ShiftDeposits/Index", props! { ... })`) without maintaining a separate REST API layer for browser state. Mutations return `Redirect::back()` with `inertia::flash("toast", ...)` so Inertia seamlessly reloads fresh MySQL state and displays toast feedback.

### 4. Domain Actions (`src/actions/`)
Multi-step or shared business logic is extracted into plain async functions:
- `actions::bank_pickups::settle_due`: Enforces the Philippine Time (`Asia/Manila`) weekday settlement rule on overdue `In-transit` bank pickups.
- `actions::master_lovs`: Loads and updates Lists of Values in MySQL (`master_lovs`) with fallback to `support::master_data`.
- `actions::station_scope`: Computes SQL station filters (`allowed_stations`) and asserts station-level write access (`ensure_station_access`).
