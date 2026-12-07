use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::actions;
use crate::models::User;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let can_manage_admin = user.as_ref().is_some_and(User::is_admin);
        let lovs = if user.is_some() {
            Some(actions::master_lovs::load_config().await?)
        } else {
            None
        };

        Ok(props! {
            appName => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            auth => json!({
                "user": user,
                "canManageAdmin": can_manage_admin,
            }),
            if let Some(lovs) = lovs {
                lovs,
            }
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }
}
