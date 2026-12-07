use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::{Timestamp, ToSpan, civil::Date};
use serde::{Deserialize, Serialize};

use crate::models::User;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum BankPickupStatus {
    #[serde(rename = "In-transit")]
    InTransit,
    #[serde(rename = "Deposited")]
    Deposited,
}

#[model]
#[serde(rename_all = "camelCase")]
pub struct BankPickup {
    pub id: u64,
    pub user_id: Option<u64>,
    pub station_id: String,
    pub pick_up_date: Date,
    pub pick_up_time: String,
    pub bank_representative: String,
    pub deposit_slip_ref: String,
    pub deposit_type: String,
    pub slip_amount: Decimal,
    pub counted_amount: Decimal,
    #[default]
    pub status: BankPickupStatus,
    pub created_by: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<Option<User>>,
}

pub struct BankPickupPolicy;

#[policy]
impl BankPickupPolicy {
    fn before(user: &User) -> Option<bool> {
        if !user.is_active {
            return Some(false);
        }
        user.is_admin().then_some(true)
    }

    pub fn create(user: &User) -> bool {
        user.is_active
    }

    pub fn update(user: &User, pickup: &BankPickup) -> bool {
        user.can_access_station(&pickup.station_id)
    }

    pub fn delete(user: &User, pickup: &BankPickup) -> bool {
        user.can_access_station(&pickup.station_id)
    }
}

#[factory(BankPickup)]
pub struct BankPickupFactory;

impl BankPickupFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<BankPickup> {
        let amount = fake.decimal(1000..=50000, 2);
        create!(BankPickup {
            station_id: fake.pick(&["VLX-AG1", "VLX-AG2"]).to_owned(),
            pick_up_date: fake.past_date(14.days()),
            pick_up_time: "14:30".to_owned(),
            bank_representative: fake.name(),
            deposit_slip_ref: format!("BPK-SLIP-{:04}", fake.number(1..=9999)),
            deposit_type: fake.pick(&["Cash", "Cheque"]).to_owned(),
            slip_amount: amount.clone(),
            counted_amount: amount,
            status: BankPickupStatus::InTransit,
            created_by: "Operator".to_owned(),
        })
    }

    pub fn deposited(self) -> Self {
        self.state(|pickup, _| pickup.status(BankPickupStatus::Deposited))
    }
}
