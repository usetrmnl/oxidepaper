use laravel::http::client;
use laravel::storage;
use laravel::testing::prelude::*;

use app::models::{Device, RecipeStrategy, Screen};
use app::testing::{recipe_archive, recipe_archive_with};

const SETTINGS: &str = r#"
name: Look Up Tonight
strategy: polling
refresh_interval: 60
polling_url: https://example.com/sky?at={{ lat_lon }}
no_screen_padding: "yes"
custom_fields:
  - keyname: author_bio
    field_type: author_bio
    description: What to look up at tonight.
    learn_more_url: https://example.com/night-sky
  - keyname: lat_lon
    field_type: lat_lon
    name: Location
    default: 51.5,-0.12
"#;

fn listing() -> serde_json::Value {
    json!({
        "id": 577591,
        "name": "Look Up Tonight",
        "icon_url": "https://example.com/icon.svg",
        "screenshot_url": "https://example.com/screenshot.png",
        "recipe_url": "https://trmnl.com/recipes/look-up-tonight-577591",
        "author_bio": { "description": "What to look up at tonight.", "category": "nature, Discovery" },
        "stats": { "installs": 16, "forks": 3 },
    })
}

#[laravel::test]
async fn the_catalog_lists_trmnl_recipes(app: Application) {
    let http = client::fake().with(
        "trmnl.com/recipes.json*",
        json!({ "data": [listing()], "next_page_url": "/recipes.json?page=2" }),
    );

    app.get("/recipe-catalog?search=sky")
        .json(json!({}))
        .await
        .assert_ok()
        .assert_json_path("recipes.0.id", 577591)
        .assert_json_path("recipes.0.installs", 16)
        .assert_json_path("recipes.0.forks", 3)
        .assert_json_path("recipes.0.categories", json!(["nature", "discovery"]))
        .assert_json_path("next_page", 2);

    http.assert_sent(|request| request.url().contains("search=sky") && request.url().contains("sort-by=popularity"));
}

#[laravel::test]
async fn the_catalog_can_be_sorted(app: Application) {
    let http = client::fake().with("trmnl.com/recipes.json*", json!({ "data": [], "next_page_url": null }));

    app.get("/recipe-catalog?sort=newest").json(json!({})).await.assert_ok();

    http.assert_sent(|request| request.url().contains("sort-by=newest"));
}

#[laravel::test]
async fn recipes_can_be_installed_from_the_catalog_onto_a_device(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let _http = client::fake()
        .with("example.com/icon.svg", client::response().body("<svg/>"))
        .with(
            "trmnl.com/api/plugin_settings/577591/archive",
            client::response().body(recipe_archive(SETTINGS, "<p>{{ lat_lon }}</p>")),
        )
        .with("trmnl.com/recipes/577591.json", json!({ "data": listing() }));
    let device = Device::factory().approved().create().await?;

    let response = app
        .post(format!("/screens/imports?device={}", device.id))
        .json(json!({ "catalog_id": 577591 }))
        .await;

    let screen = Screen::first_where(Screen::catalog_id.eq(577591u64)).await?.unwrap();
    response.assert_redirect();

    assert_eq!(screen.name, "Look Up Tonight");
    assert_eq!(screen.data_strategy, RecipeStrategy::Polling);
    assert_eq!(screen.data_stale_minutes, 60);
    assert!(screen.no_bleed);
    assert_eq!(screen.render_markup.as_deref(), Some("<p>{{ lat_lon }}</p>"));
    assert_eq!(screen.configuration, json!({ "lat_lon": "51.5,-0.12" }));
    assert_eq!(screen.description.as_deref(), Some("What to look up at tonight."));
    assert_eq!(screen.learn_more_url.as_deref(), Some("https://example.com/night-sky"));
    disk.assert_contents("catalog/recipes/icons/577591.svg", "<svg/>").await;
    assert_eq!(
        screen.icon_url,
        Some(disk.url("catalog/recipes/icons/577591.svg").await?)
    );
    assert_eq!(device.playlist_items().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn an_icon_url_without_an_extension_is_stored_by_its_content_type(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let mut recipe = listing();
    recipe["icon_url"] = json!("https://example.com/icons/6z1a0wvv");
    let _http = client::fake()
        .with(
            "example.com/icons/6z1a0wvv",
            client::response()
                .header("content-type", "image/svg+xml")
                .body("<svg/>"),
        )
        .with(
            "trmnl.com/api/plugin_settings/577591/archive",
            client::response().body(recipe_archive(SETTINGS, "<p>Hi</p>")),
        )
        .with("trmnl.com/recipes/577591.json", json!({ "data": recipe }));

    app.post("/screens/imports")
        .json(json!({ "catalog_id": 577591 }))
        .await
        .assert_redirect();

    let screen = Screen::first_where(Screen::catalog_id.eq(577591u64)).await?.unwrap();
    disk.assert_contents("catalog/recipes/icons/577591.svg", "<svg/>").await;
    assert_eq!(
        screen.icon_url,
        Some(disk.url("catalog/recipes/icons/577591.svg").await?)
    );

    Ok(())
}

#[laravel::test]
async fn an_icon_that_cannot_be_downloaded_keeps_its_remote_url(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let _http = client::fake()
        .with("example.com/icon.svg", 404)
        .with(
            "trmnl.com/api/plugin_settings/577591/archive",
            client::response().body(recipe_archive(SETTINGS, "<p>Hi</p>")),
        )
        .with("trmnl.com/recipes/577591.json", json!({ "data": listing() }));

    app.post("/screens/imports")
        .json(json!({ "catalog_id": 577591 }))
        .await
        .assert_redirect();

    let screen = Screen::first_where(Screen::catalog_id.eq(577591u64)).await?.unwrap();
    assert_eq!(screen.icon_url.as_deref(), Some("https://example.com/icon.svg"));
    disk.assert_missing("catalog/recipes/icons/577591.svg").await;

    Ok(())
}

#[laravel::test]
async fn installing_the_same_recipe_twice_creates_two_screens(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;
    let _http = client::fake()
        .with("example.com/icon.svg", client::response().body("<svg/>"))
        .with(
            "trmnl.com/api/plugin_settings/*/archive",
            client::response().body(recipe_archive(SETTINGS, "<p>Hi</p>")),
        )
        .with("trmnl.com/recipes/*.json", json!({ "data": listing() }));

    for _ in 0..2 {
        app.post("/screens/imports")
            .json(json!({ "catalog_id": 577591 }))
            .await
            .assert_redirect();
    }

    assert_eq!(Screen::query().count().await?, 2);
    let screens = Screen::query().order_by(Screen::id.asc()).get().await?;
    assert_eq!(screens[0].trmnlp_id, "577591");
    assert_ne!(screens[1].trmnlp_id, "577591");

    Ok(())
}

#[laravel::test]
async fn a_recipe_can_be_read_before_it_is_installed(app: Application) {
    let _http = client::fake().with(
        "trmnl.com/api/plugin_settings/577591/archive",
        client::response().body(recipe_archive(SETTINGS, "<p>{{ lat_lon }}</p>")),
    );

    app.get("/recipe-catalog/577591")
        .json(json!({}))
        .await
        .assert_ok()
        .assert_json_path("name", "Look Up Tonight")
        .assert_json_path("strategy", "polling")
        .assert_json_path("issues", json!([]))
        .assert_json_path("files.0.name", "settings.yml")
        .assert_json_path("files.0.language", "yaml")
        .assert_json_path("files.1.name", "full.liquid")
        .assert_json_path("files.1.code", "<p>{{ lat_lon }}</p>");

    assert_eq!(Screen::query().count().await.unwrap(), 0);
}

#[laravel::test]
async fn recipes_whose_data_oxidepaper_cannot_get_are_flagged(app: Application) {
    for strategy in ["webhook", "plugin_merge", "async_polling"] {
        let _http = client::fake().with(
            "trmnl.com/api/plugin_settings/*/archive",
            client::response().body(recipe_archive(
                &format!("name: Pushed\nstrategy: {strategy}\n"),
                "<p>Hi</p>",
            )),
        );

        app.get("/recipe-catalog/1")
            .json(json!({}))
            .await
            .assert_ok()
            .assert_json_path("strategy", strategy)
            .assert_json_count_at("issues", 1);
    }
}

#[laravel::test]
async fn an_unreadable_archive_explains_why(app: Application) {
    let _http = client::fake().with(
        "trmnl.com/api/plugin_settings/1/archive",
        client::response().body("not a zip"),
    );

    app.get("/recipe-catalog/1")
        .json(json!({}))
        .await
        .assert_status(422)
        .assert_json_path("message", "The file is not a ZIP archive.");
}

#[laravel::test]
async fn async_polling_recipes_keep_their_strategy(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;
    let _http = client::fake()
        .with(
            "trmnl.com/api/plugin_settings/*/archive",
            client::response().body(recipe_archive(
                "name: Slow\nstrategy: async_polling\npolling_url: https://example.com/?cb={{ callback_url }}\n",
                "<p>Hi</p>",
            )),
        )
        .with("trmnl.com/recipes/*.json", json!({ "data": null }));

    app.post("/screens/imports")
        .json(json!({ "catalog_id": 1 }))
        .await
        .assert_redirect();

    let screen = Screen::query().first().await?.unwrap();
    assert_eq!(screen.data_strategy, RecipeStrategy::AsyncPolling);

    Ok(())
}

fn app_without_transforms() -> Application {
    app::testing::configure().with_env("TRANSFORM_RUNNER_URL", "").create()
}

#[laravel::test(app = app_without_transforms)]
async fn a_transform_without_a_runner_is_flagged(app: Application) {
    let _http = client::fake().with(
        "trmnl.com/api/plugin_settings/1/archive",
        client::response().body(recipe_archive_with(&[
            ("settings.yml", "name: Shaped\nstrategy: polling\n"),
            ("full.liquid", "<p>Hi</p>"),
            ("transform.py", "print(data)"),
        ])),
    );

    app.get("/recipe-catalog/1")
        .json(json!({}))
        .await
        .assert_ok()
        .assert_json_count_at("issues", 1)
        .assert_json_path("files.2.name", "transform.py")
        .assert_json_path("files.2.language", "python");
}
