use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("dsr_reports", |table| {
            table.id();
            table.foreign_id("user_id").nullable().constrained().null_on_delete();
            table.string("station_id").index();
            table.string("station");
            table.date("date").index();
            table.string("shift");
            table.decimal("cash_to_be_accounted", 14, 2).default(0);
            table.decimal("cash_on_hand", 14, 2).default(0);
            table.decimal("variance", 14, 2).default(0);
            table.string("date_deposited").default("");
            table.decimal("cash_deposited", 14, 2).default(0);
            table.decimal("debit", 14, 2).default(0);
            table.decimal("credit", 14, 2).default(0);
            table.decimal("gcash", 14, 2).default(0);
            table.decimal("paymaya", 14, 2).default(0);
            table.json("reconciling_items");
            table.string("created_by");
            table.timestamps();

            table.index(["station_id", "date", "shift"]);
        })
        .await
}
