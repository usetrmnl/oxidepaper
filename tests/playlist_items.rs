use epaper_pipeline::Model;
use laravel::model::update;
use laravel::testing::prelude::*;
use laravel::{process, storage};

use app::actions::{recipes, screens};
use app::models::{Device, GridCell, MashupLayout, PlaylistItem, Screen, ViewSize};

fn cell(col: u8, row: u8, col_span: u8, row_span: u8) -> GridCell {
    GridCell {
        col,
        row,
        col_span,
        row_span,
    }
}

async fn sized_screen(name: &'static str) -> laravel::Result<Screen> {
    Screen::factory()
        .state(move |screen, _| {
            screen
                .name(name)
                .render_markup(format!("<p>{name} full</p>"))
                .render_markup_half_vertical(format!("<p>{name} half vertical</p>"))
                .render_markup_half_horizontal(format!("<p>{name} half horizontal</p>"))
                .render_markup_quadrant(format!("<p>{name} quadrant</p>"))
        })
        .create()
        .await
}

async fn rendered(device: &Device) -> laravel::Result<String> {
    let playlist = screens::playlist(device).await?;

    recipes::render_item_html(&playlist[0], Model::OG_PLUS, None, Some(device)).await
}

/// Polls as the device and returns the stored image it is sent, such as `screen-1-1767052800`.
async fn poll(app: &Application, device: &Device) -> String {
    let response = app.get("/api/display").header("access-token", &device.api_key).await;
    let url = response.assert_ok().json()["image_url"].as_str().unwrap().to_owned();
    let name = url.rsplit_once('/').unwrap().1;
    name.rsplit_once('.').unwrap().0.to_owned()
}

#[laravel::test]
async fn mashups_can_be_added_to_a_device(app: Application) -> laravel::Result<()> {
    let device = Device::factory().approved().create().await?;
    let weather = Screen::factory().create().await?;
    let calendar = Screen::factory().create().await?;

    app.post(format!("/devices/{}/playlist-items", device.id))
        .from(&format!("/devices/{}", device.id))
        .json(json!({
            "layout": "1Lx2R",
            "slots": [
                { "screen_id": weather.id },
                { "screen_id": calendar.id },
                { "screen_id": weather.id },
            ],
        }))
        .await
        .assert_redirect_to(format!("/devices/{}", device.id));

    let playlist = screens::playlist(&device).await?;
    assert_eq!(playlist.len(), 1);
    assert_eq!(playlist[0].layout, MashupLayout::LeftTwoRight);
    let screen_ids: Vec<u64> = playlist[0].slots.iter().map(|slot| slot.screen_id).collect();
    assert_eq!(screen_ids, [weather.id, calendar.id, weather.id]);

    Ok(())
}

#[laravel::test]
async fn fixed_layouts_need_their_number_of_screens(app: Application) -> laravel::Result<()> {
    let device = Device::factory().approved().create().await?;
    let screen = Screen::factory().create().await?;

    app.post(format!("/devices/{}/playlist-items", device.id))
        .from(&format!("/devices/{}", device.id))
        .json(json!({ "layout": "2x2", "slots": [{ "screen_id": screen.id }] }))
        .await
        .assert_invalid(&["slots"]);

    app.post(format!("/devices/{}/playlist-items", device.id))
        .from(&format!("/devices/{}", device.id))
        .json(json!({ "layout": "4x4", "slots": [{ "screen_id": screen.id }] }))
        .await
        .assert_invalid(&["layout"]);

    assert_eq!(device.playlist_items().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn grid_screens_must_stay_on_the_grid_without_overlapping(app: Application) -> laravel::Result<()> {
    let device = Device::factory().approved().create().await?;
    let screen = Screen::factory().create().await?;
    let store = |slots: serde_json::Value| {
        app.post(format!("/devices/{}/playlist-items", device.id))
            .from(&format!("/devices/{}", device.id))
            .json(json!({ "layout": "3x3", "slots": slots }))
    };

    store(json!([{ "screen_id": screen.id }]))
        .await
        .assert_invalid(&["slots.0.cell"]);
    store(json!([
        { "screen_id": screen.id, "cell": { "col": 2, "row": 1, "col_span": 3, "row_span": 1 } },
    ]))
    .await
    .assert_invalid(&["slots.0.cell"]);
    store(json!([
        { "screen_id": screen.id, "cell": { "col": 1, "row": 1, "col_span": 2, "row_span": 3 } },
        { "screen_id": screen.id, "cell": { "col": 2, "row": 2, "col_span": 1, "row_span": 1 } },
    ]))
    .await
    .assert_invalid(&["slots.1.cell"]);
    store(json!([
        { "screen_id": screen.id, "cell": { "col": 0, "row": 1, "col_span": 1, "row_span": 1 } },
    ]))
    .await
    .assert_invalid(&["slots.0.cell.col"]);

    store(json!([
        { "screen_id": screen.id, "cell": { "col": 1, "row": 1, "col_span": 2, "row_span": 3 } },
        { "screen_id": screen.id, "cell": { "col": 3, "row": 1, "col_span": 1, "row_span": 3 } },
    ]))
    .await
    .assert_redirect_to(format!("/devices/{}", device.id));

    Ok(())
}

#[laravel::test]
async fn updating_an_item_replaces_its_layout_and_screens(app: Application) -> laravel::Result<()> {
    let device = Device::factory().approved().create().await?;
    let first = Screen::factory().create().await?;
    let second = Screen::factory().create().await?;
    let item = screens::add_item(&device, MashupLayout::Full, &[(first.id, None)]).await?;

    app.put(format!("/devices/{}/playlist-items/{}", device.id, item.id))
        .from(&format!("/devices/{}", device.id))
        .json(json!({
            "schedule": [],
            "layout": "1Tx1B",
            "slots": [{ "screen_id": second.id }, { "screen_id": first.id }],
        }))
        .await
        .assert_redirect_to(format!("/devices/{}", device.id));

    let playlist = screens::playlist(&device).await?;
    assert_eq!(playlist[0].layout, MashupLayout::TopBottom);
    let screen_ids: Vec<u64> = playlist[0].slots.iter().map(|slot| slot.screen_id).collect();
    assert_eq!(screen_ids, [second.id, first.id]);

    Ok(())
}

#[laravel::test]
async fn items_of_another_device_are_not_found(app: Application) -> laravel::Result<()> {
    let device = Device::factory().approved().create().await?;
    let other = Device::factory().approved().create().await?;
    let screen = Screen::factory().create().await?;
    let item = screens::add_item(&other, MashupLayout::Full, &[(screen.id, None)]).await?;

    app.delete(format!("/devices/{}/playlist-items/{}", device.id, item.id))
        .await
        .assert_not_found();
    assert!(PlaylistItem::find(item.id).await?.is_some());

    Ok(())
}

#[laravel::test]
async fn mashups_render_each_screen_at_its_slot_size(_app: Application) -> laravel::Result<()> {
    let device = Device::factory().approved().create().await?;
    let weather = sized_screen("Weather").await?;
    let calendar = sized_screen("Calendar").await?;
    let tasks = sized_screen("Tasks").await?;
    screens::add_item(
        &device,
        MashupLayout::LeftTwoRight,
        &[(weather.id, None), (calendar.id, None), (tasks.id, None)],
    )
    .await?;

    let html = rendered(&device).await?;

    assert!(html.contains(r#"class="mashup mashup--1Lx2R""#));
    assert!(html.contains("Weather half vertical"));
    assert!(html.contains("Calendar quadrant"));
    assert!(html.contains("Tasks quadrant"));
    assert!(!html.contains("view--full"));
    assert!(html.find("Weather").unwrap() < html.find("Calendar").unwrap());

    Ok(())
}

#[laravel::test]
async fn grid_mashups_place_each_screen_on_its_cells(_app: Application) -> laravel::Result<()> {
    let device = Device::factory().approved().create().await?;
    let banner = sized_screen("Banner").await?;
    let feature = sized_screen("Feature").await?;
    let side = sized_screen("Side").await?;
    screens::add_item(
        &device,
        MashupLayout::Grid,
        &[
            (banner.id, Some(cell(1, 1, 3, 1))),
            (feature.id, Some(cell(1, 2, 2, 2))),
            (side.id, Some(cell(3, 2, 1, 2))),
        ],
    )
    .await?;

    let html = rendered(&device).await?;

    assert!(html.contains("mashup--3x3"));
    assert!(
        html.contains(
            "mashup-cell mashup-cell--col-1 mashup-cell--col-span-3 mashup-cell--row-1 mashup-cell--row-span-1"
        )
    );
    assert!(html.contains("Banner half horizontal"));
    assert!(html.contains("Feature full"));
    assert!(html.contains("Side half vertical"));

    Ok(())
}

#[laravel::test]
async fn screens_without_markup_for_a_size_fall_back_to_their_full_markup(_app: Application) -> laravel::Result<()> {
    let device = Device::factory().approved().create().await?;
    let plain = Screen::factory()
        .state(|screen, _| screen.render_markup("<p>Only full</p>"))
        .create()
        .await?;
    screens::add_item(&device, MashupLayout::LeftRight, &[(plain.id, None), (plain.id, None)]).await?;

    let html = rendered(&device).await?;

    assert_eq!(html.matches("Only full").count(), 2);
    assert_eq!(html.matches("view--half_vertical").count(), 2);

    Ok(())
}

#[laravel::test]
async fn mashup_images_are_cached_until_one_of_their_screens_changes(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let _processes = process::fake();
    let device = Device::factory().approved().create().await?;
    let first = Screen::factory().create().await?;
    let mut second = Screen::factory().create().await?;
    screens::add_item(&device, MashupLayout::TopBottom, &[(first.id, None), (second.id, None)]).await?;

    let filename = poll(&app, &device).await;
    assert!(filename.starts_with("mashup-"));
    disk.assert_exists(&format!("screens/og_plus/gray-4/{filename}.png"))
        .await;
    assert_eq!(poll(&app, &device).await, filename);

    app.travel(1.minutes());
    update!(second { name: "Renamed" }).await?;

    assert_ne!(poll(&app, &device).await, filename);

    Ok(())
}

#[laravel::test]
async fn devices_showing_the_same_mashup_share_its_image(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;
    let _processes = process::fake();
    let first = Screen::factory().create().await?;
    let second = Screen::factory().create().await?;
    let slots = [(first.id, None), (second.id, None)];
    let kitchen = Device::factory().approved().create().await?;
    let hallway = Device::factory().approved().create().await?;
    screens::add_item(&kitchen, MashupLayout::LeftRight, &slots).await?;
    screens::add_item(&hallway, MashupLayout::LeftRight, &slots).await?;

    let filename = poll(&app, &kitchen).await;

    assert_eq!(poll(&app, &hallway).await, filename);
    let playlist = screens::playlist(&hallway).await?;
    assert!(screens::cached_item_url(&hallway, &playlist[0]).await?.is_some());

    Ok(())
}

#[laravel::test]
async fn a_single_screen_keeps_its_own_render_key(_app: Application) -> laravel::Result<()> {
    let device = Device::factory().approved().create().await?;
    let screen = Screen::factory().create().await?;
    screens::add_item(&device, MashupLayout::Full, &[(screen.id, None)]).await?;

    let playlist = screens::playlist(&device).await?;

    assert_eq!(playlist[0].render_key(), screen.render_key());

    Ok(())
}

#[test]
fn grid_cells_take_the_markup_for_their_shape() {
    assert_eq!(cell(1, 1, 1, 1).view_size(), ViewSize::Quadrant);
    assert_eq!(cell(1, 1, 3, 1).view_size(), ViewSize::HalfHorizontal);
    assert_eq!(cell(3, 1, 1, 3).view_size(), ViewSize::HalfVertical);
    assert_eq!(cell(1, 1, 2, 2).view_size(), ViewSize::Full);
    assert!(!cell(2, 1, 3, 1).fits());
    assert!(cell(1, 1, 2, 2).overlaps(&cell(2, 2, 1, 1)));
    assert!(!cell(1, 1, 2, 2).overlaps(&cell(3, 1, 1, 3)));
}
