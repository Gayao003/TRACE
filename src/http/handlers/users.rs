use laravel::auth::Authenticated;
use laravel::db::Json;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{User, UserPolicy, UserRole};

#[laravel::input]
#[validate(authorize(UserPolicy::create))]
#[serde(rename_all = "camelCase")]
pub struct StoreUserInput {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(max_length(64), unique(User::username))]
    pub username: Option<String>,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    pub email: String,
    pub role: UserRole,
    #[serde(default)]
    #[validate(max_items(50))]
    pub assigned_stations: Vec<String>,
    #[serde(default = "default_true")]
    pub is_active: bool,
    pub password: Option<Password>,
}

#[laravel::input]
#[validate(authorize(UserPolicy::update, route("user")))]
#[serde(rename_all = "camelCase")]
pub struct UpdateUserInput {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(max_length(64), unique(User::username, ignore = route("user")))]
    pub username: Option<String>,
    pub role: UserRole,
    #[serde(default)]
    #[validate(max_items(50))]
    pub assigned_stations: Vec<String>,
    #[serde(default = "default_true")]
    pub is_active: bool,
}

fn default_true() -> bool {
    true
}

fn normalize_stations(stations: Vec<String>) -> Json<Vec<String>> {
    let cleaned: Vec<String> = stations
        .into_iter()
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
        .collect();

    if cleaned.is_empty() {
        Json(vec!["All Stations".to_owned()])
    } else {
        Json(cleaned)
    }
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(UserPolicy::view_any, ()).await?;

    let users = User::query()
        .order_by(User::created_at.desc())
        .order_by(User::id.desc())
        .get()
        .await?;

    Ok(inertia::render("Users/Index", props! { users }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreUserInput>,
) -> laravel::Result<Redirect> {
    user.authorize(UserPolicy::create, ()).await?;

    let assigned_stations = normalize_stations(input.assigned_stations);

    match input.password {
        Some(ref pw) => {
            create!(User {
                name: input.name,
                username: input.username,
                email: input.email,
                role: input.role,
                assigned_stations: Some(assigned_stations),
                is_active: input.is_active,
                password: pw,
            })
            .await?;
        }
        None => {
            create!(User {
                name: input.name,
                username: input.username,
                email: input.email,
                role: input.role,
                assigned_stations: Some(assigned_stations),
                is_active: input.is_active,
                password: "password",
            })
            .await?;
        }
    }

    inertia::flash("toast", "User added")?;

    Ok(Redirect::back())
}

pub async fn update(
    Authenticated(current_user): Authenticated<User>,
    mut target: User,
    Valid(input): Valid<UpdateUserInput>,
) -> laravel::Result<Redirect> {
    current_user.authorize(UserPolicy::update, &target).await?;

    let assigned_stations = normalize_stations(input.assigned_stations);

    update!(target {
        name: input.name,
        username: input.username,
        role: input.role,
        assigned_stations: Some(assigned_stations),
        is_active: input.is_active,
    })
    .await?;

    inertia::flash("toast", "User updated")?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(current_user): Authenticated<User>, target: User) -> laravel::Result<Redirect> {
    current_user.authorize(UserPolicy::delete, &target).await?;
    target.delete().await?;
    inertia::flash("toast", "User removed")?;

    Ok(Redirect::back())
}
