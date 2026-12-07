use app::models::{BankPickup, BankPickupStatus, User};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

#[laravel::test]
async fn user_can_crud_bank_pickups(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.get("/bank-pickups")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("BankPickups/Index")
        .has("bankPickups");

    app.post("/bank-pickups")
        .acting_as(&admin)
        .from("/bank-pickups")
        .json(json!({
            "stationId": "VLX-AG1",
            "pickUpDate": "2026-11-18",
            "pickUpTime": "14:30",
            "bankRepresentative": "Juan Dela Cruz",
            "depositSlipRef": "BP-SLIP-101",
            "depositType": "Cash",
            "slipAmount": 90000.00,
            "countedAmount": 89950.00,
            "status": "In-transit",
        }))
        .await
        .assert_redirect_to("/bank-pickups");

    let created = BankPickup::first_where(BankPickup::deposit_slip_ref.eq("BP-SLIP-101"))
        .await?
        .expect("created bank pickup");

    app.put(format!("/bank-pickups/{}", created.id))
        .acting_as(&admin)
        .from("/bank-pickups")
        .json(json!({
            "stationId": "VLX-AG1",
            "pickUpDate": "2026-11-18",
            "pickUpTime": "14:30",
            "bankRepresentative": "Juan Dela Cruz",
            "depositSlipRef": "BP-SLIP-101",
            "depositType": "Cash",
            "slipAmount": 90000.00,
            "countedAmount": 90000.00,
            "status": "Deposited",
        }))
        .await
        .assert_redirect_to("/bank-pickups");

    app.assert_database_has(
        "bank_pickups",
        json!({
            "id": created.id,
            "status": "Deposited",
        }),
    )
    .await;

    app.delete(format!("/bank-pickups/{}", created.id))
        .acting_as(&admin)
        .from("/bank-pickups")
        .await
        .assert_redirect_to("/bank-pickups");

    app.assert_model_missing(&created).await;

    Ok(())
}

#[laravel::test]
async fn settle_due_marks_past_pickups_on_weekdays_and_skips_weekends(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    let past = BankPickup::factory()
        .state(|p, _| {
            p.pick_up_date(Date::constant(2026, 11, 20))
                .status(BankPickupStatus::InTransit)
        })
        .create()
        .await?;

    let same_day = BankPickup::factory()
        .state(|p, _| {
            p.pick_up_date(Date::constant(2026, 11, 23))
                .status(BankPickupStatus::InTransit)
        })
        .create()
        .await?;

    // 2026-11-22 10:00 Manila (02:00 UTC) is a Sunday -> should skip settlement
    let sunday: Timestamp = "2026-11-22T02:00:00Z".parse().unwrap();
    app.travel_to(sunday);

    app.post("/bank-pickups/settle-due")
        .acting_as(&admin)
        .from("/bank-pickups")
        .await
        .assert_redirect_to("/bank-pickups");

    app.assert_database_has("bank_pickups", json!({ "id": past.id, "status": "In-transit" }))
        .await;

    // 2026-11-23 10:00 Manila (02:00 UTC) is a Monday -> settles past-date pickup, leaves same-day untouched
    let monday: Timestamp = "2026-11-23T02:00:00Z".parse().unwrap();
    app.travel_to(monday);

    app.post("/bank-pickups/settle-due")
        .acting_as(&admin)
        .from("/bank-pickups")
        .await
        .assert_redirect_to("/bank-pickups");

    app.assert_database_has("bank_pickups", json!({ "id": past.id, "status": "Deposited" }))
        .await;

    app.assert_database_has("bank_pickups", json!({ "id": same_day.id, "status": "In-transit" }))
        .await;

    Ok(())
}
