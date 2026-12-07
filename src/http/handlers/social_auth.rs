use laravel::auth::Auth;
use laravel::auth::social::{self, Provider};
use laravel::db::Json;
use laravel::inertia;
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::http::handlers::{auth as auth_handler, dashboard};
use crate::models::{User, UserRole};

pub async fn redirect() -> laravel::Result<Redirect> {
    social::redirect(Provider::GOOGLE)
}

pub async fn callback(auth: Auth<User>) -> laravel::Result<Redirect> {
    let profile = social::user(Provider::GOOGLE).await?;

    let Some(user) = find_or_create_user(&profile).await? else {
        return Ok(redirect!(auth_handler::show_login).with("status", "We couldn't confirm your Google email address."));
    };

    if !user.is_active {
        return Ok(redirect!(auth_handler::show_login)
            .with("status", "Your account has been deactivated. Contact an administrator."));
    }

    auth.login(&user).remember(true).await?;
    inertia::flash("toast", "Signed in with Google")?;

    Ok(Redirect::intended(dashboard::show, ()))
}

async fn find_or_create_user(profile: &social::User) -> laravel::Result<Option<User>> {
    let linked = User::first_where(User::provider.eq(&profile.provider) & User::provider_id.eq(&profile.id)).await?;

    if linked.is_some() {
        return Ok(linked);
    }

    let Some(email) = profile.verified_email() else {
        return Ok(None);
    };

    if let Some(mut user) = User::first_where(User::email.eq(email)).await? {
        update!(user {
            provider: Some(profile.provider.clone()),
            provider_id: Some(profile.id.clone()),
            email_verified_at: user.email_verified_at.or_else(|| Some(laravel::now().into())),
        })
        .await?;
        return Ok(Some(user));
    }

    let name = profile
        .name
        .as_deref()
        .filter(|n| !n.trim().is_empty())
        .unwrap_or(email);

    let created = create!(User {
        name: name.to_owned(),
        username: None::<String>,
        email: email.to_owned(),
        role: UserRole::StationClerk,
        assigned_stations: Some(Json(vec!["VLX-AG1".to_owned()])),
        is_active: true,
        email_verified_at: Some(laravel::now()),
        password: None,
        provider: Some(profile.provider.clone()),
        provider_id: Some(profile.id.clone()),
    })
    .await?;

    Ok(Some(created))
}
