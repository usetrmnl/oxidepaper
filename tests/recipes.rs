use laravel::http::client;
use laravel::process;
use laravel::testing::prelude::*;

use app::actions::recipes;
use app::models::{PollingVerb, Screen};

#[laravel::test]
async fn fetching_stores_the_polled_data(_app: Application) -> laravel::Result<()> {
    let http = client::fake().with("example.com/*", json!({ "temperature": 21 }));
    let mut screen = Screen::factory()
        .polling("https://example.com/weather")
        .state(|screen, _| {
            screen
                .polling_verb(PollingVerb::Post)
                .polling_headers("authorization=Bearer abc&x-units: metric")
                .polling_body("{\"city\": \"Vienna\"}")
        })
        .create()
        .await?;

    recipes::fetch(&mut screen).await?;

    assert_eq!(screen.data_payload, Some(json!({ "temperature": 21 })));
    assert!(screen.data_payload_updated_at.is_some());
    http.assert_sent(|request| {
        request.has_header("authorization", "Bearer abc")
            && request.has_header("x-units", "metric")
            && request.url() == "https://example.com/weather"
    });

    Ok(())
}

#[laravel::test]
async fn several_polling_urls_are_stored_by_index(_app: Application) -> laravel::Result<()> {
    let _http = client::fake()
        .with("example.com/a", json!({ "a": 1 }))
        .with("example.com/b", json!({ "b": 2 }));
    let mut screen = Screen::factory()
        .polling("https://example.com/a\nhttps://example.com/b")
        .create()
        .await?;

    recipes::fetch(&mut screen).await?;

    assert_eq!(
        screen.data_payload,
        Some(json!({ "IDX_0": { "a": 1 }, "IDX_1": { "b": 2 } }))
    );

    Ok(())
}

#[laravel::test]
async fn array_responses_of_several_polling_urls_are_wrapped_in_data(_app: Application) -> laravel::Result<()> {
    let _http = client::fake()
        .with("example.com/a", json!({ "a": 1 }))
        .with("example.com/b", json!([1, 2]));
    let mut screen = Screen::factory()
        .polling("https://example.com/a\nhttps://example.com/b")
        .create()
        .await?;

    recipes::fetch(&mut screen).await?;

    assert_eq!(
        screen.data_payload,
        Some(json!({ "IDX_0": { "a": 1 }, "IDX_1": { "data": [1, 2] } }))
    );

    Ok(())
}

#[laravel::test]
async fn rss_responses_become_nested_objects(_app: Application) -> laravel::Result<()> {
    let rss = r#"<?xml version="1.0"?>
<rss version="2.0" xmlns:dc="http://purl.org/dc/elements/1.1/">
  <channel>
    <title>News</title>
    <item><title><![CDATA[First & best]]></title><guid isPermaLink="false">a1</guid><dc:creator>Ann</dc:creator></item>
    <item><title>Second</title><enclosure url="https://example.com/2.jpg"/><pub-date></pub-date></item>
  </channel>
</rss>"#;
    let _http = client::fake().with(
        "example.com/*",
        client::response()
            .header("content-type", "application/rss+xml; charset=utf-8")
            .body(rss),
    );
    let mut screen = Screen::factory().polling("https://example.com/feed").create().await?;

    recipes::fetch(&mut screen).await?;

    assert_eq!(
        screen.data_payload,
        Some(json!({
            "rss": {
                "version": "2.0",
                "channel": {
                    "title": "News",
                    "item": [
                        { "title": "First & best", "guid": "a1", "creator": "Ann" },
                        { "title": "Second", "enclosure": { "url": "https://example.com/2.jpg" }, "pub_date": null },
                    ],
                },
            },
        }))
    );

    Ok(())
}

#[laravel::test]
async fn rdf_feeds_drop_element_prefixes_but_keep_attribute_prefixes(_app: Application) -> laravel::Result<()> {
    let rdf = r#"<?xml version="1.0"?>
<rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#" xmlns:dc="http://purl.org/dc/elements/1.1/">
  <channel rdf:about="https://orf.at/"><title>news.ORF.at</title></channel>
  <item rdf:about="https://orf.at/stories/1/"><title>One</title><dc:subject>Inland</dc:subject></item>
  <item rdf:about="https://orf.at/stories/2/"><title>Two</title><dc:subject>Ausland</dc:subject></item>
</rdf:RDF>"#;
    let _http = client::fake().with(
        "example.com/*",
        client::response()
            .header("content-type", "application/rdf+xml")
            .body(rdf),
    );
    let mut screen = Screen::factory()
        .polling("https://example.com/news.xml")
        .create()
        .await?;

    recipes::fetch(&mut screen).await?;

    assert_eq!(
        screen.data_payload,
        Some(json!({
            "RDF": {
                "channel": { "rdf:about": "https://orf.at/", "title": "news.ORF.at" },
                "item": [
                    { "rdf:about": "https://orf.at/stories/1/", "title": "One", "subject": "Inland" },
                    { "rdf:about": "https://orf.at/stories/2/", "title": "Two", "subject": "Ausland" },
                ],
            },
        }))
    );

    Ok(())
}

#[laravel::test]
async fn xml_type_attributes_cast_their_values(_app: Application) -> laravel::Result<()> {
    let xml = r#"<reading>
  <temp type="integer">21</temp>
  <ratio type="float">0.5</ratio>
  <raining type="boolean">false</raining>
  <note type="string"></note>
  <gone nil="true"/>
  <tags type="array"><tag>a</tag><tag>b</tag></tags>
</reading>"#;
    let _http = client::fake().with(
        "example.com/*",
        client::response().header("content-type", "text/xml").body(xml),
    );
    let mut screen = Screen::factory()
        .polling("https://example.com/reading")
        .create()
        .await?;

    recipes::fetch(&mut screen).await?;

    assert_eq!(
        screen.data_payload,
        Some(json!({
            "reading": {
                "temp": 21,
                "ratio": 0.5,
                "raining": false,
                "note": "",
                "gone": null,
                "tags": ["a", "b"],
            },
        }))
    );

    Ok(())
}

#[laravel::test]
async fn csv_responses_become_rows(_app: Application) -> laravel::Result<()> {
    let _http = client::fake().with(
        "example.com/*",
        client::response()
            .header("content-type", "text/csv")
            .body("city,temp\nVienna,\"21\"\n"),
    );
    let mut screen = Screen::factory().polling("https://example.com/csv").create().await?;

    recipes::fetch(&mut screen).await?;

    assert_eq!(
        screen.data_payload,
        Some(json!({ "data": [["city", "temp"], ["Vienna", "21"]] }))
    );

    Ok(())
}

#[laravel::test]
async fn plain_text_responses_are_kept_under_data(_app: Application) -> laravel::Result<()> {
    let _http = client::fake().with(
        "example.com/*",
        client::response()
            .header("content-type", "text/plain")
            .body("Hello there"),
    );
    let mut screen = Screen::factory().polling("https://example.com/text").create().await?;

    recipes::fetch(&mut screen).await?;

    assert_eq!(screen.data_payload, Some(json!({ "data": "Hello there" })));

    Ok(())
}

#[laravel::test]
async fn malformed_json_responses_become_empty_data(_app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("example.com/*", client::response().body("{ not json"));
    let mut screen = Screen::factory().polling("https://example.com/broken").create().await?;

    recipes::fetch(&mut screen).await?;

    assert_eq!(screen.data_payload, Some(json!({})));
    assert_eq!(screen.error, None);

    Ok(())
}

#[laravel::test]
async fn a_failed_fetch_keeps_the_last_data(_app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("example.com/*", 500);
    let mut screen = Screen::factory()
        .polling("https://example.com/weather")
        .state(|screen, _| screen.data_payload(json!({ "temperature": 20 })))
        .create()
        .await?;

    recipes::fetch(&mut screen).await?;

    assert_eq!(screen.data_payload, Some(json!({ "temperature": 20 })));
    assert!(screen.error.as_deref().is_some_and(|error| error.contains("500")));

    Ok(())
}

#[laravel::test]
async fn a_payload_with_its_own_data_key_is_what_liquid_reads_as_data(_app: Application) -> laravel::Result<()> {
    let screen = Screen::factory()
        .polling("https://example.com/monitor")
        .state(|screen, _| screen.data_payload(json!({ "data": { "monitors": [{ "title": "Stephansplatz" }] } })))
        .create()
        .await?;

    let context = recipes::context(&screen, None);

    assert_eq!(context["data"]["monitors"][0]["title"], "Stephansplatz");

    Ok(())
}

#[laravel::test]
async fn recipes_are_refreshed_only_when_their_data_is_missing_or_stale(app: Application) -> laravel::Result<()> {
    let http = client::fake().with("example.com/*", json!({}));
    let mut screen = Screen::factory().polling("https://example.com/due").create().await?;

    recipes::refresh_if_due(&mut screen).await?;
    assert!(screen.data_payload_updated_at.is_some());
    app.travel(5.minutes());
    recipes::refresh_if_due(&mut screen).await?;
    http.assert_sent_count(1);

    app.travel(screen.data_stale_minutes.minutes());
    recipes::refresh_if_due(&mut screen).await?;
    http.assert_sent_count(2);

    Ok(())
}

#[laravel::test]
async fn static_recipes_are_never_refreshed(_app: Application) -> laravel::Result<()> {
    let http = client::fake();
    let mut screen = Screen::factory().create().await?;

    recipes::refresh_if_due(&mut screen).await?;

    http.assert_nothing_sent();
    assert!(screen.data_payload_updated_at.is_none());

    Ok(())
}

#[laravel::test]
async fn rendering_gives_liquid_the_settings_and_data(_app: Application) -> laravel::Result<()> {
    let processes = process::fake().with("*trmnl-liquid-cli*", "<span>Rendered</span>");
    let screen = Screen::factory()
        .state(|screen, _| {
            screen
                .configuration(json!({ "units": "metric", "show_wind": true }))
                .dark_mode(true)
        })
        .create()
        .await?;

    let html = recipes::render_html(&screen, epaper_pipeline::Model::OG, None, None).await?;

    assert!(html.contains("<span>Rendered</span>"));
    assert!(html.contains("screen--og_png screen--md"));
    assert!(html.contains("screen--dark-mode"));
    assert!(html.contains("https://trmnl.com/css/3.4.0/plugins.css"));
    processes.assert_ran_where(|process| {
        let context_file = process.arguments().last().unwrap().to_string_lossy().into_owned();
        process.command().contains("trmnl-liquid-cli") && context_file.ends_with(".json")
    });

    let context = recipes::context(&screen, None);
    assert_eq!(context["units"], "metric");
    assert_eq!(context["show_wind"], "true");
    assert_eq!(context["greeting"], "Hello from OxidePaper");
    assert_eq!(
        context["trmnl"]["plugin_settings"]["instance_name"],
        screen.name.as_str()
    );

    Ok(())
}
