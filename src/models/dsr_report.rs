use laravel::auth::policy;
use laravel::db::Json;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::{Timestamp, ToSpan, civil::Date};
use serde::{Deserialize, Serialize};

use crate::models::User;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DsrReconcilingItem {
    pub item: String,
    pub amount: Decimal,
}

#[model]
#[serde(rename_all = "camelCase")]
pub struct DsrReport {
    pub id: u64,
    pub user_id: Option<u64>,
    pub station_id: String,
    pub station: String,
    pub date: Date,
    pub shift: String,
    #[default]
    pub cash_to_be_accounted: Decimal,
    #[default]
    pub cash_on_hand: Decimal,
    #[default]
    pub variance: Decimal,
    #[default]
    pub date_deposited: String,
    #[default]
    pub cash_deposited: Decimal,
    #[default]
    pub debit: Decimal,
    #[default]
    pub credit: Decimal,
    #[default]
    pub gcash: Decimal,
    #[default]
    pub paymaya: Decimal,
    pub reconciling_items: Json<Vec<DsrReconcilingItem>>,
    pub created_by: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<Option<User>>,
}

pub struct DsrReportPolicy;

#[policy]
impl DsrReportPolicy {
    fn before(user: &User) -> Option<bool> {
        if !user.is_active {
            return Some(false);
        }
        user.is_admin().then_some(true)
    }

    pub fn create(user: &User) -> bool {
        user.is_active
    }

    pub fn update(user: &User, report: &DsrReport) -> bool {
        user.can_access_station(&report.station_id)
    }

    pub fn delete(user: &User, report: &DsrReport) -> bool {
        user.can_access_station(&report.station_id)
    }
}

#[factory(DsrReport)]
pub struct DsrReportFactory;

impl DsrReportFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<DsrReport> {
        let station_id = fake.pick(&["VLX-AG1", "VLX-AG2"]);
        let station_name = if *station_id == "VLX-AG1" {
            "Mindanao : Region X : MisOr : CDO : Agusan 1"
        } else {
            "Mindanao : Region X : MisOr : CDO : Agusan 2"
        };
        let expected = fake.decimal(10000..=80000, 2);
        let cash_on_hand = expected.clone();
        create!(DsrReport {
            station_id: station_id.to_owned(),
            station: station_name.to_owned(),
            date: fake.past_date(30.days()),
            shift: fake.pick(&["1ST SHIFT", "2ND SHIFT", "3RD SHIFT"]).to_owned(),
            cash_to_be_accounted: expected,
            cash_on_hand,
            variance: "0.00".parse::<Decimal>().unwrap_or_default(),
            cash_deposited: "0.00".parse::<Decimal>().unwrap_or_default(),
            debit: fake.decimal(0..=5000, 2),
            credit: fake.decimal(0..=8000, 2),
            gcash: fake.decimal(0..=6000, 2),
            paymaya: fake.decimal(0..=4000, 2),
            reconciling_items: Json(Vec::new()),
            created_by: "Operator".to_owned(),
        })
    }
}
