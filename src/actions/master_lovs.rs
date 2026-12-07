use laravel::db::Json;
use laravel::model::create;

use crate::models::MasterLov;
use crate::support::master_data::{
    CATEGORY_CREDIT_CUSTOMERS, CATEGORY_DEPOSIT_TYPES, CATEGORY_PAYMENT_TYPES, CATEGORY_PRODUCTS, CATEGORY_PURPOSES,
    CATEGORY_READING_TYPES, CATEGORY_SHIFTS, CATEGORY_SOURCES, CATEGORY_STATIONS, MasterLovConfig, default_entries,
    default_lov_config,
};

pub async fn load_config() -> laravel::Result<MasterLovConfig> {
    let rows = MasterLov::all().await?;
    let mut cfg = default_lov_config();

    for row in rows {
        match row.category.as_str() {
            CATEGORY_STATIONS => cfg.stations = row.items.0,
            CATEGORY_SHIFTS => cfg.shifts = row.items.0,
            CATEGORY_SOURCES => cfg.sources = row.items.0,
            CATEGORY_DEPOSIT_TYPES => cfg.deposit_types = row.items.0,
            CATEGORY_PURPOSES => cfg.purposes = row.items.0,
            CATEGORY_PAYMENT_TYPES => cfg.payment_types = row.items.0,
            CATEGORY_PRODUCTS => cfg.products = row.items.0,
            CATEGORY_READING_TYPES => cfg.reading_types = row.items.0,
            CATEGORY_CREDIT_CUSTOMERS => cfg.credit_customers = row.items.0,
            _ => {}
        }
    }

    Ok(cfg)
}

pub async fn upsert_category(category: &str, items: Vec<String>) -> laravel::Result<MasterLov> {
    MasterLov::update_or_create(
        MasterLov::category.eq(category),
        create!(MasterLov { items: Json(items), .. }),
    )
    .await
}

pub async fn restore_defaults() -> laravel::Result<MasterLovConfig> {
    for (category, items) in default_entries() {
        upsert_category(category, items).await?;
    }

    Ok(default_lov_config())
}
