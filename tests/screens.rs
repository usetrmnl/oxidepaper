use laravel::http::client;
use laravel::http::client::Attachment;
use laravel::model::update;
use laravel::process;
use laravel::storage;
use laravel::testing::prelude::*;

use app::actions::screens;
use app::models::{ConfigurationTemplate, Device, MashupLayout, PlaylistItemSlot, Screen, Settings, TransformLanguage};

#[laravel::test]
async fn index_lists_screens_with_their_playlist_counts(app: Application) -> laravel::Result<()> {
    let screen = Screen::factory().create().await?;
    let device = Device::factory().approved().create().await?;
    screens::add_item(&device, MashupLayout::Full, &[(screen.id, None)]).await?;

    app.get("/screens")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Screens/Index")
        .has_count("screens", 1)
        .equals("screens.0.slots_count", 1);

    Ok(())
}

#[laravel::test]
async fn create_offers_the_ways_to_add_a_recipe_for_a_device(app: Application) -> laravel::Result<()> {
    let device = Device::factory().approved().create().await?;

    app.get(format!("/screens/create?device={}", device.id))
        .await
        .assert_ok()
        .assert_inertia()
        .component("Screens/Create")
        .equals("device.id", device.id)
        .has("server_url");

    Ok(())
}

#[laravel::test]
async fn show_lists_the_settings_without_the_author_bio(app: Application) -> laravel::Result<()> {
    let screen = Screen::factory()
        .polling("https://example.com/weather")
        .state(|screen, _| {
            screen.configuration_template(ConfigurationTemplate {
                custom_fields: vec![
                    json!({ "keyname": "author_bio", "field_type": "author_bio", "description": "By me" }),
                    json!({ "keyname": "city", "field_type": "string", "name": "City" }),
                ],
            })
        })
        .create()
        .await?;

    app.get(format!("/screens/{}", screen.id))
        .await
        .assert_ok()
        .assert_inertia()
        .component("Screens/Show")
        .has_count("form_fields", 1)
        .equals("form_fields.0.keyname", "city")
        .has("server_url")
        .load_deferred_props()
        .await
        .equals("polling.urls.0", "https://example.com/weather");

    Ok(())
}

#[laravel::test]
async fn show_includes_the_recipe_source_as_trmnlp_pulls_it(app: Application) -> laravel::Result<()> {
    let screen = Screen::factory()
        .transform(TransformLanguage::Node, "function transform(input) { return input; }")
        .create()
        .await?;

    app.get(format!("/screens/{}", screen.id))
        .await
        .assert_ok()
        .assert_inertia()
        .component("Screens/Show")
        .has_count("source_files", 3)
        .equals("source_files.0.name", "settings.yml")
        .equals("source_files.1.name", "full.liquid")
        .equals("source_files.1.language", "liquid")
        .equals("source_files.1.code", screen.render_markup.clone().unwrap_or_default())
        .equals("source_files.2.name", "transform.js")
        .equals("source_files.2.language", "node");

    Ok(())
}

#[laravel::test]
async fn show_offers_the_default_timezone_for_timezone_fields(app: Application) -> laravel::Result<()> {
    let mut setting = Settings::current().await?;
    setting.set_timezone("Europe/Vienna").await?;
    let screen = Screen::factory().create().await?;

    app.get(format!("/screens/{}", screen.id))
        .await
        .assert_ok()
        .assert_inertia()
        .equals("default_timezone", "Europe/Vienna");

    Ok(())
}

#[laravel::test]
async fn show_fills_the_polling_url_with_the_settings_after_the_page_loads(app: Application) -> laravel::Result<()> {
    let processes = process::fake().with("*trmnl-liquid-cli*", "https://example.com/weather?city=Vienna\n");
    let screen = Screen::factory()
        .polling("https://example.com/weather?city={{ city }}")
        .state(|screen, _| screen.configuration(json!({ "city": "Vienna" })))
        .create()
        .await?;

    let page = app
        .get(format!("/screens/{}", screen.id))
        .await
        .assert_ok()
        .assert_inertia();

    page.missing("polling").deferred("default", &["polling"]);
    processes.assert_nothing_ran();

    page.load_deferred_props()
        .await
        .equals("polling.urls.0", "https://example.com/weather?city=Vienna");
    processes.assert_ran_where(|process| process.command().contains("trmnl-liquid-cli"));

    Ok(())
}

#[laravel::test]
async fn updating_keeps_only_the_recipe_settings(app: Application) -> laravel::Result<()> {
    let screen = Screen::factory()
        .state(|screen, _| {
            screen.configuration_template(ConfigurationTemplate {
                custom_fields: vec![json!({ "keyname": "city", "field_type": "string" })],
            })
        })
        .create()
        .await?;

    app.put(format!("/screens/{}", screen.id))
        .json(json!({
            "name": "Weather",
            "data_stale_minutes": 30,
            "configuration": { "city": "Vienna", "injected": "nope" },
        }))
        .await
        .assert_redirect();

    let screen = Screen::find_or_fail(screen.id).await?;
    assert_eq!(screen.name, "Weather");
    assert_eq!(screen.data_stale_minutes, 30);
    assert_eq!(screen.configuration, json!({ "city": "Vienna" }));

    Ok(())
}

#[laravel::test]
async fn updating_stores_every_option_of_a_multiple_select(app: Application) -> laravel::Result<()> {
    let screen = Screen::factory()
        .state(|screen, _| {
            screen.configuration_template(ConfigurationTemplate {
                custom_fields: vec![json!({
                    "keyname": "area",
                    "field_type": "select",
                    "multiple": true,
                    "options": [{ "Europe": "europe" }, { "Africa": "africa" }],
                })],
            })
        })
        .create()
        .await?;

    app.put(format!("/screens/{}", screen.id))
        .json(json!({
            "name": "Ridgelines",
            "data_stale_minutes": 30,
            "configuration": { "area": ["europe", "africa"] },
        }))
        .await
        .assert_redirect();

    let screen = Screen::find_or_fail(screen.id).await?;
    assert_eq!(screen.configuration, json!({ "area": ["europe", "africa"] }));

    Ok(())
}

#[laravel::test]
async fn updating_requires_a_name_and_an_interval(app: Application) -> laravel::Result<()> {
    let screen = Screen::factory().create().await?;

    app.put(format!("/screens/{}", screen.id))
        .json(json!({ "name": "", "data_stale_minutes": 0 }))
        .await
        .assert_invalid(&["name", "data_stale_minutes"]);

    Ok(())
}

#[laravel::test]
async fn screens_can_be_deleted(app: Application) -> laravel::Result<()> {
    let screen = Screen::factory().create().await?;

    app.delete(format!("/screens/{}", screen.id))
        .await
        .assert_redirect_to("/screens");

    assert!(Screen::find(screen.id).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn previews_render_the_recipe_with_its_data(app: Application) -> laravel::Result<()> {
    let processes = process::fake().with("*trmnl-liquid-cli*", |invocation: &process::Invocation| {
        let markup = String::from_utf8_lossy(invocation.input().unwrap_or_default()).into_owned();
        process::result().output(markup.replace("{{ greeting }}", "Hello"))
    });
    let screen = Screen::factory().create().await?;

    app.post(format!("/screens/{}/preview", screen.id))
        .json(json!({ "model": "og_plus", "palette": "gray-4" }))
        .await
        .assert_ok()
        .assert_json_path_where("image", |image: String| image.starts_with("data:image/png;base64,"));

    processes.assert_ran_where(|process| process.command().contains("trmnl-liquid-cli"));

    Ok(())
}

#[laravel::test]
async fn previews_render_html_without_rasterizing(app: Application) -> laravel::Result<()> {
    let _processes = process::fake().with("*trmnl-liquid-cli*", |invocation: &process::Invocation| {
        let markup = String::from_utf8_lossy(invocation.input().unwrap_or_default()).into_owned();
        process::result().output(markup.replace("{{ greeting }}", "Hello"))
    });
    let screen = Screen::factory().create().await?;

    app.post(format!("/screens/{}/preview", screen.id))
        .json(json!({ "model": "og_plus", "format": "html" }))
        .await
        .assert_ok()
        .assert_json_path_where("html", |html: String| {
            html.contains("<span class=\"title\">Hello</span>")
        })
        .assert_json_missing_path("image");

    Ok(())
}

#[laravel::test]
async fn previews_fetch_recipe_data_that_was_never_fetched(app: Application) -> laravel::Result<()> {
    let _processes = process::fake().with("*trmnl-liquid-cli*", "<p>Rendered</p>");
    let http = client::fake().with("example.com/*", json!({ "temperature": 21 }));
    let screen = Screen::factory()
        .polling("https://example.com/weather")
        .create()
        .await?;

    app.post(format!("/screens/{}/preview", screen.id))
        .json(json!({ "model": "og_plus", "format": "html" }))
        .await
        .assert_ok();

    http.assert_sent_count(1);
    let screen = Screen::find_or_fail(screen.id).await?;
    assert_eq!(screen.data_payload, Some(json!({ "temperature": 21 })));

    Ok(())
}

#[laravel::test]
async fn show_offers_the_devices_to_add_the_screen_to(app: Application) -> laravel::Result<()> {
    let screen = Screen::factory().create().await?;
    let device = Device::factory().approved().create().await?;
    Device::factory().create().await?;

    app.get(format!("/screens/{}", screen.id))
        .await
        .assert_ok()
        .assert_inertia()
        .component("Screens/Show")
        .has_count("devices", 1)
        .equals("devices.0.id", device.id)
        .missing("devices.0.api_key")
        .has_count("available_screens", 1);

    Ok(())
}

#[laravel::test]
async fn previews_report_liquid_errors(app: Application) -> laravel::Result<()> {
    let _processes = process::fake().with(
        "*trmnl-liquid-cli*",
        process::result().error_output("Liquid syntax error").exit_code(1),
    );
    let screen = Screen::factory().create().await?;

    app.post(format!("/screens/{}/preview", screen.id))
        .json(json!({ "model": "og_plus" }))
        .await
        .assert_invalid(&["markup"]);

    Ok(())
}

#[laravel::test]
async fn previews_reject_unknown_models_and_palettes(app: Application) -> laravel::Result<()> {
    let screen = Screen::factory().create().await?;

    app.post(format!("/screens/{}/preview", screen.id))
        .json(json!({ "model": "nope" }))
        .await
        .assert_invalid(&["model"]);

    app.post(format!("/screens/{}/preview", screen.id))
        .json(json!({ "model": "waveshare_7_5_bw", "palette": "gray-16" }))
        .await
        .assert_invalid(&["palette"]);

    Ok(())
}

#[laravel::test]
async fn show_includes_the_transform_and_its_last_error(app: Application) -> laravel::Result<()> {
    let screen = Screen::factory()
        .transform(TransformLanguage::Node, "function transform(input) { return input; }")
        .state(|screen, _| screen.transform_error("Transform runner returned HTTP 500"))
        .create()
        .await?;

    app.get(format!("/screens/{}", screen.id))
        .await
        .assert_ok()
        .assert_inertia()
        .equals("transforms_enabled", true)
        .equals("screen.transform_language", "node")
        .equals("screen.transform_error", "Transform runner returned HTTP 500");

    Ok(())
}

#[laravel::test]
async fn screens_can_be_duplicated_under_a_new_name(app: Application) -> laravel::Result<()> {
    let screen = Screen::factory().create().await?;
    let device = Device::factory().approved().create().await?;
    screens::add_item(&device, MashupLayout::Full, &[(screen.id, None)]).await?;

    let response = app
        .post(format!("/screens/{}/duplicates", screen.id))
        .json(json!({ "name": "My copy" }))
        .await;

    let copy = Screen::first_where(Screen::name.eq("My copy")).await?.unwrap();
    response.assert_redirect_to(format!("/screens/{}", copy.id));
    assert_ne!(copy.id, screen.id);
    assert_ne!(copy.trmnlp_id, screen.trmnlp_id);
    assert_eq!(copy.render_markup, screen.render_markup);
    assert_eq!(copy.static_data, screen.static_data);
    assert_eq!(
        PlaylistItemSlot::query()
            .filter(PlaylistItemSlot::screen_id.eq(copy.id))
            .count()
            .await?,
        0
    );

    Ok(())
}

#[laravel::test]
async fn a_duplicate_needs_a_name(app: Application) -> laravel::Result<()> {
    let screen = Screen::factory().create().await?;

    app.post(format!("/screens/{}/duplicates", screen.id))
        .json(json!({ "name": "" }))
        .await
        .assert_invalid(&["name"]);
    assert_eq!(Screen::query().count().await?, 1);

    Ok(())
}

/// A 1×1 transparent PNG.
const PNG: &[u8] = &[
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52, 0x00, 0x00, 0x00,
    0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1f, 0x15, 0xc4, 0x89, 0x00, 0x00, 0x00, 0x0d, 0x49,
    0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0x00, 0x01, 0x00, 0x00, 0x05, 0x00, 0x01, 0x0d, 0x0a, 0x2d, 0xb4, 0x00, 0x00,
    0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
];

#[laravel::test]
async fn uploading_an_icon_stores_it_on_the_public_disk(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let screen = Screen::factory().create().await?;

    app.post(format!("/screens/{}/icon", screen.id))
        .attach("icon", Attachment::from_data(PNG.to_vec(), "icon.png"))
        .await
        .assert_redirect();

    let icon_url = Screen::find_or_fail(screen.id).await?.icon_url.unwrap();
    let path = icon_url.split_once("/storage/").unwrap().1;
    assert!(path.starts_with("screens/icons/") && path.ends_with(".png"));
    disk.assert_contents(path, PNG).await;

    Ok(())
}

#[laravel::test]
async fn uploading_an_icon_replaces_the_existing_one(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;
    let mut screen = Screen::factory().create().await?;
    update!(screen {
        icon_url: Some("https://example.com/old.png".to_owned())
    })
    .await?;

    app.post(format!("/screens/{}/icon", screen.id))
        .attach("icon", Attachment::from_data(PNG.to_vec(), "icon.png"))
        .await
        .assert_redirect();

    let icon_url = Screen::find_or_fail(screen.id).await?.icon_url.unwrap();
    assert!(icon_url.contains("/storage/screens/icons/"));

    Ok(())
}

#[laravel::test]
async fn an_svg_icon_with_only_drawing_markup_is_stored(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let screen = Screen::factory().create().await?;
    let svg = br##"<?xml version="1.0"?>
<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" viewBox="0 0 24 24">
  <defs><linearGradient id="g"><stop offset="0" stop-color="#000"/></linearGradient></defs>
  <style>.a { fill: url(#g); }</style>
  <path class="a" d="M0 0h24v24H0z"/>
  <use xlink:href="#g"/>
</svg>"##;

    app.post(format!("/screens/{}/icon", screen.id))
        .attach("icon", Attachment::from_data(svg.to_vec(), "logo.svg"))
        .await
        .assert_redirect();

    let icon_url = Screen::find_or_fail(screen.id).await?.icon_url.unwrap();
    let path = icon_url.split_once("/storage/").unwrap().1;
    assert!(path.starts_with("screens/icons/") && path.ends_with(".svg"));
    disk.assert_contents(path, svg).await;

    Ok(())
}

#[laravel::test]
async fn an_svg_icon_that_could_run_code_or_load_files_is_rejected(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;
    let screen = Screen::factory().create().await?;
    let unsafe_svgs = [
        r#"<svg xmlns="http://www.w3.org/2000/svg"><script>alert(1)</script></svg>"#,
        r#"<svg xmlns="http://www.w3.org/2000/svg" onload="alert(1)"/>"#,
        r#"<svg xmlns="http://www.w3.org/2000/svg"><a href="javascript:alert(1)"><path d="M0 0"/></a></svg>"#,
        r#"<svg xmlns="http://www.w3.org/2000/svg"><foreignObject><div xmlns="http://www.w3.org/1999/xhtml"/></foreignObject></svg>"#,
        r#"<svg xmlns="http://www.w3.org/2000/svg"><use href="https://example.com/x.svg#a"/></svg>"#,
        r#"<svg xmlns="http://www.w3.org/2000/svg"><style>@import url(https://example.com/a.css);</style></svg>"#,
        r#"<svg xmlns="http://www.w3.org/2000/svg"><path style="fill: url( 'https://example.com/a' )"/></svg>"#,
        r#"<!DOCTYPE svg [<!ENTITY x "y">]><svg xmlns="http://www.w3.org/2000/svg">&x;</svg>"#,
        r#"<svg>no namespace</svg>"#,
        "just some text",
    ];

    for svg in unsafe_svgs {
        app.post(format!("/screens/{}/icon", screen.id))
            .attach("icon", Attachment::from_data(svg.as_bytes().to_vec(), "icon.svg"))
            .await
            .assert_invalid(&["icon"]);
    }
    assert!(Screen::find_or_fail(screen.id).await?.icon_url.is_none());

    Ok(())
}
