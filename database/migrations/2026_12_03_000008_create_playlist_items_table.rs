use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("playlist_items", |table| {
            table.id();
            table.foreign_id("device_id").constrained().cascade_on_delete();
            table.string("layout").default("1x1");
            table.integer("position").default(0);
            table.integer("duration").nullable();
            table.json("schedule").default("[]");
            table.timestamps();
        })
        .await
}
