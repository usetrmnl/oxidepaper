use laravel::cache;
use laravel::model::create;
use laravel::testing::prelude::*;

use app::actions::screens;
use app::models::{Device, MashupLayout, PlaylistItemSlot, Screen};

#[laravel::test]
async fn index_lists_approved_and_pending_devices(app: Application) -> laravel::Result<()> {
    let approved = Device::factory().approved().create().await?;
    let pending = Device::factory().create().await?;

    app.get("/devices")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Devices/Index")
        .has_count("devices", 1)
        .has_count("pending_devices", 1)
        .equals("devices.0.friendly_id", approved.friendly_id.as_str())
        .equals("pending_devices.0.friendly_id", pending.friendly_id.as_str())
        .missing("devices.0.api_key")
        .has("server_url")
        .equals("app_url_is_local", false);

    Ok(())
}

fn app_on_localhost() -> Application {
    app::testing::configure()
        .with_env("APP_URL", "http://localhost:8000")
        .create()
}

#[laravel::test(app = app_on_localhost)]
async fn index_warns_when_app_url_is_localhost(app: Application) {
    app.get("/devices")
        .await
        .assert_inertia()
        .equals("app_url", "http://localhost:8000")
        .equals("app_url_is_local", true);
}

#[laravel::test]
async fn the_add_device_modal_opens_and_closes_the_pairing_window(app: Application) -> laravel::Result<()> {
    app.post("/devices/pairing")
        .header("referer", "/devices")
        .await
        .assert_redirect_to("/devices");
    assert!(cache::has("device-pairing").await?);

    app.delete("/devices/pairing").await.assert_redirect();
    assert!(!cache::has("device-pairing").await?);

    Ok(())
}

#[laravel::test]
async fn devices_can_be_approved(app: Application) -> laravel::Result<()> {
    let device = Device::factory().create().await?;

    app.post(format!("/devices/{}/approval", device.id))
        .header("referer", "/devices")
        .await
        .assert_redirect_to("/devices");

    let device = Device::find(device.id).await?.unwrap();
    assert!(device.approved_at.is_some());

    Ok(())
}

#[laravel::test]
async fn approving_an_unknown_device_returns_not_found(app: Application) {
    app.post("/devices/999/approval").await.assert_not_found();
}

#[laravel::test]
async fn show_lists_the_device_screens_in_order(app: Application) -> laravel::Result<()> {
    let device = Device::factory().approved().create().await?;
    let first = Screen::factory().create().await?;
    let second = Screen::factory().create().await?;
    screens::add_item(&device, MashupLayout::Full, &[(first.id, None)]).await?;
    let mashup = screens::add_item(&device, MashupLayout::LeftRight, &[(second.id, None), (first.id, None)]).await?;

    app.get(format!("/devices/{}", device.id))
        .await
        .assert_ok()
        .assert_inertia()
        .component("Devices/Show")
        .equals("device.friendly_id", device.friendly_id.as_str())
        .missing("device.api_key")
        .has_count("playlist_items", 2)
        .equals("playlist_items.0.screens.0.id", first.id)
        .equals("playlist_items.1.id", mashup.id)
        .equals("playlist_items.1.layout", "1Lx1R")
        .equals("playlist_items.1.name", format!("{} | {}", second.name, first.name))
        .has_count("playlist_items.1.screens", 2)
        .equals("up_next", 0)
        .has_count("available_screens", 2);

    Ok(())
}

#[laravel::test]
async fn showing_an_unknown_device_returns_not_found(app: Application) {
    app.get("/devices/999").await.assert_not_found();
}

#[laravel::test]
async fn framework_classes_follow_the_model_and_palette(_app: Application) -> laravel::Result<()> {
    let one_bit = create!(Device {
        mac_address: "AA:BB:CC:DD:EE:01",
        api_key: "one",
        friendly_id: "ONE111",
        model: "og_png",
        palette: "bw",
    })
    .await?;
    let default_palette = create!(Device {
        mac_address: "AA:BB:CC:DD:EE:02",
        api_key: "two",
        friendly_id: "TWO222",
        model: "v2",
    })
    .await?;

    assert_eq!(one_bit.framework_classes(), "screen--1bit screen--ogv2 screen--md");
    assert_eq!(
        default_palette.framework_classes(),
        "screen--4bit screen--v2 screen--lg"
    );

    Ok(())
}

#[laravel::test]
async fn battery_and_wifi_are_reported_as_percentages(_app: Application) -> laravel::Result<()> {
    let device = create!(Device {
        mac_address: "AA:BB:CC:DD:EE:03",
        api_key: "three",
        friendly_id: "THR333",
        model: "og_png",
        last_battery_voltage: 3.6,
        last_rssi_level: -70,
    })
    .await?;
    let unreported = Device::factory().create().await?;

    assert_eq!(device.battery_percentage(), Some(50));
    assert_eq!(device.wifi_strength(), Some(60));
    assert_eq!(unreported.wifi_strength(), None);

    Ok(())
}

#[laravel::test]
async fn devices_can_be_deleted_with_their_playlist(app: Application) -> laravel::Result<()> {
    let device = Device::factory().approved().create().await?;
    let screen = Screen::factory().create().await?;
    screens::add_item(&device, MashupLayout::Full, &[(screen.id, None)]).await?;

    app.delete(format!("/devices/{}", device.id))
        .await
        .assert_redirect_to("/devices");

    assert!(Device::find(device.id).await?.is_none());
    assert!(Screen::find(screen.id).await?.is_some());
    assert_eq!(PlaylistItemSlot::query().count().await?, 0);

    Ok(())
}
