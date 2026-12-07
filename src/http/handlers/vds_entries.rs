use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::actions::station_scope::{allowed_stations, ensure_station_access};
use crate::http::handlers::shift_deposits::RegistryFilter;
use crate::models::{User, VdsEntry, VdsEntryPolicy};

#[laravel::input(fills = VdsEntry)]
#[validate(authorize(VdsEntryPolicy::create))]
#[serde(rename_all = "camelCase")]
pub struct VdsEntryInput {
    #[validate(required, max_length(64))]
    pub station_id: String,
    #[validate(required)]
    pub date: Date,
    #[validate(required, max_length(128))]
    pub deposit_slip_ref: String,
    #[validate(required, max_length(128))]
    pub vds_ref_no: String,
    #[validate(required)]
    pub deposit_date: Date,
    #[validate(required, max_length(16))]
    pub deposit_time: String,
    #[validate(required, max_length(64))]
    pub deposit_type: String,
    #[validate(required, min_value(0))]
    pub amount: Decimal,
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

    let vds_entries = VdsEntry::query()
        .filter(station_scope.map(|s| VdsEntry::station_id.is_in(s)))
        .filter(selected_station.as_ref().map(|s| VdsEntry::station_id.eq(s)))
        .order_by(VdsEntry::date.desc())
        .order_by(VdsEntry::id.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "VdsRegistry/Index",
        props! {
            vdsEntries => vds_entries,
            selectedStation => selected_station.unwrap_or_else(|| "All Stations".to_owned()),
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<VdsEntryInput>,
) -> laravel::Result<Redirect> {
    ensure_station_access(&user, &input.station_id)?;

    create!(VdsEntry {
        user_id: Some(user.id),
        created_by: &user.name,
        ..input
    })
    .await?;

    inertia::flash("toast", "VDS entry added")?;

    Ok(Redirect::back())
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut vds_entry: VdsEntry,
    Valid(input): Valid<VdsEntryInput>,
) -> laravel::Result<Redirect> {
    user.authorize(VdsEntryPolicy::update, &vds_entry).await?;
    ensure_station_access(&user, &input.station_id)?;

    update!(vds_entry { ..input }).await?;
    inertia::flash("toast", "VDS entry updated")?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(user): Authenticated<User>, vds_entry: VdsEntry) -> laravel::Result<Redirect> {
    user.authorize(VdsEntryPolicy::delete, &vds_entry).await?;
    vds_entry.delete().await?;
    inertia::flash("toast", "VDS entry deleted")?;

    Ok(Redirect::back())
}
