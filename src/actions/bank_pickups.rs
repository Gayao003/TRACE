use laravel::model::update;
use laravel::time::civil::Weekday;

use crate::models::{BankPickup, BankPickupStatus, User};

pub enum SettleDueOutcome {
    Weekend,
    NoneDue,
    Settled(usize),
}

pub async fn settle_due(user: &User) -> laravel::Result<SettleDueOutcome> {
    let manila_now = laravel::now().in_tz("Asia/Manila")?;
    let today = manila_now.date();

    if matches!(today.weekday(), Weekday::Saturday | Weekday::Sunday) {
        return Ok(SettleDueOutcome::Weekend);
    }

    let mut query = BankPickup::query()
        .filter(BankPickup::status.eq(BankPickupStatus::InTransit))
        .filter(BankPickup::pick_up_date.lt(today));

    if !user.is_admin() {
        let stations = user.assigned_stations_list();
        if !stations.iter().any(|s| s == "All Stations") {
            query = query.filter(BankPickup::station_id.is_in(stations));
        }
    }

    let affected = update!(query {
        status: BankPickupStatus::Deposited,
    })
    .await?;

    if affected == 0 {
        Ok(SettleDueOutcome::NoneDue)
    } else {
        Ok(SettleDueOutcome::Settled(affected as usize))
    }
}
