use laravel::db::{Json, seeder};
use laravel::model::create;

use crate::models::{User, UserRole};

#[seeder(without_events)]
pub async fn users() -> laravel::Result<()> {
    User::first_or_create(
        User::email.eq("admin@trace.local"),
        create!(User {
            name: "System Administrator",
            username: Some("admin".to_owned()),
            role: UserRole::Admin,
            assigned_stations: Some(Json(vec!["All Stations".to_owned()])),
            is_active: true,
            email_verified_at: laravel::now(),
            password: "admin",
            ..
        }),
    )
    .await?;

    User::first_or_create(
        User::email.eq("supervisor@trace.local"),
        create!(User {
            name: "Operations Supervisor",
            username: Some("supervisor".to_owned()),
            role: UserRole::Supervisor,
            assigned_stations: Some(Json(vec!["All Stations".to_owned()])),
            is_active: true,
            email_verified_at: laravel::now(),
            password: "password",
            ..
        }),
    )
    .await?;

    User::first_or_create(
        User::email.eq("clerk@trace.local"),
        create!(User {
            name: "Agusan 1 Clerk",
            username: Some("clerk".to_owned()),
            role: UserRole::StationClerk,
            assigned_stations: Some(Json(vec!["VLX-AG1".to_owned()])),
            is_active: true,
            email_verified_at: laravel::now(),
            password: "password",
            ..
        }),
    )
    .await?;

    Ok(())
}
