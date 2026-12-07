use laravel::auth::social::Provider;
use laravel::auth::{Access, Authenticatable, RememberToken, policy};
use laravel::db::Json;
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum UserRole {
    Admin,
    Supervisor,
    StationClerk,
}

#[model]
#[derive(Authenticatable)]
#[serde(rename_all = "camelCase")]
pub struct User {
    pub id: u64,
    pub name: String,
    pub username: Option<String>,
    pub email: String,
    #[default]
    pub role: UserRole,
    pub assigned_stations: Option<Json<Vec<String>>>,
    #[default]
    pub is_active: bool,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: Option<PasswordHash>,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub provider: Option<Provider>,
    pub provider_id: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl User {
    pub fn is_admin(&self) -> bool {
        self.role == UserRole::Admin
    }

    pub fn assigned_stations_list(&self) -> Vec<String> {
        match &self.assigned_stations {
            Some(stations) if !stations.0.is_empty() => stations.0.clone(),
            _ => vec!["All Stations".to_owned()],
        }
    }

    pub fn can_access_station(&self, station_id: &str) -> bool {
        if !self.is_active {
            return false;
        }
        if self.is_admin() {
            return true;
        }
        let stations = self.assigned_stations_list();
        stations.iter().any(|st| st == "All Stations" || st == station_id)
    }
}

impl From<&User> for Address {
    fn from(user: &User) -> Self {
        Address::new(&user.email).with_name(&user.name)
    }
}

pub struct UserPolicy;

#[policy]
impl UserPolicy {
    pub fn view_any(user: &User) -> bool {
        user.is_active && user.is_admin()
    }

    pub fn create(user: &User) -> bool {
        user.is_active && user.is_admin()
    }

    pub fn update(user: &User, _target: &User) -> bool {
        user.is_active && user.is_admin()
    }

    pub fn delete(user: &User, target: &User) -> Access {
        if !user.is_active || !user.is_admin() {
            return Access::deny("Only administrators may remove users.");
        }
        if user.id == target.id {
            return Access::deny("You cannot remove your own active administrator account.");
        }
        Access::allow()
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            username: Some(fake.unique().user_name()),
            email: fake.unique().email(),
            role: UserRole::StationClerk,
            assigned_stations: Some(Json(vec!["All Stations".to_owned()])),
            is_active: true,
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn admin(self) -> Self {
        self.state(|user, _| {
            user.role(UserRole::Admin)
                .assigned_stations(Some(Json(vec!["All Stations".to_owned()])))
        })
    }

    pub fn supervisor(self) -> Self {
        self.state(|user, _| user.role(UserRole::Supervisor))
    }

    pub fn inactive(self) -> Self {
        self.state(|user, _| user.is_active(false))
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }
}
