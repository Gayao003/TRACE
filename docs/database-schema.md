# Database Schema & Migrations

TRACE uses **MySQL** (`DB_CONNECTION=mysql`) via `laravel-rust` migrations in `database/migrations/`. Each table creation or alteration lives in its own migration file so MySQL implicit DDL commits remain clean and isolated.

## Tables

### `users` & `sessions`
- `users`: `id`, `name`, `username` (unique, nullable), `email` (unique), `role` (`admin` | `supervisor` | `station_clerk`), `assigned_stations` (JSON array), `is_active` (boolean), `email_verified_at`, `password` (bcrypt), `remember_token`, `created_at`, `updated_at`.
- `sessions`: Database-backed HTTP session storage.

### `shift_deposits`
Tracks shift bank deposit slips and depository bank accounts.
- Columns: `id`, `user_id` (FK -> `users.id`, `NULL ON DELETE`), `station_id`, `date` (`DATE`), `shift`, `deposit_slip_ref`, `source`, `amount` (`DECIMAL(14,2)`), `deposit_type`, `bank_name`, `bank_account_no`, `created_by`, `created_at`, `updated_at`.
- Indexes: `station_id`, `date`, `deposit_slip_ref`, `deposit_type`, `(station_id, date)`.

### `shift_collections`
Tracks customer credit/prepayment collections, CR/AR references, SOA refs, Maya refs, and check details.
- Columns: `id`, `user_id`, `date` (`DATE`), `station_id`, `shift`, `customer`, `purpose`, `deposit_slip_ref`, `soa_ref`, `payment_type`, `cr_ar_no`, `amount` (`DECIMAL(14,2)`), `maya_payment_ref`, `check_no`, `check_date`, `issuing_bank`, `remarks` (`TEXT`), `created_by`, `created_at`, `updated_at`.
- Indexes: `date`, `station_id`, `purpose`, `payment_type`, `(station_id, date)`.

### `bank_pickups`
Tracks armored/bank representative pickups and slip-vs-counted verification.
- Columns: `id`, `user_id`, `station_id`, `pick_up_date` (`DATE`), `pick_up_time`, `bank_representative`, `deposit_slip_ref`, `deposit_type`, `slip_amount` (`DECIMAL(14,2)`), `counted_amount` (`DECIMAL(14,2)`), `status` (`In-transit` | `Deposited`), `created_by`, `created_at`, `updated_at`.
- Indexes: `station_id`, `pick_up_date`, `deposit_slip_ref`, `status`, `(station_id, pick_up_date)`, `(status, pick_up_date)`.

### `vds_entries`
Tracks Validated Deposit Slip (VDS) references and bank deposit timestamps.
- Columns: `id`, `user_id`, `station_id`, `date` (`DATE`), `deposit_slip_ref`, `vds_ref_no`, `deposit_date` (`DATE`), `deposit_time`, `deposit_type`, `amount` (`DECIMAL(14,2)`), `created_by`, `created_at`, `updated_at`.
- Indexes: `station_id`, `date`, `deposit_slip_ref`, `vds_ref_no`, `deposit_date`, `(station_id, date)`.

### `dsr_reports`
Tracks Daily Sales Report (DSR) cash accounting, cashless tenders, and reconciling items.
- Columns: `id`, `user_id`, `station_id`, `station`, `date` (`DATE`), `shift`, `cash_to_be_accounted` (`DECIMAL(14,2)`), `cash_on_hand` (`DECIMAL(14,2)`), `variance` (`DECIMAL(14,2)`), `date_deposited`, `cash_deposited` (`DECIMAL(14,2)`), `debit` (`DECIMAL(14,2)`), `credit` (`DECIMAL(14,2)`), `gcash` (`DECIMAL(14,2)`), `paymaya` (`DECIMAL(14,2)`), `reconciling_items` (`JSON`), `created_by`, `created_at`, `updated_at`.
- Indexes: `station_id`, `date`, `(station_id, date, shift)`.

### `master_lovs`
Stores configurable dropdown Lists of Values (`stations`, `shifts`, `sources`, `deposit_types`, `purposes`, `payment_types`, `products`, `reading_types`, `credit_customers`).
- Columns: `id`, `category` (unique), `items` (`JSON`), `created_at`, `updated_at`.

## Seeders (`database/seeders/`)
- `database`: Default seeder running `users`, `master_lovs`, and `operations` idempotently.
- Default seeded accounts:
  - Admin: `username: admin` / `email: admin@trace.local` / `password: admin`
  - Supervisor: `username: supervisor` / `email: supervisor@trace.local` / `password: password`
  - Clerk (`VLX-AG1` only): `username: clerk` / `email: clerk@trace.local` / `password: password`
