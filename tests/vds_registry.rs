use app::models::{User, VdsEntry};
use laravel::testing::prelude::*;

#[laravel::test]
async fn user_can_crud_vds_entries(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.get("/vds-registry")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("VdsRegistry/Index")
        .has("vdsEntries");

    app.post("/vds-registry")
        .acting_as(&admin)
        .from("/vds-registry")
        .json(json!({
            "stationId": "VLX-AG2",
            "date": "2026-11-14",
            "depositSlipRef": "DS-AG2-440",
            "vdsRefNo": "VDS-99881",
            "depositDate": "2026-11-15",
            "depositTime": "09:15",
            "depositType": "Cash",
            "amount": 124500.00,
        }))
        .await
        .assert_redirect_to("/vds-registry");

    let created = VdsEntry::first_where(VdsEntry::vds_ref_no.eq("VDS-99881"))
        .await?
        .expect("created vds entry");

    app.put(format!("/vds-registry/{}", created.id))
        .acting_as(&admin)
        .from("/vds-registry")
        .json(json!({
            "stationId": "VLX-AG2",
            "date": "2026-11-14",
            "depositSlipRef": "DS-AG2-440",
            "vdsRefNo": "VDS-99881-REV",
            "depositDate": "2026-11-15",
            "depositTime": "10:00",
            "depositType": "Check",
            "amount": 125000.00,
        }))
        .await
        .assert_redirect_to("/vds-registry");

    app.assert_database_has(
        "vds_entries",
        json!({
            "id": created.id,
            "vds_ref_no": "VDS-99881-REV",
            "deposit_type": "Check",
        }),
    )
    .await;

    app.delete(format!("/vds-registry/{}", created.id))
        .acting_as(&admin)
        .from("/vds-registry")
        .await
        .assert_redirect_to("/vds-registry");

    app.assert_model_missing(&created).await;

    Ok(())
}
