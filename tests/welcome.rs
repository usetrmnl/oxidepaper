use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::Device;

#[laravel::test]
async fn the_dashboard_page_renders(app: Application) {
    app.get("/").await.assert_ok().assert_inertia().component("Dashboard");
}

#[laravel::test]
async fn the_dashboard_shows_the_current_screen_of_approved_devices(app: Application) -> laravel::Result<()> {
    create!(Device {
        mac_address: "AA:BB:CC:DD:EE:01",
        api_key: "first",
        friendly_id: "SHOWN1",
        model: "og_png",
        current_screen_image: "welcome-shown1-1764720000",
        approved_at: laravel::now(),
    })
    .await?;
    Device::factory().approved().create().await?;
    Device::factory().create().await?;

    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard")
        .has_count("devices", 2)
        .equals("devices.0.device.friendly_id", "SHOWN1")
        .satisfies("devices.0.image_url", |url: String| {
            url.contains("welcome-shown1-1764720000")
        })
        .equals("devices.1.image_url", json!(null));

    Ok(())
}

#[laravel::test]
async fn the_devices_page_renders(app: Application) {
    app.get("/devices")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Devices/Index");
}

#[laravel::test]
async fn the_screens_page_renders(app: Application) {
    app.get("/screens")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Screens/Index");
}

#[laravel::test]
async fn pages_link_the_favicon_and_web_manifest(app: Application) {
    app.get("/")
        .await
        .assert_head()
        .link("icon", "/favicon.svg")
        .link("apple-touch-icon", "/apple-touch-icon.png")
        .link("manifest", "/site.webmanifest")
        .meta("theme-color", "#f8654b");
}
