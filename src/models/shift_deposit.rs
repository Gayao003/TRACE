use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::{Timestamp, ToSpan, civil::Date};

use crate::models::User;

#[model]
#[serde(rename_all = "camelCase")]
pub struct ShiftDeposit {
    pub id: u64,
    pub user_id: Option<u64>,
    pub station_id: String,
    pub date: Date,
    pub shift: String,
    pub deposit_slip_ref: String,
    pub source: String,
    pub amount: Decimal,
    pub deposit_type: String,
    pub bank_name: String,
    pub bank_account_no: String,
    pub created_by: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<Option<User>>,
}

pub struct ShiftDepositPolicy;

#[policy]
impl ShiftDepositPolicy {
    fn before(user: &User) -> Option<bool> {
        if !user.is_active {
            return Some(false);
        }
        user.is_admin().then_some(true)
    }

    pub fn create(user: &User) -> bool {
        user.is_active
    }

    pub fn update(user: &User, deposit: &ShiftDeposit) -> bool {
        user.can_access_station(&deposit.station_id)
    }

    pub fn delete(user: &User, deposit: &ShiftDeposit) -> bool {
        user.can_access_station(&deposit.station_id)
    }
}

#[factory(ShiftDeposit)]
pub struct ShiftDepositFactory;

impl ShiftDepositFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<ShiftDeposit> {
        create!(ShiftDeposit {
            station_id: fake.pick(&["VLX-AG1", "VLX-AG2"]).to_owned(),
            date: fake.past_date(30.days()),
            shift: fake.pick(&["1ST SHIFT", "2ND SHIFT", "3RD SHIFT"]).to_owned(),
            deposit_slip_ref: format!("SLIP-{:04}", fake.number(1..=9999)),
            source: fake.pick(&["Cash Sale", "Prepayment", "Credit Payment"]).to_owned(),
            amount: fake.decimal(500..=50000, 2),
            deposit_type: fake.pick(&["Cash", "Cheque"]).to_owned(),
            bank_name: fake.pick(&["BDO", "BPI", "Metrobank"]).to_owned(),
            bank_account_no: format!("0012-{:04}-{:02}", fake.number(1000..=9999), fake.number(10..=99)),
            created_by: "Operator".to_owned(),
        })
    }
}
