use laravel::auth::Authenticated;
use laravel::db::Json;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::actions::station_scope::{allowed_stations, ensure_station_access};
use crate::http::handlers::shift_deposits::RegistryFilter;
use crate::models::{DsrReconcilingItem, DsrReport, DsrReportPolicy, User};

#[laravel::input]
#[serde(rename_all = "camelCase")]
pub struct DsrReconcilingItemInput {
    #[serde(default)]
    #[validate(max_length(255))]
    pub item: Option<String>,
    #[serde(default)]
    pub amount: Decimal,
}

#[laravel::input]
#[validate(authorize(DsrReportPolicy::create))]
#[serde(rename_all = "camelCase")]
pub struct DsrReportInput {
    #[validate(required, max_length(64))]
    pub station_id: String,
    #[validate(required, max_length(255))]
    pub station: String,
    #[validate(required)]
    pub date: Date,
    #[validate(required, max_length(64))]
    pub shift: String,
    #[serde(default)]
    pub cash_to_be_accounted: Decimal,
    #[validate(required)]
    pub cash_on_hand: Decimal,
    #[validate(max_length(64))]
    pub date_deposited: Option<String>,
    #[serde(default)]
    pub cash_deposited: Decimal,
    #[serde(default)]
    pub debit: Decimal,
    #[serde(default)]
    pub credit: Decimal,
    #[serde(default)]
    pub gcash: Decimal,
    #[serde(default)]
    pub paymaya: Decimal,
    #[serde(default)]
    #[validate(max_items(100))]
    pub reconciling_items: Vec<DsrReconcilingItemInput>,
}

fn clean_reconciling_items(items: Vec<DsrReconcilingItemInput>) -> Json<Vec<DsrReconcilingItem>> {
    let cleaned = items
        .into_iter()
        .filter_map(|row| {
            let trimmed = row.item.unwrap_or_default().trim().to_owned();
            if trimmed.is_empty() && row.amount == Decimal::default() {
                None
            } else {
                Some(DsrReconcilingItem {
                    item: trimmed,
                    amount: row.amount,
                })
            }
        })
        .collect();

    Json(cleaned)
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filter): Query<RegistryFilter>,
) -> laravel::Result<Page> {
    let station_scope = allowed_stations(&user);
    let selected_station = filter.station.filter(|s| !s.is_empty() && s != "All Stations");

    if let Some(ref st) = selected_station {
        ensure_station_access(&user, st)?;
    }

    let dsr_reports = DsrReport::query()
        .filter(station_scope.map(|s| DsrReport::station_id.is_in(s)))
        .filter(selected_station.as_ref().map(|s| DsrReport::station_id.eq(s)))
        .order_by(DsrReport::date.desc())
        .order_by(DsrReport::id.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "DsrReports/Index",
        props! {
            dsrReports => dsr_reports,
            selectedStation => selected_station.unwrap_or_else(|| "All Stations".to_owned()),
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<DsrReportInput>,
) -> laravel::Result<Redirect> {
    ensure_station_access(&user, &input.station_id)?;

    let variance = (&input.cash_on_hand - &input.cash_to_be_accounted).round(2);
    let reconciling_items = clean_reconciling_items(input.reconciling_items);

    create!(DsrReport {
        user_id: Some(user.id),
        station_id: input.station_id,
        station: input.station,
        date: input.date,
        shift: input.shift,
        cash_to_be_accounted: input.cash_to_be_accounted,
        cash_on_hand: input.cash_on_hand,
        variance,
        date_deposited: input.date_deposited.unwrap_or_default(),
        cash_deposited: input.cash_deposited,
        debit: input.debit,
        credit: input.credit,
        gcash: input.gcash,
        paymaya: input.paymaya,
        reconciling_items,
        created_by: &user.name,
    })
    .await?;

    inertia::flash("toast", "DSR record added")?;

    Ok(Redirect::back())
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut dsr_report: DsrReport,
    Valid(input): Valid<DsrReportInput>,
) -> laravel::Result<Redirect> {
    user.authorize(DsrReportPolicy::update, &dsr_report).await?;
    ensure_station_access(&user, &input.station_id)?;

    let variance = (&input.cash_on_hand - &input.cash_to_be_accounted).round(2);
    let reconciling_items = clean_reconciling_items(input.reconciling_items);

    update!(dsr_report {
        station_id: input.station_id,
        station: input.station,
        date: input.date,
        shift: input.shift,
        cash_to_be_accounted: input.cash_to_be_accounted,
        cash_on_hand: input.cash_on_hand,
        variance,
        date_deposited: input.date_deposited.unwrap_or_default(),
        cash_deposited: input.cash_deposited,
        debit: input.debit,
        credit: input.credit,
        gcash: input.gcash,
        paymaya: input.paymaya,
        reconciling_items,
    })
    .await?;

    inertia::flash("toast", "DSR record updated")?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(user): Authenticated<User>, dsr_report: DsrReport) -> laravel::Result<Redirect> {
    user.authorize(DsrReportPolicy::delete, &dsr_report).await?;
    dsr_report.delete().await?;
    inertia::flash("toast", "DSR record deleted")?;

    Ok(Redirect::back())
}
