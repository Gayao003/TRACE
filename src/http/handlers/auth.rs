use laravel::auth::{Auth, Passwords};
use laravel::db::Json;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use crate::http::handlers::dashboard;
use crate::models::{User, UserRole};

#[laravel::input]
#[validate(anyone)]
pub struct LoginInput {
    #[validate(required, max_length(255))]
    pub identifier: String,
    #[validate(required)]
    pub password: Password,
    #[serde(default)]
    pub remember: bool,
}

#[laravel::input]
#[validate(anyone)]
pub struct RegisterInput {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    pub email: String,
    #[validate(required, password)]
    pub password: Password,
}

#[laravel::input]
#[validate(anyone)]
pub struct ForgotPasswordInput {
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct ResetPasswordInput {
    #[validate(required)]
    pub token: String,
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
    #[validate(required, password, confirmed)]
    pub password: Password,
}

#[laravel::query]
pub struct ResetLinkQuery {
    #[default]
    pub email: String,
}

#[laravel::auth::page(login)]
pub async fn show_login() -> Page {
    inertia::render("Auth/Login", props! {})
}

pub async fn login(auth: Auth<User>, input: ValidRequest<LoginInput>) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(10);
    let identifier = input.identifier.trim().to_lowercase();
    let key = format!("login:{identifier}|{}", input.request().ip());

    rate_limit::check(&key, limit).await??;

    let candidate = if identifier.contains('@') {
        User::first_where(User::email.eq(&identifier)).await?
    } else {
        User::first_where(User::username.eq(&identifier)).await?
    };

    let Some(matched) = candidate else {
        rate_limit::hit(&key, limit).await?;
        invalid!(identifier => "These credentials do not match our records.");
    };

    let Some(user) = auth.validate(&matched.email, &input.password).await? else {
        rate_limit::hit(&key, limit).await?;
        invalid!(identifier => "These credentials do not match our records.");
    };

    if !user.is_active {
        invalid!(identifier => "Your account has been deactivated. Contact an administrator.");
    }

    rate_limit::clear(&key).await?;
    auth.login(&user).remember(input.remember).await?;
    inertia::flash("toast", "Signed in successfully")?;

    Ok(Redirect::intended(dashboard::show, ()))
}

pub async fn register(auth: Auth<User>, Valid(input): Valid<RegisterInput>) -> laravel::Result<Redirect> {
    let username = input.email.split('@').next().unwrap_or("operator").to_owned();

    let unique_username = if User::query().filter(User::username.eq(&username)).exists().await? {
        None
    } else {
        Some(username)
    };

    let user = create!(User {
        name: input.name,
        username: unique_username,
        email: input.email,
        role: UserRole::StationClerk,
        assigned_stations: Some(Json(vec!["All Stations".to_owned()])),
        is_active: true,
        password: &input.password,
    })
    .await?;

    auth.login(&user).await?;
    inertia::flash("toast", "Account created & signed in")?;

    Ok(redirect!(dashboard::show))
}

pub async fn logout(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia.clear_history();

    Ok(redirect!(show_login))
}

pub async fn send_reset_link(
    passwords: Passwords<User>,
    Valid(form): Valid<ForgotPasswordInput>,
) -> laravel::Result<Redirect> {
    passwords.send_reset_link(&form.email).await?;

    Ok(Redirect::back().with(
        "status",
        "If that email has an account, we've sent it a password reset link.",
    ))
}

#[laravel::auth::page(reset_password)]
pub async fn show_reset_password(
    Params(token): Params<String>,
    Query(ResetLinkQuery { email }): Query<ResetLinkQuery>,
) -> Page {
    inertia::render("Auth/ResetPassword", props! { token, email })
}

pub async fn reset_password(
    passwords: Passwords<User>,
    Valid(form): Valid<ResetPasswordInput>,
) -> laravel::Result<Redirect> {
    passwords.reset(&form.email, &form.token, &form.password).await?;

    Ok(redirect!(show_login).with("status", "Your password has been reset."))
}
