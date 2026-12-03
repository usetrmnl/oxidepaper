use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("devices", |table| {
            table.string("model").default("og_plus");
            table.string("palette").nullable();
            table.string("timezone").default("UTC");
            table.string("temperature_profile").default("default");
            table.timestamp("screen_started_at").nullable();
            table.integer("playlist_index").default(0);
            table.timestamp("approved_at").nullable();

            table.unique(["mac_address"]);
            table.unique(["api_key"]);
            table.unique(["friendly_id"]);
        })
        .await
}
