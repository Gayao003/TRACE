mod master_lovs;
mod operations;
mod users;

use laravel::db::seeder;

pub use master_lovs::master_lovs;
pub use operations::operations;
pub use users::users;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    users().await?;
    master_lovs().await?;
    operations().await?;

    Ok(())
}
