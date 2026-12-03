use laravel::http::client;
use laravel::process;
use laravel::testing::prelude::*;

use app::actions::recipes;
use app::models::{Screen, TransformLanguage};

const CODE: &str = "function transform(input) { return { celsius: input.temperature }; }";

#[laravel::test]
async fn polled_data_is_transformed_by_the_runner(_app: Application) -> laravel::Result<()> {
    let http = client::fake().with("example.com/*", json!({ "temperature": 21 })).with(
        "transform.test/run",
        json!({ "logs": "", "output": { "celsius": 21, "trmnl": {} } }),
    );
    let mut screen = Screen::factory()
        .polling("https://example.com/weather")
        .transform(TransformLanguage::Node, CODE)
        .create()
        .await?;

    recipes::fetch(&mut screen).await?;

    assert_eq!(screen.data_payload, Some(json!({ "celsius": 21 })));
    assert_eq!(screen.transform_error, None);
    http.assert_sent(|request| {
        let body = request.data();
        request.url() == "http://transform.test/run"
            && body["language"] == "node"
            && body["code"] == CODE
            && body["input"]["temperature"] == 21
            && body["input"]["trmnl"]["plugin_settings"]["instance_name"] == screen.name.as_str()
            && body["input"]["trmnl"].get("system").is_none()
    });

    Ok(())
}

#[laravel::test]
async fn a_failed_transform_keeps_the_polled_data_and_records_the_error(_app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("example.com/*", json!({ "temperature": 21 })).with(
        "transform.test/run",
        client::response()
            .status(500)
            .body(json!({ "error": "ReferenceError: boom", "logs": "" }).to_string()),
    );
    let mut screen = Screen::factory()
        .polling("https://example.com/weather")
        .transform(TransformLanguage::Node, CODE)
        .create()
        .await?;

    recipes::fetch(&mut screen).await?;

    assert_eq!(screen.data_payload, Some(json!({ "temperature": 21 })));
    assert_eq!(screen.error, None);
    let error = screen.transform_error.as_deref().unwrap_or_default();
    assert!(
        error.contains("HTTP 500") && error.contains("ReferenceError: boom"),
        "{error}"
    );

    Ok(())
}

#[laravel::test]
async fn a_successful_transform_clears_the_last_error(_app: Application) -> laravel::Result<()> {
    let _http = client::fake()
        .with("example.com/*", json!({ "temperature": 21 }))
        .with("transform.test/run", json!({ "output": { "celsius": 21 } }));
    let mut screen = Screen::factory()
        .polling("https://example.com/weather")
        .transform(TransformLanguage::Node, CODE)
        .state(|screen, _| screen.transform_error("boom"))
        .create()
        .await?;

    recipes::fetch(&mut screen).await?;

    assert_eq!(screen.transform_error, None);

    Ok(())
}

#[laravel::test]
async fn a_transform_must_return_an_object_or_array(_app: Application) -> laravel::Result<()> {
    let _http = client::fake()
        .with("example.com/*", json!({ "temperature": 21 }))
        .with("transform.test/run", json!({ "output": "nope" }));
    let mut screen = Screen::factory()
        .polling("https://example.com/weather")
        .transform(TransformLanguage::Node, CODE)
        .create()
        .await?;

    recipes::fetch(&mut screen).await?;

    assert_eq!(screen.data_payload, Some(json!({ "temperature": 21 })));
    assert!(screen.transform_error.is_some());

    Ok(())
}

#[laravel::test]
async fn static_recipes_generate_their_data_with_the_transform(app: Application) -> laravel::Result<()> {
    let http = client::fake().with("transform.test/run", json!({ "output": { "quote": "Hi" } }));
    let mut screen = Screen::factory()
        .transform(
            TransformLanguage::Python,
            "def transform(input): return {'quote': 'Hi'}",
        )
        .create()
        .await?;
    assert!(screen.is_due());

    recipes::refresh_if_due(&mut screen).await?;

    screen = Screen::find_or_fail(screen.id).await?;
    assert_eq!(screen.data_payload, Some(json!({ "quote": "Hi" })));
    assert!(!screen.is_due());
    assert_eq!(recipes::context(&screen, None)["quote"], "Hi");
    http.assert_sent(|request| request.data()["language"] == "python" && request.data()["input"]["trmnl"].is_object());

    app.travel(screen.data_stale_minutes.minutes());
    assert!(screen.is_due());

    Ok(())
}

#[laravel::test]
async fn a_failed_static_transform_keeps_the_last_output(_app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("transform.test/run", 500);
    let mut screen = Screen::factory()
        .transform(TransformLanguage::Node, CODE)
        .state(|screen, _| screen.data_payload(json!({ "quote": "Old" })))
        .create()
        .await?;

    recipes::fetch(&mut screen).await?;

    assert_eq!(screen.data_payload, Some(json!({ "quote": "Old" })));
    assert!(screen.transform_error.is_some());
    assert!(screen.data_payload_updated_at.is_some());

    Ok(())
}

#[laravel::test]
async fn polling_recipes_without_urls_run_their_transform_alone(_app: Application) -> laravel::Result<()> {
    let _processes = process::fake().with("*trmnl-liquid-cli*", "");
    let http = client::fake().with("transform.test/run", json!({ "output": { "holidays": [] } }));
    let mut screen = Screen::factory()
        .polling("{% if country %}https://example.com/{{ country }}{% endif %}")
        .transform(TransformLanguage::Node, CODE)
        .create()
        .await?;

    recipes::fetch(&mut screen).await?;

    assert_eq!(screen.data_payload, Some(json!({ "holidays": [] })));
    assert_eq!(screen.error, None);
    assert_eq!(screen.transform_error, None);
    http.assert_sent_count(1);
    http.assert_sent(|request| request.url() == "http://transform.test/run");

    Ok(())
}

#[laravel::test]
async fn polling_recipes_without_urls_or_transform_render_with_empty_data(_app: Application) -> laravel::Result<()> {
    let http = client::fake();
    let mut screen = Screen::factory().polling("").create().await?;

    recipes::fetch(&mut screen).await?;

    assert_eq!(screen.data_payload, Some(json!({})));
    assert_eq!(screen.error, None);
    assert!(screen.data_payload_updated_at.is_some());
    http.assert_nothing_sent();

    Ok(())
}
