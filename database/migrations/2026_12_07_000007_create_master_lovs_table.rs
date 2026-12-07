use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("master_lovs", |table| {
            table.id();
            table.string("category").unique();
            table.json("items");
            table.timestamps();
        })
        .await
}
