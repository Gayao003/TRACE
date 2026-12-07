use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_redirected_to_login_on_protected_routes(app: Application) {
    app.get("/dashboard").await.assert_redirect_to("/login");
    app.get("/shift-deposits").await.assert_redirect_to("/login");
    app.get("/users").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn login_page_renders_for_guests(app: Application) {
    app.get("/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Auth/Login");
}

#[laravel::test]
async fn user_can_log_in_with_username_or_email(app: Application) -> laravel::Result<()> {
    let user = User::factory()
        .state(|u, _| u.username(Some("clerk_agu1".to_owned())).email("clerk1@trace.local"))
        .create()
        .await?;

    app.post("/login")
        .form([("identifier", "clerk_agu1"), ("password", "password")])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user);

    app.post("/logout").await.assert_redirect_to("/login").assert_guest();

    app.post("/login")
        .form([("identifier", "clerk1@trace.local"), ("password", "password")])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn invalid_password_or_inactive_user_cannot_log_in(app: Application) -> laravel::Result<()> {
    let _active = User::factory()
        .state(|u, _| u.username(Some("active_op".to_owned())))
        .create()
        .await?;

    app.post("/login")
        .from("/login")
        .form([("identifier", "active_op"), ("password", "wrong-password")])
        .await
        .assert_redirect_back_with_errors(&["identifier"])
        .assert_guest();

    let _inactive = User::factory()
        .inactive()
        .state(|u, _| u.username(Some("inactive_op".to_owned())))
        .create()
        .await?;

    app.post("/login")
        .from("/login")
        .form([("identifier", "inactive_op"), ("password", "password")])
        .await
        .assert_redirect_back_with_errors(&["identifier"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn user_can_self_register_as_station_clerk(app: Application) {
    app.post("/register")
        .form([
            ("name", "New Clerk"),
            ("email", "newclerk@trace.local"),
            ("password", "VeryStrongPass123!"),
        ])
        .await
        .assert_redirect_to("/dashboard");

    app.assert_database_has(
        "users",
        json!({
            "email": "newclerk@trace.local",
            "role": "station_clerk",
            "is_active": true,
        }),
    )
    .await;
}

#[laravel::test]
async fn user_can_sign_in_with_google_social_login(app: Application) -> laravel::Result<()> {
    use laravel::auth::social::{self, Provider};

    let social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-trace-123")
            .name("Google Operator")
            .verified_email("google-op@trace.local"),
    );

    app.get("/auth/google/redirect").await.assert_redirect();
    social.assert_redirected(Provider::GOOGLE);

    app.get("/api/auth/callback/google")
        .await
        .assert_redirect_to("/dashboard");

    app.assert_database_has(
        "users",
        json!({
            "email": "google-op@trace.local",
            "provider": "google",
            "provider_id": "google-trace-123",
            "role": "station_clerk",
            "is_active": true,
        }),
    )
    .await;

    Ok(())
}
