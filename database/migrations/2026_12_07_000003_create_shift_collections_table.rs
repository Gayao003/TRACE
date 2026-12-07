use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("shift_collections", |table| {
            table.id();
            table.foreign_id("user_id").nullable().constrained().null_on_delete();
            table.date("date").index();
            table.string("station_id").index();
            table.string("shift");
            table.string("customer");
            table.string("purpose").index();
            table.string("deposit_slip_ref").default("");
            table.string("soa_ref").default("");
            table.string("payment_type").index();
            table.string("cr_ar_no").default("");
            table.decimal("amount", 14, 2);
            table.string("maya_payment_ref").default("");
            table.string("check_no").default("");
            table.string("check_date").default("");
            table.string("issuing_bank").default("");
            table.text("remarks").nullable();
            table.string("created_by");
            table.timestamps();

            table.index(["station_id", "date"]);
        })
        .await
}
