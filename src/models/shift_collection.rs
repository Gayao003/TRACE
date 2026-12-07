use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::{Timestamp, ToSpan, civil::Date};

use crate::models::User;

#[model]
#[serde(rename_all = "camelCase")]
pub struct ShiftCollection {
    pub id: u64,
    pub user_id: Option<u64>,
    pub date: Date,
    pub station_id: String,
    pub shift: String,
    pub customer: String,
    pub purpose: String,
    #[default]
    pub deposit_slip_ref: String,
    #[default]
    pub soa_ref: String,
    pub payment_type: String,
    #[default]
    pub cr_ar_no: String,
    pub amount: Decimal,
    #[default]
    pub maya_payment_ref: String,
    #[default]
    pub check_no: String,
    #[default]
    pub check_date: String,
    #[default]
    pub issuing_bank: String,
    pub remarks: Option<String>,
    pub created_by: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<Option<User>>,
}

pub struct ShiftCollectionPolicy;

#[policy]
impl ShiftCollectionPolicy {
    fn before(user: &User) -> Option<bool> {
        if !user.is_active {
            return Some(false);
        }
        user.is_admin().then_some(true)
    }

    pub fn create(user: &User) -> bool {
        user.is_active
    }

    pub fn update(user: &User, collection: &ShiftCollection) -> bool {
        user.can_access_station(&collection.station_id)
    }

    pub fn delete(user: &User, collection: &ShiftCollection) -> bool {
        user.can_access_station(&collection.station_id)
    }
}

#[factory(ShiftCollection)]
pub struct ShiftCollectionFactory;

impl ShiftCollectionFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<ShiftCollection> {
        create!(ShiftCollection {
            date: fake.past_date(30.days()),
            station_id: fake.pick(&["VLX-AG1", "VLX-AG2"]).to_owned(),
            shift: fake.pick(&["1ST SHIFT", "2ND SHIFT", "3RD SHIFT"]).to_owned(),
            customer: fake.company(),
            purpose: fake
                .pick(&["Credit Payment", "Prepayment", "Rental Payment"])
                .to_owned(),
            deposit_slip_ref: format!("COL-SLIP-{:04}", fake.number(1..=9999)),
            soa_ref: format!("SOA-{:04}", fake.number(100..=9999)),
            payment_type: fake.pick(&["Cash", "Check", "Paymaya", "Gcash"]).to_owned(),
            cr_ar_no: format!("CR-{:05}", fake.number(10000..=99999)),
            amount: fake.decimal(500..=30000, 2),
            created_by: "Operator".to_owned(),
        })
    }
}
