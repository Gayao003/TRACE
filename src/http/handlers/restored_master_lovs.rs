use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::prelude::*;

use crate::actions::master_lovs;
use crate::models::{MasterLovPolicy, User};

pub async fn store(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    user.authorize(MasterLovPolicy::update, ()).await?;

    master_lovs::restore_defaults().await?;
    inertia::flash("toast", "Master Data LoVs restored to TRACE defaults")?;

    Ok(Redirect::back())
}
