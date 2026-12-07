use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::actions::station_scope::{allowed_stations, ensure_station_access};
use crate::models::{ShiftDeposit, ShiftDepositPolicy, User};

#[laravel::query]
pub struct RegistryFilter {
    pub station: Option<String>,
}

#[laravel::input(fills = ShiftDeposit)]
#[validate(authorize(ShiftDepositPolicy::create))]
#[serde(rename_all = "camelCase")]
pub struct ShiftDepositInput {
    #[validate(required, max_length(64))]
    pub station_id: String,
    #[validate(required)]
    pub date: Date,
    #[validate(required, max_length(64))]
    pub shift: String,
    #[validate(required, max_length(128))]
    pub deposit_slip_ref: String,
    #[validate(required, max_length(128))]
    pub source: String,
    #[validate(required, min_value(0))]
    pub amount: Decimal,
    #[validate(required, max_length(64))]
    pub deposit_type: String,
    #[validate(required, max_length(128))]
    pub bank_name: String,
    #[validate(required, max_length(128))]
    pub bank_account_no: String,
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

    let deposits = ShiftDeposit::query()
        .filter(station_scope.map(|s| ShiftDeposit::station_id.is_in(s)))
        .filter(selected_station.as_ref().map(|s| ShiftDeposit::station_id.eq(s)))
        .order_by(ShiftDeposit::date.desc())
        .order_by(ShiftDeposit::id.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "ShiftDeposits/Index",
        props! {
            deposits,
            selectedStation => selected_station.unwrap_or_else(|| "All Stations".to_owned()),
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<ShiftDepositInput>,
) -> laravel::Result<Redirect> {
    ensure_station_access(&user, &input.station_id)?;

    create!(ShiftDeposit {
        user_id: Some(user.id),
        created_by: &user.name,
        ..input
    })
    .await?;

    inertia::flash("toast", "Shift deposit added")?;

    Ok(Redirect::back())
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut shift_deposit: ShiftDeposit,
    Valid(input): Valid<ShiftDepositInput>,
) -> laravel::Result<Redirect> {
    user.authorize(ShiftDepositPolicy::update, &shift_deposit).await?;
    ensure_station_access(&user, &input.station_id)?;

    update!(shift_deposit { ..input }).await?;
    inertia::flash("toast", "Shift deposit updated")?;

    Ok(Redirect::back())
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    shift_deposit: ShiftDeposit,
) -> laravel::Result<Redirect> {
    user.authorize(ShiftDepositPolicy::delete, &shift_deposit).await?;
    shift_deposit.delete().await?;
    inertia::flash("toast", "Shift deposit deleted")?;

    Ok(Redirect::back())
}
