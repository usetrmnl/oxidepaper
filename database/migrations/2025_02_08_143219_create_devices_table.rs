use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("devices", |table| {
            table.id();
            table.string("name").nullable();
            table.string("mac_address");
            table.integer("default_refresh_interval").default(900);
            table.string("friendly_id");
            table.string("api_key");
            table.integer("last_rssi_level").nullable();
            table.double("last_battery_voltage").nullable();
            table.string("last_firmware_version").nullable();
            table.string("current_screen_image").nullable();
            table
                .foreign_id("user_id")
                .nullable()
                .constrained()
                .null_on_delete();
            table.integer("width").nullable();
            table.integer("height").nullable();
            table.timestamp("last_refreshed_at").nullable();
            table.string("special_function").default("sleep");
            table.boolean("maximum_compatibility").default(false);
            table.timestamps();
        })
        .await
}
