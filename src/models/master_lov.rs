use laravel::auth::policy;
use laravel::db::Json;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::User;

#[model]
#[serde(rename_all = "camelCase")]
pub struct MasterLov {
    pub id: u64,
    pub category: String,
    pub items: Json<Vec<String>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

pub struct MasterLovPolicy;

#[policy]
impl MasterLovPolicy {
    pub fn update(user: &User) -> bool {
        user.is_active && user.is_admin()
    }
}

#[factory(MasterLov)]
pub struct MasterLovFactory;

impl MasterLovFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<MasterLov> {
        create!(MasterLov {
            category: fake.unique().slug(),
            items: Json(vec!["VLX-AG1".to_owned(), "VLX-AG2".to_owned()]),
        })
    }
}
