use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("playlist_item_slots", |table| {
            table.id();
            table.foreign_id("playlist_item_id").constrained().cascade_on_delete();
            table.foreign_id("screen_id").references("plugins").cascade_on_delete();
            table.integer("position").default(0);
            table.json("cell").nullable();
            table.timestamps();

            table.unique(["playlist_item_id", "position"]);
        })
        .await
}
