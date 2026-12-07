use app::models::{DsrReport, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn user_can_crud_dsr_reports_and_compute_server_variance(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.get("/dsr-fuel-sales")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("DsrReports/Index")
        .has("dsrReports");

    app.post("/dsr-fuel-sales")
        .acting_as(&admin)
        .from("/dsr-fuel-sales")
        .json(json!({
            "stationId": "VLX-AG1",
            "station": "AGU 1",
            "date": "2026-11-16",
            "shift": "1st Shift",
            "cashToBeAccounted": 100000.00,
            "cashOnHand": 99750.00,
            "dateDeposited": "2026-11-17",
            "cashDeposited": 99750.00,
            "debit": 12000.00,
            "credit": 8500.00,
            "gcash": 3100.00,
            "paymaya": 2400.00,
            "reconcilingItems": [
                { "item": "PO Fleet Voucher", "amount": 250.00 },
                { "item": "", "amount": 0 }
            ],
        }))
        .await
        .assert_redirect_to("/dsr-fuel-sales");

    let created = DsrReport::first_where(DsrReport::station_id.eq("VLX-AG1"))
        .await?
        .expect("created dsr report");

    assert_eq!(created.variance.to_string(), "-250.00");
    assert_eq!(created.reconciling_items.0.len(), 1);
    assert_eq!(created.reconciling_items.0[0].item, "PO Fleet Voucher");

    app.put(format!("/dsr-fuel-sales/{}", created.id))
        .acting_as(&admin)
        .from("/dsr-fuel-sales")
        .json(json!({
            "stationId": "VLX-AG1",
            "station": "AGU 1",
            "date": "2026-11-16",
            "shift": "1st Shift",
            "cashToBeAccounted": 100000.00,
            "cashOnHand": 100000.00,
            "dateDeposited": "2026-11-17",
            "cashDeposited": 100000.00,
            "debit": 12000.00,
            "credit": 8500.00,
            "gcash": 3100.00,
            "paymaya": 2400.00,
            "reconcilingItems": [],
        }))
        .await
        .assert_redirect_to("/dsr-fuel-sales");

    let updated = DsrReport::find(created.id).await?.expect("updated dsr");
    assert_eq!(updated.variance.to_string(), "0");

    app.delete(format!("/dsr-fuel-sales/{}", created.id))
        .acting_as(&admin)
        .from("/dsr-fuel-sales")
        .await
        .assert_redirect_to("/dsr-fuel-sales");

    app.assert_model_missing(&created).await;

    Ok(())
}
