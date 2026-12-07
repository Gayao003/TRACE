use app::models::{ShiftCollection, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn user_can_crud_shift_collections(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.get("/shift-collections")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("ShiftCollections/Index")
        .has("collections");

    app.post("/shift-collections")
        .acting_as(&admin)
        .from("/shift-collections")
        .json(json!({
            "date": "2026-11-12",
            "stationId": "VLX-AG1",
            "shift": "1st Shift",
            "customer": "A.V.G. LOGISTICS",
            "purpose": "AR Collection",
            "depositSlipRef": "COL-SLIP-01",
            "soaRef": "SOA-2026-11",
            "paymentType": "Check",
            "crArNo": "CR-8891",
            "amount": 15250.75,
            "checkNo": "CHK-00921",
            "checkDate": "2026-11-15",
            "issuingBank": "Metrobank",
            "remarks": "Cleared batch",
        }))
        .await
        .assert_redirect_to("/shift-collections");

    let created = ShiftCollection::first_where(ShiftCollection::cr_ar_no.eq("CR-8891"))
        .await?
        .expect("created collection");

    app.put(format!("/shift-collections/{}", created.id))
        .acting_as(&admin)
        .from("/shift-collections")
        .json(json!({
            "date": "2026-11-12",
            "stationId": "VLX-AG1",
            "shift": "2nd Shift",
            "customer": "A.V.G. LOGISTICS",
            "purpose": "AR Collection",
            "depositSlipRef": "COL-SLIP-01",
            "soaRef": "SOA-2026-11",
            "paymentType": "PayMaya",
            "crArNo": "CR-8891",
            "amount": 16000.00,
            "mayaPaymentRef": "MAYA-77441",
            "remarks": "Updated to Maya",
        }))
        .await
        .assert_redirect_to("/shift-collections");

    app.assert_database_has(
        "shift_collections",
        json!({
            "id": created.id,
            "payment_type": "PayMaya",
            "maya_payment_ref": "MAYA-77441",
        }),
    )
    .await;

    app.delete(format!("/shift-collections/{}", created.id))
        .acting_as(&admin)
        .from("/shift-collections")
        .await
        .assert_redirect_to("/shift-collections");

    app.assert_model_missing(&created).await;

    Ok(())
}
