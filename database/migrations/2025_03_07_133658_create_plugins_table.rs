use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("plugins", |table| {
            table.id();
            table.string("name");
            table.string("trmnlp_id");
            table.string("icon_url").nullable();
            table.text("render_markup").nullable();
            table.text("render_markup_shared").nullable();
            table.text("render_markup_half_horizontal").nullable();
            table.text("render_markup_half_vertical").nullable();
            table.text("render_markup_quadrant").nullable();
            table.string("data_strategy").default("static");
            table.string("polling_url").length(1024).nullable();
            table.string("polling_verb").default("get");
            table.text("polling_body").nullable();
            table.string("transform_language").nullable();
            table.text("transform_code").nullable();
            table.text("transform_error").nullable();
            table.json("configuration_template").default("{}");
            table.json("configuration").default("{}");
            table.json("data_payload").nullable();
            table.string("framework_version").nullable();
            table.boolean("no_bleed").default(false);
            table.boolean("dark_mode").default(false);
            table.integer("data_stale_minutes").default(15);
            table.timestamp("data_payload_updated_at").nullable();
            table.timestamps();
        })
        .await
}
