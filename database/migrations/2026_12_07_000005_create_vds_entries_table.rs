use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("vds_entries", |table| {
            table.id();
            table.foreign_id("user_id").nullable().constrained().null_on_delete();
            table.string("station_id").index();
            table.date("date").index();
            table.string("deposit_slip_ref").index();
            table.string("vds_ref_no").index();
            table.date("deposit_date").index();
            table.string("deposit_time").length(16);
            table.string("deposit_type");
            table.decimal("amount", 14, 2);
            table.string("created_by");
            table.timestamps();

            table.index(["station_id", "date"]);
        })
        .await
}
