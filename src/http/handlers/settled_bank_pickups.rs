use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::prelude::*;

use crate::actions::bank_pickups::{SettleDueOutcome, settle_due};
use crate::models::{BankPickupPolicy, User};

pub async fn store(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    user.authorize(BankPickupPolicy::create, ()).await?;

    match settle_due(&user).await? {
        SettleDueOutcome::Weekend => {
            inertia::flash(
                "toast",
                "Today is a weekend — banking deposits settle on the next business day.",
            )?;
        }
        SettleDueOutcome::NoneDue => {
            inertia::flash("toast", "No overdue In-transit pickups to mark as Deposited.")?;
        }
        SettleDueOutcome::Settled(count) => {
            inertia::flash("toast", format!("Marked {count} past-date pickup(s) as Deposited"))?;
        }
    }

    Ok(Redirect::back())
}
