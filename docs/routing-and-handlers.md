# Routing, Handlers & Authorization

All browser routes are defined in `src/routes/web.rs` and run inside the `web` middleware group (sessions, encrypted cookies, CSRF verification, and `HandleInertiaRequests`).

## Route Map

### Guest Routes (`RedirectIfAuthenticated`)
| Method | URI | Handler | Purpose |
| --- | --- | --- | --- |
| `GET` | `/login` | `auth::show_login` | Render split-screen login / signup / forgot-password page |
| `POST` | `/login` | `auth::login` | Rate-limited username or email login |
| `POST` | `/register` | `auth::register` | Create `station_clerk` account and sign in |
| `POST` | `/forgot-password` | `auth::send_reset_link` | Queue password reset link via `Passwords<User>` |
| `GET` | `/reset-password/{token}` | `auth::show_reset_password` | Render password reset form |
| `POST` | `/reset-password` | `auth::reset_password` | Verify token and update password |

### Authenticated Routes (`Authenticate`)
| Method | URI | Handler | Purpose |
| --- | --- | --- | --- |
| `GET` | `/` | Redirect | Redirects to `/dashboard` |
| `GET` | `/dashboard` | `dashboard::show` | Station Operations Dashboard across all 5 registries |
| `POST` | `/logout` | `auth::logout` | Clear session, regenerate CSRF token, clear Inertia history |
| `GET/POST/PUT/PATCH/DELETE` | `/shift-deposits` | `shift_deposits::{index,store,update,destroy}` | Shift Deposit Registry CRUD |
| `GET/POST/PUT/PATCH/DELETE` | `/shift-collections` | `shift_collections::{index,store,update,destroy}` | Shift Collection Registry CRUD |
| `GET/POST/PUT/PATCH/DELETE` | `/bank-pickups` | `bank_pickups::{index,store,update,destroy}` | Bank Pickup Registry CRUD |
| `POST` | `/bank-pickups/settle-due` | `settled_bank_pickups::store` | Mark past-date `In-transit` pickups as `Deposited` (weekday rule) |
| `GET/POST/PUT/PATCH/DELETE` | `/vds-registry` | `vds_entries::{index,store,update,destroy}` | VDS Registry CRUD |
| `GET/POST/PUT/PATCH/DELETE` | `/dsr-fuel-sales` | `dsr_reports::{index,store,update,destroy}` | Daily Sales Report (DSR) CRUD |
| `GET/PUT` | `/master-data` | `master_lovs::{index,update}` | Admin Master Data (LoVs) management |
| `POST` | `/master-data/restore` | `restored_master_lovs::store` | Admin restore default LoVs |
| `GET/POST/PUT/PATCH/DELETE` | `/users` | `users::{index,store,update,destroy}` | Admin User & RBAC management |

### API & Health Routes
- `GET /api/version` (`src/routes/api.rs`): Returns framework version JSON.
- `GET /up` (`src/app.rs`): Health check endpoint.

## Authorization & Station Scoping
- **Role-based access**: `Admin` has full access across all stations, Master Data, and User Management. `Supervisor` and `StationClerk` have access scoped to `user.assigned_stations` (`["All Stations"]` or specific station IDs such as `["VLX-AG1"]`).
- **Active check**: Deactivated users (`is_active == false`) cannot sign in and are denied by every policy's `before` hook.
- **Server-side integrity**: `DsrReport` variance (`cashOnHand - cashToBeAccounted`) is computed on the server in `dsr_reports::store` and `dsr_reports::update`.
