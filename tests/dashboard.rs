use app::models::{ShiftDeposit, User};
use laravel::db::Json;
use laravel::testing::prelude::*;

#[laravel::test]
async fn dashboard_renders_station_scoped_data_for_clerk(app: Application) -> laravel::Result<()> {
    let clerk = User::factory()
        .state(|u, _| u.assigned_stations(Some(Json(vec!["VLX-AG1".to_owned()]))))
        .create()
        .await?;

    ShiftDeposit::factory()
        .state(|d, _| d.station_id("VLX-AG1").deposit_slip_ref("DS-AG1-01"))
        .create()
        .await?;

    ShiftDeposit::factory()
        .state(|d, _| d.station_id("VLX-AG2").deposit_slip_ref("DS-AG2-99"))
        .create()
        .await?;

    app.get("/dashboard")
        .acting_as(&clerk)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard/Index")
        .has("deposits")
        .has("collections")
        .has("bankPickups")
        .has("vdsEntries")
        .has("dsrReports")
        .equals("selectedStation", "All Stations")
        .equals("deposits.0.depositSlipRef", "DS-AG1-01");

    app.get("/dashboard?station=VLX-AG1")
        .acting_as(&clerk)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("selectedStation", "VLX-AG1");

    app.get("/dashboard?station=VLX-AG2")
        .acting_as(&clerk)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn admin_can_view_all_stations_on_dashboard(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.get("/dashboard")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard/Index")
        .equals("selectedStation", "All Stations");

    Ok(())
}
