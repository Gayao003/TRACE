use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::station_scope::allowed_stations;
use crate::models::{BankPickup, DsrReport, ShiftCollection, ShiftDeposit, User, VdsEntry};

#[laravel::query]
pub struct DashboardFilter {
    pub station: Option<String>,
}

#[laravel::auth::page(home)]
pub async fn show(
    Authenticated(user): Authenticated<User>,
    Query(filter): Query<DashboardFilter>,
) -> laravel::Result<Page> {
    let station_scope = allowed_stations(&user);
    let selected_station = filter.station.filter(|s| !s.is_empty() && s != "All Stations");

    if let Some(ref st) = selected_station
        && !user.can_access_station(st)
    {
        laravel::abort!(403, "You are not assigned to station {st}.");
    }

    let deposits_fut = ShiftDeposit::query()
        .filter(station_scope.clone().map(|s| ShiftDeposit::station_id.is_in(s)))
        .filter(selected_station.as_ref().map(|s| ShiftDeposit::station_id.eq(s)))
        .order_by(ShiftDeposit::date.desc())
        .order_by(ShiftDeposit::id.desc())
        .get();

    let collections_fut = ShiftCollection::query()
        .filter(station_scope.clone().map(|s| ShiftCollection::station_id.is_in(s)))
        .filter(selected_station.as_ref().map(|s| ShiftCollection::station_id.eq(s)))
        .order_by(ShiftCollection::date.desc())
        .order_by(ShiftCollection::id.desc())
        .get();

    let bank_pickups_fut = BankPickup::query()
        .filter(station_scope.clone().map(|s| BankPickup::station_id.is_in(s)))
        .filter(selected_station.as_ref().map(|s| BankPickup::station_id.eq(s)))
        .order_by(BankPickup::pick_up_date.desc())
        .order_by(BankPickup::id.desc())
        .get();

    let vds_entries_fut = VdsEntry::query()
        .filter(station_scope.clone().map(|s| VdsEntry::station_id.is_in(s)))
        .filter(selected_station.as_ref().map(|s| VdsEntry::station_id.eq(s)))
        .order_by(VdsEntry::date.desc())
        .order_by(VdsEntry::id.desc())
        .get();

    let dsr_reports_fut = DsrReport::query()
        .filter(station_scope.map(|s| DsrReport::station_id.is_in(s)))
        .filter(selected_station.as_ref().map(|s| DsrReport::station_id.eq(s)))
        .order_by(DsrReport::date.desc())
        .order_by(DsrReport::id.desc())
        .get();

    let (deposits, collections, bank_pickups, vds_entries, dsr_reports) = tokio::try_join!(
        deposits_fut,
        collections_fut,
        bank_pickups_fut,
        vds_entries_fut,
        dsr_reports_fut
    )?;

    Ok(inertia::render(
        "Dashboard/Index",
        props! {
            deposits,
            collections,
            bankPickups => bank_pickups,
            vdsEntries => vds_entries,
            dsrReports => dsr_reports,
            selectedStation => selected_station.unwrap_or_else(|| "All Stations".to_owned()),
        },
    ))
}
