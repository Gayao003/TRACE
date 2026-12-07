use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("bank_pickups", |table| {
            table.id();
            table.foreign_id("user_id").nullable().constrained().null_on_delete();
            table.string("station_id").index();
            table.date("pick_up_date").index();
            table.string("pick_up_time").length(16);
            table.string("bank_representative");
            table.string("deposit_slip_ref").index();
            table.string("deposit_type");
            table.decimal("slip_amount", 14, 2);
            table.decimal("counted_amount", 14, 2);
            table.string("status").default("In-transit").index();
            table.string("created_by");
            table.timestamps();

            table.index(["station_id", "pick_up_date"]);
            table.index(["status", "pick_up_date"]);
        })
        .await
}
