use std::io::{Cursor, Read};

use laravel::auth::PersonalAccessToken;
use laravel::http::client::Attachment;
use laravel::testing::prelude::*;

use app::models::{Screen, TransformLanguage, User};
use app::testing::{recipe_archive, recipe_archive_with};

const SETTINGS: &str = "---\nname: Hello\nstrategy: static\nno_screen_padding: 'no'\nstatic_data: '{\"greeting\": \"Hi\"}'\nrefresh_interval: 30\n";

async fn token() -> laravel::Result<String> {
    let user = User::factory().create().await?;
    let token = PersonalAccessToken::create(&user, "trmnlp").await?;

    Ok(token.plain_text().to_owned())
}

#[laravel::test]
async fn the_api_requires_a_valid_token(app: Application) -> laravel::Result<()> {
    app.get("/api/me").json(json!({})).await.assert_unauthorized();
    app.get("/api/plugin_settings")
        .token("op_wrong")
        .json(json!({}))
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn the_api_is_throttled_per_token_owner(app: Application) -> laravel::Result<()> {
    let token = token().await?;

    app.get("/api/me")
        .token(&token)
        .await
        .assert_ok()
        .assert_header("x-ratelimit-limit", "120");

    Ok(())
}

#[laravel::test]
async fn pushing_an_archive_with_an_oversized_file_fails(app: Application) -> laravel::Result<()> {
    let token = token().await?;
    let archive = recipe_archive(SETTINGS, &"x".repeat(1_000_001));

    app.post("/api/plugin_settings/my-recipe/archive")
        .token(&token)
        .header("accept", "application/json")
        .attach("file", Attachment::from_data(archive, "upload.zip"))
        .await
        .assert_invalid_messages(&[("file", "full.liquid is larger than 1 MB.")]);

    Ok(())
}

#[laravel::test]
async fn me_describes_the_token_owner(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let token = PersonalAccessToken::create(&user, "trmnlp").await?;

    app.get("/api/me")
        .token(token.plain_text())
        .await
        .assert_ok()
        .assert_json_path("data.email", user.email.as_str());

    let token = PersonalAccessToken::find(&user, token.token().id).await?.unwrap();
    assert!(token.last_used_at.is_some());

    Ok(())
}

#[laravel::test]
async fn plugin_settings_can_be_created_listed_and_deleted(app: Application) -> laravel::Result<()> {
    let token = token().await?;

    let id = app
        .post("/api/plugin_settings")
        .token(&token)
        .json(json!({ "name": "New TRMNLP Plugin", "plugin_id": 37 }))
        .await
        .assert_ok()
        .json()["data"]["id"]
        .as_str()
        .unwrap()
        .to_owned();

    app.get("/api/plugin_settings")
        .token(&token)
        .await
        .assert_ok()
        .assert_json_path("data.0.id", id.as_str());

    app.delete(format!("/api/plugin_settings/{id}"))
        .token(&token)
        .await
        .assert_no_content();

    assert_eq!(Screen::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn pushing_an_archive_replaces_the_recipe(app: Application) -> laravel::Result<()> {
    let token = token().await?;
    let screen = Screen::factory().create().await?;

    app.post(format!("/api/plugin_settings/{}/archive", screen.trmnlp_id))
        .token(&token)
        .attach(
            "file",
            Attachment::from_data(recipe_archive(SETTINGS, "<p>{{ greeting }}</p>"), "upload.zip"),
        )
        .await
        .assert_ok()
        .assert_json_path(
            "data.settings_yaml",
            SETTINGS
                .replacen("---\n", &format!("---\nid: {}\n", screen.trmnlp_id), 1)
                .as_str(),
        );

    let screen = Screen::find_or_fail(screen.id).await?;
    assert_eq!(screen.name, "Hello");
    assert_eq!(screen.data_stale_minutes, 30);
    assert_eq!(screen.static_data, Some(json!({ "greeting": "Hi" })));
    assert_eq!(screen.render_markup.as_deref(), Some("<p>{{ greeting }}</p>"));

    Ok(())
}

#[laravel::test]
async fn pushing_to_a_catalog_recipe_keeps_it_in_the_catalog(app: Application) -> laravel::Result<()> {
    let token = token().await?;
    let screen = Screen::factory()
        .state(|screen, _| screen.catalog_id(577591))
        .create()
        .await?;

    app.post(format!("/api/plugin_settings/{}/archive", screen.trmnlp_id))
        .token(&token)
        .attach(
            "file",
            Attachment::from_data(recipe_archive(SETTINGS, "<p>Edited</p>"), "upload.zip"),
        )
        .await
        .assert_ok();

    let screen = Screen::find_or_fail(screen.id).await?;
    assert_eq!(screen.render_markup.as_deref(), Some("<p>Edited</p>"));
    assert_eq!(screen.catalog_id, Some(577591));

    Ok(())
}

#[laravel::test]
async fn pushing_to_a_new_id_creates_the_screen(app: Application) -> laravel::Result<()> {
    let token = token().await?;

    app.post("/api/plugin_settings/my-recipe/archive")
        .token(&token)
        .attach(
            "file",
            Attachment::from_data(recipe_archive(SETTINGS, "<p>Hi</p>"), "upload.zip"),
        )
        .await
        .assert_ok();

    assert!(Screen::first_where(Screen::trmnlp_id.eq("my-recipe")).await?.is_some());

    Ok(())
}

#[laravel::test]
async fn pushing_something_other_than_a_recipe_fails(app: Application) -> laravel::Result<()> {
    let token = token().await?;

    app.post("/api/plugin_settings/my-recipe/archive")
        .token(&token)
        .header("accept", "application/json")
        .attach("file", Attachment::from_data(b"not a zip".to_vec(), "upload.zip"))
        .await
        .assert_invalid(&["file"]);

    Ok(())
}

#[laravel::test]
async fn pulling_returns_the_recipe_as_an_archive(app: Application) -> laravel::Result<()> {
    let token = token().await?;
    let screen = Screen::factory().create().await?;

    let response = app
        .get(format!("/api/plugin_settings/{}/archive", screen.trmnlp_id))
        .token(&token)
        .await;
    response.assert_ok();

    let mut archive = zip::ZipArchive::new(Cursor::new(response.bytes().to_vec())).unwrap();
    let mut settings = String::new();
    archive
        .by_name("settings.yml")
        .unwrap()
        .read_to_string(&mut settings)
        .unwrap();
    let mut full = String::new();
    archive
        .by_name("full.liquid")
        .unwrap()
        .read_to_string(&mut full)
        .unwrap();

    assert!(settings.contains(&format!("id: {}", screen.trmnlp_id)));
    assert!(settings.contains(&format!("name: \"{}\"", screen.name)));
    assert_eq!(Some(full), screen.render_markup);

    Ok(())
}

#[laravel::test]
async fn trmnlp_links_lead_to_the_matching_pages(app: Application) -> laravel::Result<()> {
    let screen = Screen::factory().create().await?;

    app.get("/account").await.assert_redirect_to("/settings/api-tokens");
    app.get("/playlists").await.assert_redirect_to("/devices");
    app.get(format!("/plugin_settings/{}/edit", screen.trmnlp_id))
        .await
        .assert_redirect_to(format!("/screens/{}", screen.id));

    Ok(())
}

#[laravel::test]
async fn pushing_an_archive_stores_its_transform(app: Application) -> laravel::Result<()> {
    let token = token().await?;
    let archive = recipe_archive_with(&[
        ("settings.yml", SETTINGS),
        ("full.liquid", "<p>Hi</p>"),
        ("transform.js", "function transform(input) { return input; }"),
    ]);

    app.post("/api/plugin_settings/my-recipe/archive")
        .token(&token)
        .attach("file", Attachment::from_data(archive, "upload.zip"))
        .await
        .assert_ok();

    let screen = Screen::first_where(Screen::trmnlp_id.eq("my-recipe")).await?.unwrap();
    assert_eq!(screen.transform_language, Some(TransformLanguage::Node));
    assert_eq!(
        screen.transform_code.as_deref(),
        Some("function transform(input) { return input; }")
    );

    Ok(())
}

#[laravel::test]
async fn several_transforms_need_a_serverless_language(app: Application) -> laravel::Result<()> {
    let token = token().await?;
    let files = |settings: &str| {
        recipe_archive_with(&[
            ("settings.yml", settings),
            ("full.liquid", "<p>Hi</p>"),
            ("transform.js", "js"),
            ("transform.py", "py"),
        ])
    };

    app.post("/api/plugin_settings/my-recipe/archive")
        .token(&token)
        .header("accept", "application/json")
        .attach("file", Attachment::from_data(files(SETTINGS), "upload.zip"))
        .await
        .assert_invalid_messages(&[("file", "serverless_language")]);

    let settings = format!("{SETTINGS}serverless_language: python\n");
    app.post("/api/plugin_settings/my-recipe/archive")
        .token(&token)
        .attach("file", Attachment::from_data(files(&settings), "upload.zip"))
        .await
        .assert_ok();

    let screen = Screen::first_where(Screen::trmnlp_id.eq("my-recipe")).await?.unwrap();
    assert_eq!(screen.transform_language, Some(TransformLanguage::Python));
    assert_eq!(screen.transform_code.as_deref(), Some("py"));

    Ok(())
}

#[laravel::test]
async fn pulling_includes_the_transform(app: Application) -> laravel::Result<()> {
    let token = token().await?;
    let screen = Screen::factory()
        .transform(TransformLanguage::Ruby, "def transform(input) = input")
        .create()
        .await?;

    let response = app
        .get(format!("/api/plugin_settings/{}/archive", screen.trmnlp_id))
        .token(&token)
        .await;
    response.assert_ok();

    let mut archive = zip::ZipArchive::new(Cursor::new(response.bytes().to_vec())).unwrap();
    let mut transform = String::new();
    archive
        .by_name("transform.rb")
        .unwrap()
        .read_to_string(&mut transform)
        .unwrap();
    assert_eq!(transform, "def transform(input) = input");

    Ok(())
}
