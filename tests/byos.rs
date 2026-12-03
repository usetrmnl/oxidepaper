use laravel::db;
use laravel::http::client;
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::{process, storage};

use app::actions::screens;
use app::models::{Device, DeviceLog, MashupLayout, PlaylistItem, ScheduleRule, Screen};

const MAC: &str = "AA:BB:CC:DD:EE:FF";

#[laravel::test]
async fn setup_registers_a_new_device(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;

    let response = app
        .get("/api/setup")
        .header("id", MAC)
        .header("fw-version", "1.8.16")
        .header("model", "og")
        .await;

    response
        .assert_ok()
        .assert_json_path("status", 200)
        .assert_json_path_where("api_key", |key: String| key.len() == 32)
        .assert_json_path_where("friendly_id", |id: String| id.len() == 6)
        .assert_json_path_where("image_url", |url: String| url.ends_with(".png"));

    let device = Device::first_where(Device::mac_address.eq(MAC)).await?.unwrap();
    let screen = device.current_screen_image.clone().unwrap();

    assert_eq!(device.model, "og_plus");
    assert!(device.approved_at.is_none());
    assert_eq!(device.last_firmware_version.as_deref(), Some("1.8.16"));
    assert_eq!(response.json()["api_key"], device.api_key);
    assert!(
        response.json()["message"]
            .as_str()
            .unwrap()
            .contains(&device.friendly_id)
    );
    disk.assert_exists(&format!("screens/og_plus/gray-4/{screen}.png"))
        .await;

    Ok(())
}

#[laravel::test]
async fn setup_returns_a_known_device_while_pairing_is_open(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;
    let device = Device::factory().create().await?;
    app.post("/devices/pairing").await.assert_redirect();

    app.get("/api/setup")
        .header("id", &device.mac_address)
        .await
        .assert_ok()
        .assert_json_path("api_key", device.api_key.as_str())
        .assert_json_path("friendly_id", device.friendly_id.as_str());

    assert_eq!(Device::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn setup_denies_a_known_device_while_pairing_is_closed(app: Application) -> laravel::Result<()> {
    let device = Device::factory().create().await?;

    let response = app.get("/api/setup").header("id", &device.mac_address).await;

    response.assert_forbidden();
    assert!(!response.text().contains(&device.api_key));
    app.assert_database_has("device_logs", json!({ "device_id": device.id }))
        .await;

    Ok(())
}

#[laravel::test]
async fn setup_requires_a_mac_address(app: Application) {
    app.get("/api/setup").await.assert_status(400);
}

#[laravel::test]
async fn setup_maps_the_x_model_header(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;

    app.get("/api/setup")
        .header("id", MAC)
        .header("model", "x")
        .await
        .assert_ok();

    app.assert_database_has("devices", json!({ "mac_address": MAC, "model": "trmnl_x" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn display_returns_the_current_screen(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;
    let device = Device::factory().create().await?;

    let response = app
        .get("/api/display")
        .header("id", &device.mac_address)
        .header("access-token", &device.api_key)
        .header("battery-voltage", "4.1")
        .header("rssi", "-54")
        .header("fw-version", "1.8.16")
        .header("width", "800")
        .header("height", "480")
        .await;

    response
        .assert_ok()
        .assert_json_path("status", 0)
        .assert_json_path("refresh_rate", 900)
        .assert_json_path("reset_firmware", false)
        .assert_json_path("update_firmware", false)
        .assert_json_path("special_function", "sleep")
        .assert_json_path("maximum_compatibility", false)
        .assert_json_path("temperature_profile", "default");

    assert_firmware_filename(response.json()["filename"].as_str().unwrap());
    assert!(response.json()["image_url"].as_str().unwrap().ends_with(".png"));

    let device = Device::find(device.id).await?.unwrap();
    assert_eq!(device.last_battery_voltage, Some(4.1));
    assert_eq!(device.last_rssi_level, Some(-54));
    assert_eq!(device.last_firmware_version.as_deref(), Some("1.8.16"));
    assert_eq!(device.width, Some(800));
    assert!(device.last_refreshed_at.is_some());

    Ok(())
}

#[laravel::test]
async fn display_keeps_the_filename_until_the_screen_changes(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;
    let device = Device::factory().create().await?;

    let request = || {
        app.get("/api/display")
            .header("id", &device.mac_address)
            .header("access-token", &device.api_key)
    };
    let first = request().await.json()["filename"].clone();
    let second = request().await.json()["filename"].clone();

    assert_eq!(first, second);

    Ok(())
}

#[laravel::test]
async fn display_rejects_an_invalid_token(app: Application) -> laravel::Result<()> {
    let device = create!(Device {
        mac_address: MAC,
        api_key: "secret",
        friendly_id: "ABC123",
        model: "og",
    })
    .await?;

    app.get("/api/display")
        .header("id", &device.mac_address)
        .header("access-token", "wrong")
        .await
        .assert_unauthorized();

    app.get("/api/display")
        .header("id", &device.mac_address)
        .await
        .assert_unauthorized();

    app.get("/api/display")
        .header("id", "00:00:00:00:00:00")
        .header("access-token", "secret")
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn display_accepts_the_access_token_without_a_mac_address(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;
    let device = Device::factory().create().await?;

    app.get("/api/display")
        .header("access-token", &device.api_key)
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn logs_accept_the_access_token_without_a_mac_address(app: Application) -> laravel::Result<()> {
    let device = Device::factory().create().await?;

    app.post("/api/log")
        .header("access-token", &device.api_key)
        .header("model-id", "og")
        .json(json!({
            "logs": [{
                "created_at": 1609459200,
                "id": 1,
                "message": "Failed to resolve hostname on attempt 1",
                "source_line": 598,
                "source_path": "src/bl.cpp",
                "wifi_signal": -74,
                "battery_voltage": 4.2,
                "wake_reason": "timer",
            }]
        }))
        .await
        .assert_no_content();

    let logs = device.logs().get().await?;
    assert_eq!(logs.len(), 1);
    assert!(logs[0].log_entry.contains("Failed to resolve hostname"));
    assert_eq!(logs[0].device_timestamp.as_second(), 1609459200);

    Ok(())
}

#[laravel::test]
async fn logs_are_stamped_with_the_creation_timestamp_or_else_when_received(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let device = Device::factory().create().await?;

    app.post("/api/log")
        .header("access-token", &device.api_key)
        .json(json!({
            "logs": [
                { "creation_timestamp": 1609459200, "log_message": "Stamped" },
                { "log_message": "Unstamped" },
            ]
        }))
        .await
        .assert_no_content();

    let logs = device.logs().get().await?;
    assert_eq!(logs[0].device_timestamp.as_second(), 1609459200);
    assert_eq!(
        logs[1].device_timestamp.as_microsecond(),
        laravel::now().timestamp().as_microsecond()
    );

    Ok(())
}

#[laravel::test]
async fn display_renders_in_the_chosen_palette(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let device = create!(Device {
        mac_address: MAC,
        api_key: "secret",
        friendly_id: "ABC123",
        model: "og_plus",
        palette: "bw",
    })
    .await?;
    let screen = Screen::factory().create().await?;
    add_screen(&device, &screen).await?;
    let _processes = process::fake();

    app.get("/api/display")
        .header("access-token", &device.api_key)
        .await
        .assert_ok();

    disk.assert_exists(&format!("screens/og_plus/bw/{}.png", screen.render_key()))
        .await;

    Ok(())
}

#[laravel::test]
async fn devices_can_post_logs(app: Application) -> laravel::Result<()> {
    let device = Device::factory().create().await?;

    app.post("/api/log")
        .header("id", &device.mac_address)
        .header("access-token", &device.api_key)
        .json(json!({ "logs": [{ "message": "Failed to download image" }] }))
        .await
        .assert_no_content();

    let logs = device.logs().get().await?;
    assert_eq!(logs.len(), 1);
    assert!(logs[0].log_entry.contains("Failed to download image"));

    app.post("/api/log")
        .header("id", &device.mac_address)
        .header("access-token", "wrong")
        .json(json!({ "logs": [] }))
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn display_cycles_through_the_device_screens_in_order(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let _processes = process::fake();
    let device = Device::factory().approved().create().await?;
    let first = Screen::factory().create().await?;
    let second = Screen::factory().create().await?;
    add_screen(&device, &first).await?;
    add_screen(&device, &second).await?;

    let request = || {
        app.get("/api/display")
            .header("id", &device.mac_address)
            .header("access-token", &device.api_key)
    };

    let shown = [
        shown(&request().await),
        shown(&request().await),
        shown(&request().await),
    ];

    assert_eq!(shown[0], first.render_key());
    assert_eq!(shown[1], second.render_key());
    assert_eq!(shown[2], first.render_key());
    disk.assert_exists(&format!("screens/og_plus/gray-4/{}.png", first.render_key()))
        .await;

    let device = Device::find(device.id).await?.unwrap();
    assert_eq!(device.current_screen_image, Some(first.render_key()));

    Ok(())
}

#[laravel::test]
async fn display_fetches_stale_recipe_data_before_rendering(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    let _processes = process::fake().with("*trmnl-liquid-cli*", "<p>Rendered</p>");
    let http = client::fake().with(
        "example.com/*",
        json!({ "joke": "I'm reading a book on anti-gravity." }),
    );
    let device = Device::factory().approved().create().await?;
    let screen = Screen::factory().polling("https://example.com/joke").create().await?;
    add_screen(&device, &screen).await?;

    let filename = async || {
        app.get("/api/display")
            .header("access-token", &device.api_key)
            .await
            .assert_ok()
            .json()["image_url"]
            .as_str()
            .unwrap()
            .to_owned()
    };

    let before = filename().await;
    http.assert_sent_count(1);
    assert!(before.contains(&Screen::find_or_fail(screen.id).await?.render_key()));

    app.travel(screen.data_stale_minutes.minutes());
    let after = filename().await;

    http.assert_sent_count(2);
    assert_ne!(before, after);
    assert!(after.contains(&Screen::find_or_fail(screen.id).await?.render_key()));

    Ok(())
}

#[laravel::test]
async fn display_names_each_screen_for_the_firmware_history(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;
    let _processes = process::fake();
    let device = Device::factory().approved().create().await?;
    let mut first = Screen::factory().create().await?;
    let second = Screen::factory().create().await?;
    add_screen(&device, &first).await?;
    add_screen(&device, &second).await?;

    let request = async || {
        app.get("/api/display")
            .header("access-token", &device.api_key)
            .await
            .json()["filename"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let shown_first = request().await;
    let shown_second = request().await;

    assert_firmware_filename(&shown_first);
    assert_firmware_filename(&shown_second);
    assert_ne!(shown_first[..13], shown_second[..13]);
    assert_eq!(request().await, shown_first);

    app.travel(1.minutes());
    update!(first { name: "Renamed" }).await?;
    request().await;
    let edited = request().await;

    assert_eq!(edited[..13], shown_first[..13]);
    assert_ne!(edited, shown_first);

    Ok(())
}

#[laravel::test]
async fn display_keeps_unchanged_screens_inside_the_firmware_history_window(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;
    let _processes = process::fake();
    let device = Device::factory().approved().create().await?;
    let screen = Screen::factory().create().await?;
    add_screen(&device, &screen).await?;

    app.travel(30.days());
    let response = app.get("/api/display").header("access-token", &device.api_key).await;

    let filename = response.json()["filename"].as_str().unwrap().to_owned();
    let timestamp: i64 = filename.rsplit_once('-').unwrap().1.parse().unwrap();
    let age = laravel::now().timestamp().as_second() - timestamp;
    assert!((0..12 * 60 * 60).contains(&age), "{filename} is {age}s old");

    Ok(())
}

#[laravel::test]
async fn display_keeps_a_mashup_identity_while_its_screens_change(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;
    let _processes = process::fake();
    let device = Device::factory().approved().create().await?;
    let first = Screen::factory().create().await?;
    let mut second = Screen::factory().create().await?;
    screens::add_item(&device, MashupLayout::LeftRight, &[(first.id, None), (second.id, None)]).await?;

    let request = async || {
        app.get("/api/display")
            .header("access-token", &device.api_key)
            .await
            .json()["filename"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let before = request().await;

    app.travel(1.minutes());
    update!(second { name: "Renamed" }).await?;
    let after = request().await;

    assert!(before.starts_with("mashup-"));
    assert_firmware_filename(&before);
    assert_eq!(after[..13], before[..13]);
    assert_ne!(after, before);

    Ok(())
}

#[laravel::test]
async fn display_answers_a_rewind_with_the_previous_screen(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;
    let _processes = process::fake();
    let device = Device::factory().approved().create().await?;
    let first = Screen::factory().create().await?;
    let second = Screen::factory().create().await?;
    let third = Screen::factory().create().await?;
    for screen in [&first, &second, &third] {
        add_screen(&device, screen).await?;
    }

    let poll = || app.get("/api/display").header("access-token", &device.api_key);
    let rewind = || poll().header("special_function", "rewind");
    let shown_first = poll().await;
    poll().await;

    let back = rewind().await;
    back.assert_json_path("action", "guest_mode");
    assert_eq!(shown(&back), first.render_key());
    assert_eq!(back.json()["filename"], shown_first.json()["filename"]);

    let wrapped = rewind().await;
    assert_eq!(shown(&wrapped), third.render_key());

    let forward = poll().await;
    assert!(forward.json().get("action").is_none());
    assert_eq!(shown(&forward), first.render_key());

    Ok(())
}

/// The stored image a display response points at, such as `screen-1-1767052800`.
fn shown(response: &TestResponse) -> String {
    let url = response.json()["image_url"].as_str().unwrap().to_owned();
    let name = url.rsplit_once('/').unwrap().1;
    name.rsplit_once('.').unwrap().0.to_owned()
}

fn assert_firmware_filename(filename: &str) {
    let (prefix, rest) = filename.split_at(7);
    let (identity, timestamp) = rest.split_once('-').unwrap();
    assert!(prefix == "screen-" || prefix == "mashup-", "{filename}");
    assert!(
        identity.len() == 6 && identity.bytes().all(|b| b.is_ascii_hexdigit()),
        "{filename}"
    );
    assert!(
        timestamp.len() == 10 && timestamp.bytes().all(|b| b.is_ascii_digit()),
        "{filename}"
    );
}

async fn add_screen(device: &Device, screen: &Screen) -> laravel::Result<PlaylistItem> {
    screens::add_item(device, MashupLayout::Full, &[(screen.id, None)]).await
}

fn rule(days: &[i8], from: &str, to: &str) -> ScheduleRule {
    ScheduleRule {
        days: days.to_vec(),
        from: from.into(),
        to: to.into(),
    }
}

#[laravel::test]
async fn display_keeps_a_screen_up_for_its_duration(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;
    let _processes = process::fake();
    let device = Device::factory().approved().create().await?;
    let first = Screen::factory().create().await?;
    let second = Screen::factory().create().await?;
    let mut item = add_screen(&device, &first).await?;
    update!(item { duration: Some(1800) }).await?;
    add_screen(&device, &second).await?;
    app.freeze_second();

    let request = || {
        app.get("/api/display")
            .header("id", &device.mac_address)
            .header("access-token", &device.api_key)
    };

    let response = request().await;
    response.assert_json_path("refresh_rate", 900);
    assert_eq!(shown(&response), first.render_key());

    app.travel(20.minutes());
    let response = request().await;
    response.assert_json_path("refresh_rate", 600);
    assert_eq!(shown(&response), first.render_key());

    app.travel(10.minutes());
    let response = request().await;
    response.assert_json_path("refresh_rate", 900);
    assert_eq!(shown(&response), second.render_key());

    Ok(())
}

#[laravel::test]
async fn display_skips_screens_outside_their_schedule(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;
    let _processes = process::fake();
    let mut device = Device::factory().approved().create().await?;
    update!(device {
        timezone: "Europe/Vienna"
    })
    .await?;
    let weekdays = Screen::factory().create().await?;
    let evenings = Screen::factory().create().await?;
    let mut item = add_screen(&device, &weekdays).await?;
    update!(item {
        schedule: db::Json(vec![rule(&[1, 2, 3, 4, 5], "09:30", "20:00")]),
    })
    .await?;
    let mut item = add_screen(&device, &evenings).await?;
    update!(item {
        schedule: db::Json(vec![rule(&[1], "20:00", "06:00")]),
    })
    .await?;

    let request = || {
        app.get("/api/display")
            .header("id", &device.mac_address)
            .header("access-token", &device.api_key)
    };

    // Monday 10:00 in Vienna.
    app.travel_to("2026-12-21T09:00:00Z".parse::<Timestamp>()?);
    for _ in 0..2 {
        assert_eq!(shown(&request().await), weekdays.render_key());
    }

    // Tuesday 01:00 in Vienna, still inside Monday's overnight window.
    app.travel_to("2026-12-22T00:00:00Z".parse::<Timestamp>()?);
    assert_eq!(shown(&request().await), evenings.render_key());

    // Saturday noon: nothing is scheduled, so the device keeps its last image.
    app.travel_to("2026-12-26T11:00:00Z".parse::<Timestamp>()?);
    assert_eq!(shown(&request().await), evenings.render_key());

    Ok(())
}

#[laravel::test]
async fn display_shows_the_welcome_screen_until_the_device_is_approved(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;
    let device = Device::factory().create().await?;

    let response = app
        .get("/api/display")
        .header("id", &device.mac_address)
        .header("access-token", &device.api_key)
        .await;

    assert!(shown(&response).starts_with("welcome-"));

    Ok(())
}

#[laravel::test]
async fn display_shows_the_caught_up_screen_when_an_approved_device_has_no_screens(
    app: Application,
) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let mut device = Device::factory().approved().create().await?;
    update!(device {
        current_screen_image: "welcome-abc123-1764720000"
    })
    .await?;

    let request = || {
        app.get("/api/display")
            .header("id", &device.mac_address)
            .header("access-token", &device.api_key)
    };
    let first = shown(&request().await);
    let second = shown(&request().await);

    assert!(first.starts_with("caught_up-"));
    assert_eq!(first, second);
    disk.assert_exists(&format!("screens/og_plus/gray-4/{first}.png")).await;

    Ok(())
}

#[laravel::test]
async fn setup_is_throttled_per_client(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;

    for index in 0..3 {
        app.get("/api/setup")
            .header("id", format!("AA:BB:CC:DD:EE:{index:02}"))
            .await
            .assert_ok();
    }

    app.get("/api/setup")
        .header("id", "AA:BB:CC:DD:EE:03")
        .await
        .assert_status(429);
    app.get("/api/setup")
        .header("id", "AA:BB:CC:DD:EE:03")
        .with_ip([203, 0, 113, 7])
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn logs_store_a_limited_number_of_truncated_entries(app: Application) -> laravel::Result<()> {
    let device = Device::factory().create().await?;
    let entries: Vec<_> = (0..60).map(|_| json!({ "message": "x".repeat(10_000) })).collect();

    app.post("/api/log")
        .header("access-token", &device.api_key)
        .json(json!({ "logs": entries }))
        .await
        .assert_no_content();

    let logs = device.logs().get().await?;
    assert_eq!(logs.len(), 50);
    assert!(logs.iter().all(|log| log.log_entry.len() == 4096));

    Ok(())
}

#[laravel::test]
async fn pruning_removes_device_logs_older_than_a_month(app: Application) -> laravel::Result<()> {
    let device = Device::factory().create().await?;
    create!(DeviceLog {
        device_id: device.id,
        device_timestamp: laravel::now(),
        log_entry: "old",
    })
    .await?;

    app.travel(31.days());
    create!(DeviceLog {
        device_id: device.id,
        device_timestamp: laravel::now(),
        log_entry: "recent",
    })
    .await?;

    DeviceLog::prune().await?;

    let logs = device.logs().get().await?;
    assert_eq!(logs.len(), 1);
    assert_eq!(logs[0].log_entry, "recent");

    Ok(())
}
