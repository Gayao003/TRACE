use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::actions::station_scope::{allowed_stations, ensure_station_access};
use crate::http::handlers::shift_deposits::RegistryFilter;
use crate::models::{ShiftCollection, ShiftCollectionPolicy, User};

#[laravel::input]
#[validate(authorize(ShiftCollectionPolicy::create))]
#[serde(rename_all = "camelCase")]
pub struct ShiftCollectionInput {
    #[validate(required)]
    pub date: Date,
    #[validate(required, max_length(64))]
    pub station_id: String,
    #[validate(required, max_length(64))]
    pub shift: String,
    #[validate(required, max_length(255))]
    pub customer: String,
    #[validate(required, max_length(128))]
    pub purpose: String,
    #[validate(max_length(128))]
    pub deposit_slip_ref: Option<String>,
    #[validate(max_length(128))]
    pub soa_ref: Option<String>,
    #[validate(required, max_length(64))]
    pub payment_type: String,
    #[validate(max_length(128))]
    pub cr_ar_no: Option<String>,
    #[validate(required, min_value(0))]
    pub amount: Decimal,
    #[validate(max_length(128))]
    pub maya_payment_ref: Option<String>,
    #[validate(max_length(128))]
    pub check_no: Option<String>,
    #[validate(max_length(64))]
    pub check_date: Option<String>,
    #[validate(max_length(128))]
    pub issuing_bank: Option<String>,
    #[validate(max_length(1000))]
    pub remarks: Option<String>,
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

    let collections = ShiftCollection::query()
        .filter(station_scope.map(|s| ShiftCollection::station_id.is_in(s)))
        .filter(selected_station.as_ref().map(|s| ShiftCollection::station_id.eq(s)))
        .order_by(ShiftCollection::date.desc())
        .order_by(ShiftCollection::id.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "ShiftCollections/Index",
        props! {
            collections,
            selectedStation => selected_station.unwrap_or_else(|| "All Stations".to_owned()),
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<ShiftCollectionInput>,
) -> laravel::Result<Redirect> {
    ensure_station_access(&user, &input.station_id)?;

    create!(ShiftCollection {
        user_id: Some(user.id),
        date: input.date,
        station_id: input.station_id,
        shift: input.shift,
        customer: input.customer,
        purpose: input.purpose,
        deposit_slip_ref: input.deposit_slip_ref.unwrap_or_default(),
        soa_ref: input.soa_ref.unwrap_or_default(),
        payment_type: input.payment_type,
        cr_ar_no: input.cr_ar_no.unwrap_or_default(),
        amount: input.amount,
        maya_payment_ref: input.maya_payment_ref.unwrap_or_default(),
        check_no: input.check_no.unwrap_or_default(),
        check_date: input.check_date.unwrap_or_default(),
        issuing_bank: input.issuing_bank.unwrap_or_default(),
        remarks: input.remarks,
        created_by: &user.name,
    })
    .await?;

    inertia::flash("toast", "Collection saved successfully")?;

    Ok(Redirect::back())
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut shift_collection: ShiftCollection,
    Valid(input): Valid<ShiftCollectionInput>,
) -> laravel::Result<Redirect> {
    user.authorize(ShiftCollectionPolicy::update, &shift_collection).await?;
    ensure_station_access(&user, &input.station_id)?;

    update!(shift_collection {
        date: input.date,
        station_id: input.station_id,
        shift: input.shift,
        customer: input.customer,
        purpose: input.purpose,
        deposit_slip_ref: input.deposit_slip_ref.unwrap_or_default(),
        soa_ref: input.soa_ref.unwrap_or_default(),
        payment_type: input.payment_type,
        cr_ar_no: input.cr_ar_no.unwrap_or_default(),
        amount: input.amount,
        maya_payment_ref: input.maya_payment_ref.unwrap_or_default(),
        check_no: input.check_no.unwrap_or_default(),
        check_date: input.check_date.unwrap_or_default(),
        issuing_bank: input.issuing_bank.unwrap_or_default(),
        remarks: input.remarks,
    })
    .await?;

    inertia::flash("toast", "Collection updated successfully")?;

    Ok(Redirect::back())
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    shift_collection: ShiftCollection,
) -> laravel::Result<Redirect> {
    user.authorize(ShiftCollectionPolicy::delete, &shift_collection).await?;
    shift_collection.delete().await?;
    inertia::flash("toast", "Collection record deleted")?;

    Ok(Redirect::back())
}
