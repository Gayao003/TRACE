use app::models::{ShiftDeposit, User};
use laravel::db::Json;
use laravel::testing::prelude::*;

#[laravel::test]
async fn clerk_can_list_create_update_and_delete_shift_deposits(app: Application) -> laravel::Result<()> {
    let clerk = User::factory()
        .state(|u, _| u.assigned_stations(Some(Json(vec!["VLX-AG1".to_owned()]))))
        .create()
        .await?;

    app.get("/shift-deposits")
        .acting_as(&clerk)
        .await
        .assert_ok()
        .assert_inertia()
        .component("ShiftDeposits/Index")
        .has("deposits");

    app.post("/shift-deposits")
        .acting_as(&clerk)
        .from("/shift-deposits")
        .json(json!({
            "stationId": "VLX-AG1",
            "date": "2026-11-10",
            "shift": "1st Shift",
            "depositSlipRef": "DS-2026-001",
            "source": "Fuel Sales",
            "amount": 48500.50,
            "depositType": "Cash",
            "bankName": "BDO Unibank",
            "bankAccountNo": "001234567890",
        }))
        .await
        .assert_redirect_to("/shift-deposits");

    let created = ShiftDeposit::first_where(ShiftDeposit::deposit_slip_ref.eq("DS-2026-001"))
        .await?
        .expect("created deposit");

    app.put(format!("/shift-deposits/{}", created.id))
        .acting_as(&clerk)
        .from("/shift-deposits")
        .json(json!({
            "stationId": "VLX-AG1",
            "date": "2026-11-10",
            "shift": "2nd Shift",
            "depositSlipRef": "DS-2026-001",
            "source": "Fuel Sales",
            "amount": 51200.00,
            "depositType": "Cash",
            "bankName": "BDO Unibank",
            "bankAccountNo": "001234567890",
        }))
        .await
        .assert_redirect_to("/shift-deposits");

    app.assert_database_has(
        "shift_deposits",
        json!({
            "id": created.id,
            "shift": "2nd Shift",
        }),
    )
    .await;

    app.delete(format!("/shift-deposits/{}", created.id))
        .acting_as(&clerk)
        .from("/shift-deposits")
        .await
        .assert_redirect_to("/shift-deposits");

    app.assert_model_missing(&created).await;

    Ok(())
}

#[laravel::test]
async fn clerk_cannot_mutate_unassigned_station_deposit_or_submit_invalid_amount(
    app: Application,
) -> laravel::Result<()> {
    let clerk = User::factory()
        .state(|u, _| u.assigned_stations(Some(Json(vec!["VLX-AG1".to_owned()]))))
        .create()
        .await?;

    let other_deposit = ShiftDeposit::factory()
        .state(|d, _| d.station_id("VLX-AG2"))
        .create()
        .await?;

    app.post("/shift-deposits")
        .acting_as(&clerk)
        .json(json!({
            "stationId": "VLX-AG2",
            "date": "2026-11-10",
            "shift": "1st Shift",
            "depositSlipRef": "DS-UNAUTH",
            "source": "Fuel Sales",
            "amount": 1000.0,
            "depositType": "Cash",
            "bankName": "BDO Unibank",
            "bankAccountNo": "001234567890",
        }))
        .await
        .assert_forbidden();

    app.delete(format!("/shift-deposits/{}", other_deposit.id))
        .acting_as(&clerk)
        .await
        .assert_forbidden();

    app.post("/shift-deposits")
        .acting_as(&clerk)
        .json(json!({
            "stationId": "VLX-AG1",
            "date": "2026-11-10",
            "shift": "1st Shift",
            "depositSlipRef": "",
            "source": "Fuel Sales",
            "amount": 0,
            "depositType": "Cash",
            "bankName": "BDO Unibank",
            "bankAccountNo": "001234567890",
        }))
        .await
        .assert_status(422);

    Ok(())
}
