use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::{Timestamp, ToSpan, civil::Date};

use crate::models::User;

#[model]
#[serde(rename_all = "camelCase")]
pub struct VdsEntry {
    pub id: u64,
    pub user_id: Option<u64>,
    pub station_id: String,
    pub date: Date,
    pub deposit_slip_ref: String,
    pub vds_ref_no: String,
    pub deposit_date: Date,
    pub deposit_time: String,
    pub deposit_type: String,
    pub amount: Decimal,
    pub created_by: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<Option<User>>,
}

pub struct VdsEntryPolicy;

#[policy]
impl VdsEntryPolicy {
    fn before(user: &User) -> Option<bool> {
        if !user.is_active {
            return Some(false);
        }
        user.is_admin().then_some(true)
    }

    pub fn create(user: &User) -> bool {
        user.is_active
    }

    pub fn update(user: &User, entry: &VdsEntry) -> bool {
        user.can_access_station(&entry.station_id)
    }

    pub fn delete(user: &User, entry: &VdsEntry) -> bool {
        user.can_access_station(&entry.station_id)
    }
}

#[factory(VdsEntry)]
pub struct VdsEntryFactory;

impl VdsEntryFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<VdsEntry> {
        let dt = fake.past_date(30.days());
        create!(VdsEntry {
            station_id: fake.pick(&["VLX-AG1", "VLX-AG2"]).to_owned(),
            date: dt,
            deposit_slip_ref: format!("VDS-SLIP-{:04}", fake.number(1..=9999)),
            vds_ref_no: format!("VDS-{:04}", fake.number(1..=9999)),
            deposit_date: dt,
            deposit_time: "15:45".to_owned(),
            deposit_type: fake.pick(&["Cash", "Cheque"]).to_owned(),
            amount: fake.decimal(1000..=50000, 2),
            created_by: "Operator".to_owned(),
        })
    }
}
