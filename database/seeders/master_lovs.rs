use laravel::db::seeder;

use crate::actions::master_lovs as lov_actions;

#[seeder(without_events)]
pub async fn master_lovs() -> laravel::Result<()> {
    lov_actions::restore_defaults().await?;

    Ok(())
}
