use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn station_clerk_cannot_access_master_data_or_users(app: Application) -> laravel::Result<()> {
    let clerk = User::factory().create().await?;

    app.get("/master-data").acting_as(&clerk).await.assert_forbidden();
    app.put("/master-data")
        .acting_as(&clerk)
        .json(json!({ "category": "sources", "items": ["Cash Sale"] }))
        .await
        .assert_forbidden();
    app.post("/master-data/restore")
        .acting_as(&clerk)
        .await
        .assert_forbidden();

    app.get("/users").acting_as(&clerk).await.assert_forbidden();
    app.post("/users")
        .acting_as(&clerk)
        .json(json!({
            "name": "Unauthorized Create",
            "email": "unauth@trace.local",
            "role": "station_clerk",
            "assignedStations": ["VLX-AG1"],
            "isActive": true,
        }))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn admin_can_update_and_restore_master_lovs(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.get("/master-data")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("MasterData/Index");

    app.put("/master-data")
        .acting_as(&admin)
        .from("/master-data")
        .json(json!({
            "category": "sources",
            "items": ["Cash Sale", "Fleet Settlement"],
        }))
        .await
        .assert_redirect_to("/master-data");

    app.assert_database_has("master_lovs", json!({ "category": "sources" }))
        .await;

    app.post("/master-data/restore")
        .acting_as(&admin)
        .from("/master-data")
        .await
        .assert_redirect_to("/master-data");

    Ok(())
}

#[laravel::test]
async fn admin_can_manage_users_and_cannot_delete_self(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.get("/users")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Users/Index")
        .has("users");

    app.post("/users")
        .acting_as(&admin)
        .from("/users")
        .json(json!({
            "name": "Supervisor One",
            "username": "sup_one",
            "email": "sup1@trace.local",
            "role": "supervisor",
            "assignedStations": ["VLX-AG1", "VLX-AG2"],
            "isActive": true,
            "password": "Password123!",
        }))
        .await
        .assert_redirect_to("/users");

    let created = User::first_where(User::email.eq("sup1@trace.local"))
        .await?
        .expect("created user");

    app.put(format!("/users/{}", created.id))
        .acting_as(&admin)
        .from("/users")
        .json(json!({
            "name": "Supervisor Updated",
            "username": "sup_one",
            "role": "supervisor",
            "assignedStations": ["VLX-AG1"],
            "isActive": false,
        }))
        .await
        .assert_redirect_to("/users");

    app.assert_database_has(
        "users",
        json!({
            "id": created.id,
            "name": "Supervisor Updated",
            "is_active": false,
        }),
    )
    .await;

    app.delete(format!("/users/{}", admin.id))
        .acting_as(&admin)
        .await
        .assert_forbidden();

    app.delete(format!("/users/{}", created.id))
        .acting_as(&admin)
        .from("/users")
        .await
        .assert_redirect_to("/users");

    app.assert_model_missing(&created).await;

    Ok(())
}
