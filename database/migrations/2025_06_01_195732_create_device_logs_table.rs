use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("device_logs", |table| {
            table.id();
            table.foreign_id("device_id").constrained().cascade_on_delete();
            table.timestamp("device_timestamp");
            table.text("log_entry");
            table.timestamps();
        })
        .await
}
