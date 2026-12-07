use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::master_lovs;
use crate::models::{MasterLovPolicy, User};

#[laravel::input]
#[validate(authorize(MasterLovPolicy::update))]
pub struct UpdateMasterLovInput {
    #[validate(
        required,
        one_of(
            "stations",
            "shifts",
            "sources",
            "deposit_types",
            "purposes",
            "payment_types",
            "products",
            "reading_types",
            "credit_customers"
        )
    )]
    pub category: String,
    #[serde(default)]
    #[validate(max_items(2000), each(required, max_length(255)))]
    pub items: Vec<String>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(MasterLovPolicy::update, ()).await?;

    Ok(inertia::render("MasterData/Index", props! {}))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<UpdateMasterLovInput>,
) -> laravel::Result<Redirect> {
    user.authorize(MasterLovPolicy::update, ()).await?;

    let cleaned: Vec<String> = input
        .items
        .into_iter()
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
        .collect();

    master_lovs::upsert_category(&input.category, cleaned).await?;
    inertia::flash("toast", "Master Data list updated")?;

    Ok(Redirect::back())
}
