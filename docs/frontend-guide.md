# Frontend & UI Guide

TRACE uses **Inertia v3** (`@inertiajs/react`), **React 19**, **TypeScript**, and **Tailwind CSS v4**.

## Theme & Design Tokens
Configured in `resources/css/app.css` via `@theme`:
- Primary brand blue: `#0E4DA4` (`#09397D` hover, `#EFF6FF` light tint)
- Surface & background: `#FFFFFF` cards on `#F8FAFC` slate canvas with `#E2E8F0` borders
- Typography: `Inter` for UI copy and `JetBrains Mono` for currency (`₱`), reference numbers, and variance badges

## Layout & Navigation
- `resources/js/layouts/TraceLayout.tsx`: Wraps authenticated pages with the collapsible `Sidebar` (`Expand`, `Collapse`, `Hover to Expand` modes), sticky `Header` with global station filter and `MySQL Live` status indicator, and automatic toast notifications driven by `usePage().flash.toast`.
- `resources/js/app.tsx`: Wraps all Inertia pages in `ToastProvider` via `withApp`.

## Pages (`resources/js/pages/`)
- `Auth/Login.tsx`: Split-screen Unsplash station photography carousel + Sign In / Sign Up / Forgot Password card.
- `Auth/ResetPassword.tsx`: Password reset form.
- `Dashboard/Index.tsx`: 5 registry KPI cards, 7-day 5-registry bar trend chart with hover breakdown, Collection Payment Mix SVG donut chart, DSR Cashless & Variance summary, Deposit/Pickup/VDS reconciliation card, Collections by Purpose, and Active Stations summary.
- `ShiftDeposits/Index.tsx`: Summary KPIs, searchable/sortable ledger, Add/Edit modal, Excel export.
- `ShiftCollections/Index.tsx`: Single-page organized popup modal with 436+ credit customer autocomplete `<datalist>`, purpose & payment filters, and Excel export.
- `BankPickups/Index.tsx`: `In-transit` vs `Deposited` tracking, `Settle Due Pickups` weekday settlement action, slip vs counted totals, Excel export.
- `VdsRegistry/Index.tsx`: Validated Deposit Slip ledger with deposit date/time, Excel export.
- `DsrReports/Index.tsx`: Cash accounting KPIs, live variance calculation, cashless tender inputs, dynamic reconciling items editor, Excel export.
- `MasterData/Index.tsx` & `Users/Index.tsx`: Admin management screens linked from the header user menu.

## Excel Export (`resources/js/services/exportService.ts`)
Uses `xlsx-js-style` and `jszip` to generate formatted, landscape print-ready `.xlsx` workbooks with TRACE headers, summary totals (`SUM(...)` formulas), currency formatting (`#,##0.00`), and formula-injection sanitization.
