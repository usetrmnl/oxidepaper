use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("plugins", |table| {
            table.big_integer("catalog_id").nullable();
            table.text("recipe_url").nullable();
            table.text("description").nullable();
            table.text("learn_more_url").nullable();
            table.text("screenshot_url").nullable();
            table.text("settings_yaml").nullable();
            table.text("polling_headers").nullable();
            table.json("static_data").nullable();
            table.text("error").nullable();

            table.unique(["trmnlp_id"]);
        })
        .await
}
