use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::actions::station_scope::{allowed_stations, ensure_station_access};
use crate::http::handlers::shift_deposits::RegistryFilter;
use crate::models::{BankPickup, BankPickupPolicy, BankPickupStatus, User};

#[laravel::input(fills = BankPickup)]
#[validate(authorize(BankPickupPolicy::create))]
#[serde(rename_all = "camelCase")]
pub struct BankPickupInput {
    #[validate(required, max_length(64))]
    pub station_id: String,
    #[validate(required)]
    pub pick_up_date: Date,
    #[validate(required, max_length(16))]
    pub pick_up_time: String,
    #[validate(required, max_length(128))]
    pub bank_representative: String,
    #[validate(required, max_length(128))]
    pub deposit_slip_ref: String,
    #[validate(required, max_length(64))]
    pub deposit_type: String,
    #[validate(required, min_value(0))]
    pub slip_amount: Decimal,
    #[validate(required, min_value(0))]
    pub counted_amount: Decimal,
    pub status: BankPickupStatus,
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

    let bank_pickups = BankPickup::query()
        .filter(station_scope.map(|s| BankPickup::station_id.is_in(s)))
        .filter(selected_station.as_ref().map(|s| BankPickup::station_id.eq(s)))
        .order_by(BankPickup::pick_up_date.desc())
        .order_by(BankPickup::id.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "BankPickups/Index",
        props! {
            bankPickups => bank_pickups,
            selectedStation => selected_station.unwrap_or_else(|| "All Stations".to_owned()),
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<BankPickupInput>,
) -> laravel::Result<Redirect> {
    ensure_station_access(&user, &input.station_id)?;

    create!(BankPickup {
        user_id: Some(user.id),
        created_by: &user.name,
        ..input
    })
    .await?;

    inertia::flash("toast", "Bank pickup added")?;

    Ok(Redirect::back())
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut bank_pickup: BankPickup,
    Valid(input): Valid<BankPickupInput>,
) -> laravel::Result<Redirect> {
    user.authorize(BankPickupPolicy::update, &bank_pickup).await?;
    ensure_station_access(&user, &input.station_id)?;

    update!(bank_pickup { ..input }).await?;
    inertia::flash("toast", "Bank pickup updated")?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(user): Authenticated<User>, bank_pickup: BankPickup) -> laravel::Result<Redirect> {
    user.authorize(BankPickupPolicy::delete, &bank_pickup).await?;
    bank_pickup.delete().await?;
    inertia::flash("toast", "Bank pickup record deleted")?;

    Ok(Redirect::back())
}
