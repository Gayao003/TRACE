use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("shift_deposits", |table| {
            table.id();
            table.foreign_id("user_id").nullable().constrained().null_on_delete();
            table.string("station_id").index();
            table.date("date").index();
            table.string("shift");
            table.string("deposit_slip_ref").index();
            table.string("source");
            table.decimal("amount", 14, 2);
            table.string("deposit_type").index();
            table.string("bank_name");
            table.string("bank_account_no");
            table.string("created_by");
            table.timestamps();

            table.index(["station_id", "date"]);
        })
        .await
}
