use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("username").nullable().unique().after("name");
            table.string("role").default("station_clerk").after("email");
            table.json("assigned_stations").nullable().after("role");
            table.boolean("is_active").default(true).after("assigned_stations");
        })
        .await
}
