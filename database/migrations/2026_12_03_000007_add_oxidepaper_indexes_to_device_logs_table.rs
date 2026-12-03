use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("device_logs", |table| {
            table.index(["device_id", "created_at"]);
        })
        .await
}
