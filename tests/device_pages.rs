use laravel::model::create;
use laravel::testing::prelude::*;

use app::actions::screens;
use app::models::{Device, DeviceLog, MashupLayout, PlaylistItem, Screen};

async fn add_screen(device: &Device, screen: &Screen) -> laravel::Result<PlaylistItem> {
    screens::add_item(device, MashupLayout::Full, &[(screen.id, None)]).await
}

#[laravel::test]
async fn existing_screens_can_be_added_to_the_end_of_a_device(app: Application) -> laravel::Result<()> {
    let device = Device::factory().approved().create().await?;
    let first = Screen::factory().create().await?;
    let second = Screen::factory().create().await?;
    add_screen(&device, &first).await?;

    app.post(format!("/devices/{}/playlist-items", device.id))
        .from(&format!("/devices/{}", device.id))
        .json(json!({ "slots": [{ "screen_id": second.id }] }))
        .await
        .assert_redirect_to(format!("/devices/{}", device.id));

    let item = PlaylistItem::first_where(PlaylistItem::position.eq(1)).await?.unwrap();
    assert_eq!(item.device_id, device.id);
    assert_eq!(item.layout, MashupLayout::Full);
    app.assert_database_has(
        "playlist_item_slots",
        json!({ "playlist_item_id": item.id, "screen_id": second.id, "position": 0 }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn adding_an_unknown_screen_fails_validation(app: Application) -> laravel::Result<()> {
    let device = Device::factory().approved().create().await?;

    app.post(format!("/devices/{}/playlist-items", device.id))
        .from(&format!("/devices/{}", device.id))
        .json(json!({ "slots": [{ "screen_id": 999 }] }))
        .await
        .assert_invalid(&["slots.0.screen_id"]);

    Ok(())
}

#[laravel::test]
async fn screens_can_be_removed_from_a_device(app: Application) -> laravel::Result<()> {
    let device = Device::factory().approved().create().await?;
    let screen = Screen::factory().create().await?;
    let item = add_screen(&device, &screen).await?;

    app.delete(format!("/devices/{}/playlist-items/{}", device.id, item.id))
        .from(&format!("/devices/{}", device.id))
        .await
        .assert_redirect_to(format!("/devices/{}", device.id));

    assert_eq!(device.playlist_items().count().await?, 0);
    assert!(Screen::find(screen.id).await?.is_some());

    Ok(())
}

#[laravel::test]
async fn playlist_items_can_be_reordered(app: Application) -> laravel::Result<()> {
    let device = Device::factory().approved().create().await?;
    let other = Device::factory().approved().create().await?;
    let screen = Screen::factory().create().await?;
    let first = add_screen(&device, &screen).await?;
    let second = add_screen(&device, &screen).await?;
    let foreign = add_screen(&other, &screen).await?;

    app.put(format!("/devices/{}/playlist-order", device.id))
        .from(&format!("/devices/{}", device.id))
        .json(json!({ "playlist_item_ids": [second.id, first.id, foreign.id] }))
        .await
        .assert_redirect_to(format!("/devices/{}", device.id));

    app.assert_database_has("playlist_items", json!({ "id": second.id, "position": 0 }))
        .await;
    app.assert_database_has("playlist_items", json!({ "id": first.id, "position": 1 }))
        .await;
    app.assert_database_has("playlist_items", json!({ "id": foreign.id, "position": 0 }))
        .await;

    Ok(())
}

#[laravel::test]
async fn device_settings_render_and_update(app: Application) -> laravel::Result<()> {
    let device = Device::factory().approved().create().await?;
    let settings = format!("/devices/{}/settings", device.id);

    app.get(&settings)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Devices/Settings");

    app.put(&settings)
        .from(&settings)
        .json(json!({
            "name": "Kitchen",
            "default_refresh_interval": 300,
            "special_function": "sleep",
            "temperature_profile": "a",
            "maximum_compatibility": true,
        }))
        .await
        .assert_redirect_to(&settings);

    app.assert_database_has(
        "devices",
        json!({
            "id": device.id,
            "name": "Kitchen",
            "default_refresh_interval": 300,
            "special_function": "sleep",
            "temperature_profile": "a",
            "maximum_compatibility": true,
        }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn changing_the_model_and_palette_converts_the_images_again(app: Application) -> laravel::Result<()> {
    let device = create!(Device {
        mac_address: "AA:BB:CC:DD:EE:FF",
        api_key: "secret",
        friendly_id: "ABC123",
        model: "og",
        current_screen_image: "welcome-abc123-1764720000",
    })
    .await?;
    let settings = format!("/devices/{}/settings", device.id);

    app.get(&settings)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("device_model", "og_plus")
        .equals("device_palette", "gray-4")
        .has("models")
        .has("palettes");

    app.put(&settings)
        .from(&settings)
        .json(json!({ "model": "og_plus", "palette": "bw" }))
        .await
        .assert_redirect_to(&settings);

    let device = Device::find(device.id).await?.unwrap();
    assert_eq!(device.model, "og_plus");
    assert_eq!(device.palette.as_deref(), Some("bw"));
    assert_eq!((device.width, device.height), (Some(800), Some(480)));
    assert!(device.current_screen_image.is_none());

    Ok(())
}

#[laravel::test]
async fn switching_to_a_model_without_the_palette_falls_back_to_its_default(app: Application) -> laravel::Result<()> {
    let device = create!(Device {
        mac_address: "AA:BB:CC:DD:EE:FF",
        api_key: "secret",
        friendly_id: "ABC123",
        model: "og_plus",
        palette: "gray-4",
    })
    .await?;

    app.put(format!("/devices/{}/settings", device.id))
        .json(json!({ "model": "waveshare_7_5_bw" }))
        .await;

    let device = Device::find(device.id).await?.unwrap();
    assert_eq!(device.model, "waveshare_7_5_bw");
    assert!(device.palette.is_none());

    Ok(())
}

#[laravel::test]
async fn device_settings_reject_unknown_models_and_palettes(app: Application) -> laravel::Result<()> {
    let device = Device::factory().approved().create().await?;
    let settings = format!("/devices/{}/settings", device.id);

    app.put(&settings)
        .json(json!({ "model": "nope" }))
        .await
        .assert_invalid(&["model"]);

    for unoffered in ["og_png", "og_bmp", "tidbyt", "vestaboard"] {
        app.put(&settings)
            .json(json!({ "model": unoffered }))
            .await
            .assert_invalid(&["model"]);
    }

    app.put(&settings)
        .json(json!({ "model": "waveshare_7_5_bw", "palette": "gray-16" }))
        .await
        .assert_invalid(&["palette"]);

    Ok(())
}

#[laravel::test]
async fn device_settings_save_a_single_field(app: Application) -> laravel::Result<()> {
    let device = Device::factory().approved().create().await?;

    app.put(format!("/devices/{}/settings", device.id))
        .json(json!({ "name": "Hallway" }))
        .await;

    let updated = Device::find(device.id).await?.unwrap();
    assert_eq!(updated.name.as_deref(), Some("Hallway"));
    assert_eq!(updated.model, device.model);
    assert_eq!(updated.default_refresh_interval, device.default_refresh_interval);
    assert_eq!(updated.special_function, device.special_function);

    Ok(())
}

#[laravel::test]
async fn device_settings_reject_a_too_short_refresh_rate(app: Application) -> laravel::Result<()> {
    let device = Device::factory().approved().create().await?;
    let settings = format!("/devices/{}/settings", device.id);

    app.put(&settings)
        .from(&settings)
        .json(json!({
            "default_refresh_interval": 5,
            "special_function": "none",
            "temperature_profile": "default",
            "maximum_compatibility": false,
        }))
        .await
        .assert_invalid(&["default_refresh_interval"]);

    Ok(())
}

#[laravel::test]
async fn device_logs_list_the_newest_first(app: Application) -> laravel::Result<()> {
    let device = Device::factory().approved().create().await?;
    create!(DeviceLog {
        device_id: device.id,
        device_timestamp: laravel::now(),
        log_entry: "first"
    })
    .await?;
    create!(DeviceLog {
        device_id: device.id,
        device_timestamp: laravel::now(),
        log_entry: "second"
    })
    .await?;

    app.get(format!("/devices/{}/logs", device.id))
        .await
        .assert_ok()
        .assert_inertia()
        .component("Devices/Logs")
        .has_count("logs", 2)
        .equals("logs.0.log_entry", "second");

    Ok(())
}

#[laravel::test]
async fn device_logs_filter_by_search(app: Application) -> laravel::Result<()> {
    let device = Device::factory().approved().create().await?;
    create!(DeviceLog {
        device_id: device.id,
        device_timestamp: laravel::now(),
        log_entry: r#"{"message":"WiFi connection failed"}"#
    })
    .await?;
    create!(DeviceLog {
        device_id: device.id,
        device_timestamp: laravel::now(),
        log_entry: r#"{"message":"Display refreshed"}"#
    })
    .await?;

    app.get(format!("/devices/{}/logs?search=+wifi+", device.id))
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("logs", 1)
        .equals("logs.0.log_entry", r#"{"message":"WiFi connection failed"}"#)
        .equals("search", "wifi");

    Ok(())
}

#[laravel::test]
async fn clearing_device_logs_deletes_only_that_devices_logs(app: Application) -> laravel::Result<()> {
    let device = Device::factory().approved().create().await?;
    let other = Device::factory().approved().create().await?;
    for device_id in [device.id, other.id] {
        create!(DeviceLog {
            device_id,
            device_timestamp: laravel::now(),
            log_entry: "entry"
        })
        .await?;
    }

    app.delete(format!("/devices/{}/logs", device.id))
        .from(&format!("/devices/{}/logs", device.id))
        .await
        .assert_redirect_to(format!("/devices/{}/logs", device.id));

    assert!(device.logs().get().await?.is_empty());
    assert_eq!(other.logs().get().await?.len(), 1);

    Ok(())
}

#[laravel::test]
async fn playlist_items_save_a_duration_and_schedule(app: Application) -> laravel::Result<()> {
    let device = Device::factory().approved().create().await?;
    let screen = Screen::factory().create().await?;
    let item = add_screen(&device, &screen).await?;
    let schedule = json!([
        { "days": [1, 2, 3, 4, 5], "from": "09:30", "to": "20:00" },
        { "days": [0, 6], "from": "10:30", "to": "20:00" },
    ]);

    app.put(format!("/devices/{}/playlist-items/{}", device.id, item.id))
        .from(&format!("/devices/{}", device.id))
        .json(json!({ "duration": 900, "schedule": schedule }))
        .await
        .assert_redirect_to(format!("/devices/{}", device.id));

    let item = PlaylistItem::find(item.id).await?.unwrap();
    assert_eq!(item.duration, Some(900));
    assert_eq!(serde_json::to_value(&item.schedule)?, schedule);

    app.get(format!("/devices/{}", device.id))
        .await
        .assert_inertia()
        .equals("playlist_items.0.duration", 900)
        .equals("playlist_items.0.schedule.0.from", "09:30");

    Ok(())
}

#[laravel::test]
async fn playlist_items_reject_invalid_schedules(app: Application) -> laravel::Result<()> {
    let device = Device::factory().approved().create().await?;
    let screen = Screen::factory().create().await?;
    let item = add_screen(&device, &screen).await?;

    app.put(format!("/devices/{}/playlist-items/{}", device.id, item.id))
        .from(&format!("/devices/{}", device.id))
        .json(json!({
            "duration": 10,
            "schedule": [{ "days": [], "from": "25:00", "to": "20:00" }],
        }))
        .await
        .assert_invalid(&["duration", "schedule.0.days", "schedule.0.from"]);

    Ok(())
}

#[laravel::test]
async fn device_settings_validate_the_timezone(app: Application) -> laravel::Result<()> {
    let device = Device::factory().approved().create().await?;
    let settings = format!("/devices/{}/settings", device.id);

    app.put(&settings)
        .from(&settings)
        .json(json!({ "timezone": "Mars/Olympus_Mons" }))
        .await
        .assert_invalid(&["timezone"]);

    app.put(&settings)
        .from(&settings)
        .json(json!({ "timezone": "Europe/Vienna" }))
        .await
        .assert_redirect_to(&settings);

    app.assert_database_has("devices", json!({ "id": device.id, "timezone": "Europe/Vienna" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn device_settings_reject_a_special_function_without_effect(app: Application) -> laravel::Result<()> {
    let device = Device::factory().approved().create().await?;
    let settings = format!("/devices/{}/settings", device.id);

    app.put(&settings)
        .from(&settings)
        .json(json!({ "special_function": "identify" }))
        .await
        .assert_invalid(&["special_function"]);

    Ok(())
}
