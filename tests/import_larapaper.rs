use std::path::PathBuf;

use laravel::config::database::ConnectionConfig;
use laravel::db::{self, DatabaseManager};
use laravel::hash;
use laravel::str;
use laravel::testing::prelude::*;
use serde_json::json;

use app::models::{
    Device, DeviceLog, MashupLayout, PlaylistItem, PlaylistItemSlot, Screen, Settings, SpecialFunction, User,
};

/// A larapaper SQLite file built from `tests/fixtures/larapaper.sql`, removed again when dropped.
struct LarapaperFile(PathBuf);

impl LarapaperFile {
    async fn create(app: &Application) -> laravel::Result<Self> {
        let file = Self::empty(app).await?;
        seed(file.connect(app).await?).await?;

        Ok(file)
    }

    async fn empty(_app: &Application) -> laravel::Result<Self> {
        Ok(Self(
            std::env::temp_dir().join(format!("larapaper-{}.sqlite", str::uuid7())),
        ))
    }

    async fn connect(&self, app: &Application) -> laravel::Result<db::Connection> {
        let database = app.resolve::<DatabaseManager>().await;

        database.connect(ConnectionConfig::new(format!(
            "sqlite://{}?mode=rwc&journal_mode=delete",
            self.0.display()
        )))
    }

    fn command(&self, options: &str) -> String {
        format!("import:larapaper {} {options}", self.0.display())
    }
}

impl Drop for LarapaperFile {
    fn drop(&mut self) {
        for suffix in ["", "-wal", "-shm", "-journal"] {
            let mut path = self.0.clone().into_os_string();
            path.push(suffix);
            let _ = std::fs::remove_file(path);
        }
    }
}

#[laravel::test]
async fn it_imports_users_devices_and_screens(app: Application) -> laravel::Result<()> {
    let larapaper = LarapaperFile::create(&app).await?;

    app.command(&larapaper.command("--user=larry@example.com"))
        .await
        .assert_successful()
        .assert_output_contains(
            "Imported larry@example.com with 3 device(s), 1 device log(s), 2 screen(s) and 3 playlist item(s).",
        )
        .assert_error_output_contains("The devices and plugins of olga@example.com weren't imported.")
        .assert_error_output_contains("Two-factor authentication for larry@example.com wasn't carried over")
        .assert_error_output_contains("Hallway got a new API key")
        .assert_error_output_contains("model “not_a_model” isn't supported")
        .assert_error_output_contains("reTerminal: model “seeed_e1002 (Color)” was imported as seeed_e1002.")
        .assert_error_output_contains("button action identify isn't supported");

    let user = User::find_or_fail(7).await?;
    assert_eq!(user.email, "larry@example.com");
    assert!(user.two_factor.is_none());
    assert!(hash::check("password", &user.password).await);
    app.post("/login")
        .form([("password", "password")])
        .await
        .assert_authenticated_as(&user);

    let settings = Settings::current().await?;
    assert_eq!(settings.timezone, "Europe/Vienna");
    assert!(settings.password_protected);

    let kitchen = Device::find_or_fail(5).await?;
    assert_eq!(kitchen.model, "v2");
    assert_eq!(kitchen.palette.as_deref(), Some("gray-4"));
    assert_eq!((kitchen.width, kitchen.height), (Some(1872), Some(1404)));
    assert_eq!(kitchen.api_key, "key-five");
    assert_eq!(kitchen.friendly_id.len(), 6);
    assert_eq!(kitchen.timezone, "Europe/Vienna");
    assert_eq!(kitchen.default_refresh_interval, 600);
    assert!(kitchen.approved_at.is_some());

    let hallway = Device::find_or_fail(6).await?;
    assert_eq!(hallway.model, "og_plus");
    assert_eq!(hallway.friendly_id, "HALL01");
    assert_eq!(hallway.api_key.len(), 32);
    assert_eq!(hallway.special_function, SpecialFunction::Sleep);

    let reterminal = Device::find_or_fail(10).await?;
    assert_eq!(reterminal.model, "seeed_e1002");
    assert_eq!(reterminal.palette.as_deref(), Some("color-6a"));

    assert_eq!(DeviceLog::query().count().await?, 1);

    let weather = Screen::find_or_fail(10).await?;
    assert_eq!(
        weather.polling_headers.as_deref(),
        Some("Authorization: Bearer secret\nX-Units: metric")
    );
    assert!(!weather.trmnlp_id.is_empty());
    assert_eq!(weather.configuration, json!({ "city": "Vienna" }));
    assert_eq!(weather.configuration_template.custom_fields.len(), 1);
    assert_eq!(weather.data_stale_minutes, 30);

    let note = Screen::find_or_fail(11).await?;
    assert_eq!(note.static_data, Some(json!({ "text": "hello" })));
    assert_eq!(note.data_stale_minutes, 15);

    assert!(User::find(8).await?.is_none());
    assert!(Device::find(9).await?.is_none());
    assert!(Screen::find(20).await?.is_none());
    assert!(Screen::find(12).await?.is_none());
    assert!(Screen::find(13).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn it_flattens_playlists_into_scheduled_items(app: Application) -> laravel::Result<()> {
    let larapaper = LarapaperFile::create(&app).await?;

    app.command(&larapaper.command("--user=larry@example.com"))
        .await
        .assert_successful()
        .assert_output_contains("Playlist “Default”, item 2: it shows “Old Blade”, which wasn't imported.")
        .assert_output_contains("Playlist “Default”, item 4: it's turned off.")
        .assert_output_contains("Playlist “Retired”: it's turned off.")
        .assert_output_contains("Screen “Old Blade”")
        .assert_output_contains("Screen “Pushed”")
        .assert_error_output_contains("The playlists “Default”, “Mornings” were merged.");

    let items = PlaylistItem::query()
        .filter(PlaylistItem::device_id.eq(5))
        .order_by(PlaylistItem::position)
        .get()
        .await?;
    assert_eq!(items.len(), 3);

    assert_eq!(items[0].layout, MashupLayout::Full);
    assert_eq!(items[0].duration, Some(300));
    assert!(items[0].schedule.is_empty());
    assert_eq!(slot_screens(items[0].id).await?, [10]);

    assert_eq!(items[1].layout, MashupLayout::LeftRight);
    assert_eq!(slot_screens(items[1].id).await?, [10, 11]);

    assert_eq!(items[2].duration, None);
    assert_eq!(items[2].schedule.len(), 1);
    assert_eq!(items[2].schedule[0].days, [1, 2, 3, 4, 5]);
    assert_eq!(
        (items[2].schedule[0].from.as_str(), items[2].schedule[0].to.as_str()),
        ("06:00", "09:30")
    );
    assert_eq!(slot_screens(items[2].id).await?, [11]);

    Ok(())
}

#[laravel::test]
async fn it_refuses_to_import_over_existing_devices_without_force(app: Application) -> laravel::Result<()> {
    let existing = Device::factory().create().await?;
    let larapaper = LarapaperFile::create(&app).await?;

    app.command(&larapaper.command("--user=larry@example.com"))
        .await
        .assert_failed()
        .assert_error_output_contains("Pass --force to replace them.");
    assert!(Device::find(existing.id).await?.is_some());

    app.command(&larapaper.command("--user=larry@example.com --force"))
        .await
        .assert_successful();
    // Not by ID: Postgres sequences survive rollbacks, so the import may reuse the factory's ID...
    let replaced = Device::query()
        .filter(Device::api_key.eq(&existing.api_key))
        .count()
        .await?;
    assert_eq!(replaced, 0);
    assert_eq!(Device::query().count().await?, 3);

    Ok(())
}

#[laravel::test]
async fn it_refuses_a_database_larapaper_still_has_open(app: Application) -> laravel::Result<()> {
    let larapaper = LarapaperFile::create(&app).await?;
    let mut wal = larapaper.0.clone().into_os_string();
    wal.push("-wal");
    std::fs::write(&wal, b"pending")?;

    app.command(&larapaper.command("--user=larry@example.com"))
        .await
        .assert_failed()
        .assert_error_output_contains("Stop larapaper first");
    assert_eq!(Device::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn it_refuses_a_database_that_isnt_larapaper(app: Application) -> laravel::Result<()> {
    let other = LarapaperFile::empty(&app).await?;
    db::query!(
        other.connect(&app).await?,
        "CREATE TABLE notes (id integer primary key)"
    )
    .unprepared()
    .await?;

    app.command(&other.command(""))
        .await
        .assert_failed()
        .assert_error_output_contains("This isn't a larapaper database.");

    app.command("import:larapaper /nonexistent/larapaper.sqlite")
        .await
        .assert_failed()
        .assert_error_output_contains("doesn't exist");

    Ok(())
}

#[laravel::test]
async fn it_asks_which_user_to_import_when_larapaper_has_several(app: Application) -> laravel::Result<()> {
    let larapaper = LarapaperFile::create(&app).await?;

    app.command(&larapaper.command(""))
        .expects_choice(
            "Which larapaper user do you want to import?",
            "olga@example.com".to_string(),
        )
        .await
        .assert_successful()
        .assert_output_contains("larry@example.com")
        .assert_output_contains(
            "Imported olga@example.com with 1 device(s), 0 device log(s), 1 screen(s) and 1 playlist item(s).",
        );

    assert_eq!(User::query().count().await?, 1);
    assert!(User::find(8).await?.is_some());
    assert_eq!(Device::find_or_fail(9).await?.timezone, "UTC");
    assert_eq!(Screen::find_or_fail(20).await?.trmnlp_id, "note-recipe");

    Ok(())
}

#[laravel::test]
async fn it_needs_a_user_when_it_cant_ask(app: Application) -> laravel::Result<()> {
    let larapaper = LarapaperFile::create(&app).await?;

    app.command(&larapaper.command("--no-interaction"))
        .await
        .assert_failed()
        .assert_output_contains("olga@example.com")
        .assert_error_output_contains("Pass --user=<email>");

    app.command(&larapaper.command("--user=nobody@example.com"))
        .await
        .assert_failed()
        .assert_error_output_contains("No larapaper user has the email nobody@example.com.");

    assert_eq!(Device::query().count().await?, 0);

    Ok(())
}

async fn slot_screens(playlist_item_id: u64) -> laravel::Result<Vec<u64>> {
    let slots = PlaylistItemSlot::query()
        .filter(PlaylistItemSlot::playlist_item_id.eq(playlist_item_id))
        .order_by(PlaylistItemSlot::position)
        .get()
        .await?;

    Ok(slots.into_iter().map(|slot| slot.screen_id).collect())
}

/// Larapaper's own `CREATE TABLE`s for the tables the import reads, and a few rows to import...
async fn seed(connection: db::Connection) -> laravel::Result<()> {
    db::query!(
        connection,
        r#"CREATE TABLE "migrations" ("id" integer primary key autoincrement not null, "migration" varchar not null, "batch" integer not null);
CREATE TABLE "users" ("id" integer primary key autoincrement not null, "name" varchar not null, "email" varchar not null, "email_verified_at" datetime, "password" varchar not null, "remember_token" varchar, "created_at" datetime, "updated_at" datetime, "assign_new_device_id" integer, "oidc_sub" varchar, "timezone" varchar, "two_factor_secret" text, "two_factor_recovery_codes" text, "two_factor_confirmed_at" datetime, "assign_new_devices_until" datetime);
CREATE TABLE "device_palettes" ("id" integer primary key autoincrement not null, "name" varchar not null, "description" varchar, "grays" integer not null, "colors" text, "framework_class" varchar not null default '', "source" varchar not null default 'api', "created_at" datetime, "updated_at" datetime);
CREATE TABLE "device_models" ("id" integer primary key autoincrement not null, "name" varchar not null, "label" varchar not null, "description" text not null, "width" integer not null, "height" integer not null, "colors" integer not null, "bit_depth" integer not null, "scale_factor" float not null, "rotation" integer not null, "mime_type" varchar not null, "offset_x" integer not null default ('0'), "offset_y" integer not null default ('0'), "published_at" datetime, "source" varchar, "created_at" datetime, "updated_at" datetime, "palette_id" integer, "kind" varchar, "css_name" varchar, "css_variables" text);
CREATE TABLE "devices" ("id" integer primary key autoincrement not null, "name" varchar, "mac_address" varchar not null, "default_refresh_interval" integer not null default ('900'), "friendly_id" varchar, "api_key" varchar, "last_rssi_level" integer, "last_battery_voltage" double, "last_firmware_version" varchar, "current_screen_image" varchar, "user_id" integer, "created_at" datetime, "updated_at" datetime, "proxy_cloud" tinyint(1) not null default ('0'), "proxy_cloud_response" text, "last_log_request" text, "width" integer default ('800'), "height" integer default ('480'), "mirror_device_id" integer, "rotate" integer default ('0'), "image_format" varchar not null default ('auto'), "update_firmware_id" integer, "last_refreshed_at" datetime, "battery_notification_sent" tinyint(1) not null default ('0'), "sleep_mode_enabled" tinyint(1) not null default ('0'), "sleep_mode_from" time, "sleep_mode_to" time, "special_function" varchar, "pause_until" datetime, "device_model_id" integer, "palette_id" integer, "maximum_compatibility" tinyint(1) not null default ('0'), "last_battery_charging" tinyint(1), "last_usb_connected" tinyint(1), "scale_level" varchar, "sleep_plugin_id" integer, "pause_plugin_id" integer, "offline_screen_image" varchar, "proxy_cloud_api_key" varchar, "firmware_target" varchar, "firmware_update_path" varchar);
CREATE TABLE "device_logs" ("id" integer primary key autoincrement not null, "device_id" integer not null, "device_timestamp" datetime not null, "log_entry" text not null, "created_at" datetime, "updated_at" datetime);
CREATE TABLE "plugins" ("id" integer primary key autoincrement not null, "uuid" varchar, "user_id" integer, "name" varchar, "data_payload" text, "data_stale_minutes" integer, "data_strategy" varchar, "polling_url" varchar, "polling_verb" varchar, "polling_header" text, "render_markup" text, "render_markup_view" varchar, "detail_view_route" varchar, "icon_url" varchar, "flux_icon_name" varchar, "author_name" varchar, "is_native" tinyint(1) not null default ('0'), "created_at" datetime, "updated_at" datetime, "data_payload_updated_at" datetime, "current_image" varchar, "configuration_template" text, "configuration" text, "polling_body" text, "markup_language" varchar, "trmnlp_id" varchar, "no_bleed" tinyint(1) not null default ('0'), "dark_mode" tinyint(1) not null default ('0'), "preferred_renderer" varchar, "plugin_type" varchar not null default ('recipe'), "alias" tinyint(1) not null default ('0'), "render_markup_half_horizontal" text, "render_markup_half_vertical" text, "render_markup_quadrant" text, "render_markup_shared" text, "transform_code" text, "current_image_metadata" text, "transform_language" varchar, "framework_version" varchar, "transform_error" text, "transform_failed_at" datetime, "data_timeout_cache" integer);
CREATE TABLE "playlists" ("id" integer primary key autoincrement not null, "device_id" integer not null, "name" varchar not null, "is_active" tinyint(1) not null default '1', "weekdays" text, "active_from" time, "active_until" time, "created_at" datetime, "updated_at" datetime, "refresh_time" integer);
CREATE TABLE "playlist_items" ("id" integer primary key autoincrement not null, "playlist_id" integer not null, "plugin_id" integer not null, "order" integer not null default '0', "is_active" tinyint(1) not null default '1', "last_displayed_at" datetime, "created_at" datetime, "updated_at" datetime, "mashup" text, "text_scale_level" varchar);

INSERT INTO migrations (migration, batch) VALUES
    ('2025_02_08_143219_create_devices_table', 1),
    ('2026_11_10_200328_add_transform_error_to_plugins_table', 1);

INSERT INTO users (id, name, email, email_verified_at, password, created_at, updated_at, timezone, two_factor_secret, two_factor_confirmed_at) VALUES
    (7, 'Larry', 'larry@example.com', '2026-01-02 03:04:05', '$2y$04$lYUp5Ku3WXqddXgB6Ogce.uJLlJ34sP7nYRQOtWqny9kDuz0YdqXq', '2026-01-02 03:04:05', '2026-01-02 03:04:05', 'Europe/Vienna', 'eyJpdiI6...', '2026-01-03 00:00:00'),
    (8, 'Olga', 'olga@example.com', NULL, '$2y$04$lYUp5Ku3WXqddXgB6Ogce.uJLlJ34sP7nYRQOtWqny9kDuz0YdqXq', '2026-01-02 03:04:05', '2026-01-02 03:04:05', NULL, NULL, NULL);

INSERT INTO device_palettes (id, name, grays) VALUES (3, 'gray-4', 4), (4, 'color-6a', 2);
INSERT INTO device_models (id, name, label, description, width, height, colors, bit_depth, scale_factor, rotation, mime_type) VALUES
    (1, 'v2', 'TRMNL X', '', 1872, 1404, 16, 4, 1.0, 0, 'image/png'),
    (2, 'not_a_model', 'Unknown', '', 800, 480, 2, 1, 1.0, 0, 'image/png'),
    (3, 'seeed_e1002 (Color)', 'reTerminal E1002', '', 800, 480, 6, 4, 1.0, 0, 'image/png');
UPDATE device_models SET palette_id = 4 WHERE id = 3;

INSERT INTO devices (id, name, mac_address, friendly_id, api_key, user_id, device_model_id, palette_id, width, height, default_refresh_interval, special_function, created_at, updated_at) VALUES
    (5, 'Kitchen', 'AA:BB:CC:DD:EE:01', NULL, 'key-five', 7, 1, 3, 800, 480, 600, NULL, '2026-02-01 10:00:00', '2026-02-02 10:00:00'),
    (6, 'Hallway', 'AA:BB:CC:DD:EE:02', 'HALL01', NULL, 7, 2, NULL, 800, 480, 900, 'identify', '2026-02-01 10:00:00', '2026-02-02 10:00:00'),
    (10, 'reTerminal', 'AA:BB:CC:DD:EE:10', 'TERM01', 'key-ten', 7, 3, NULL, 800, 480, 900, 'sleep', '2026-02-01 10:00:00', '2026-02-02 10:00:00'),
    (9, 'Olga''s TRMNL', 'AA:BB:CC:DD:EE:09', 'OLGA01', 'key-nine', 8, 1, NULL, 800, 480, 900, 'sleep', '2026-02-01 10:00:00', '2026-02-02 10:00:00');

INSERT INTO device_logs (id, device_id, device_timestamp, log_entry, created_at, updated_at) VALUES
    (1, 5, '2026-02-03 04:05:06', '{{"message":"woke up"}}', '2026-02-03 04:05:07', '2026-02-03 04:05:07');

INSERT INTO plugins (id, user_id, name, data_strategy, polling_url, polling_verb, polling_header, render_markup, markup_language, trmnlp_id, configuration_template, configuration, data_payload, plugin_type, is_native, data_stale_minutes, created_at, updated_at) VALUES
    (10, 7, 'Weather', 'polling', 'https://example.com/weather', 'GET', 'Authorization:Bearer secret
X-Units : metric', '<div>temp</div>', 'liquid', NULL, '{{"custom_fields":[{{"keyname":"city","field_type":"string"}}]}}', '{{"city":"Vienna"}}', '{{"temp":3}}', 'recipe', 0, 30, '2026-02-01 10:00:00', '2026-02-01 10:00:00'),
    (11, 7, 'Note', 'static', NULL, NULL, NULL, '<div>text</div>', 'liquid', 'note-recipe', NULL, NULL, '{{"text":"hello"}}', 'recipe', 0, NULL, '2026-02-01 10:00:00', '2026-02-01 10:00:00'),
    (12, 7, 'Old Blade', 'polling', 'https://example.com', 'get', NULL, '<div>$temp</div>', NULL, 'blade-recipe', NULL, NULL, NULL, 'recipe', 0, 15, '2026-02-01 10:00:00', '2026-02-01 10:00:00'),
    (13, 7, 'Pushed', 'webhook', NULL, NULL, NULL, '<div></div>', 'liquid', 'webhook-recipe', NULL, NULL, NULL, 'recipe', 0, 15, '2026-02-01 10:00:00', '2026-02-01 10:00:00'),
    (20, 8, 'Olga''s Note', 'static', NULL, NULL, NULL, '<div>text</div>', 'liquid', 'note-recipe', NULL, NULL, '{{"text":"hi"}}', 'recipe', 0, NULL, '2026-02-01 10:00:00', '2026-02-01 10:00:00');

INSERT INTO playlists (id, device_id, name, is_active, weekdays, active_from, active_until, refresh_time) VALUES
    (1, 5, 'Default', 1, NULL, NULL, NULL, 300),
    (2, 5, 'Mornings', 1, '[1,2,3,4,5]', '06:00:00', '09:30:00', NULL),
    (3, 5, 'Retired', 0, NULL, NULL, NULL, NULL),
    (4, 9, 'Default', 1, NULL, NULL, NULL, NULL);

INSERT INTO playlist_items (id, playlist_id, plugin_id, "order", is_active, mashup) VALUES
    (1, 1, 10, 1, 1, NULL),
    (2, 1, 12, 2, 1, NULL),
    (3, 1, 10, 3, 1, '{{"mashup_layout":"1Lx1R","mashup_name":"Both","plugin_ids":[10,11]}}'),
    (4, 1, 11, 4, 0, NULL),
    (5, 2, 11, 1, 1, NULL),
    (6, 3, 10, 1, 1, NULL),
    (7, 4, 20, 1, 1, NULL);
"#
    )
    .unprepared()
    .await?;

    Ok(())
}
