use epaper_pipeline::Model;
use laravel::http::client;
use laravel::model::update;
use laravel::prelude::*;
use laravel::process::Process;
use laravel::str;
use serde::Serialize;
use serde_json::{Map, Value, json};

use crate::actions::{polling_responses, transforms};
use crate::config::services::Trmnl;
use crate::models::{
    Device, GridCell, MashupLayout, PlaylistItem, PollingVerb, RecipeStrategy, Screen, ViewSize, framework_classes,
};

const DEFAULT_FRAMEWORK_VERSION: &str = "3.4.0";

/// Renders the recipe's full layout into a complete TRMNL page for the model and palette.
pub async fn render_html(
    screen: &Screen,
    model: Model,
    palette: Option<&str>,
    device: Option<&Device>,
) -> laravel::Result<String> {
    let views = vec![render_view(screen, ViewSize::Full, None, device).await?];

    page(MashupLayout::Full, views, screen, model, palette)
}

/// Renders a playlist item's screens into one page, each in its slot of the item's mashup layout.
pub async fn render_item_html(
    item: &PlaylistItem,
    model: Model,
    palette: Option<&str>,
    device: Option<&Device>,
) -> laravel::Result<String> {
    let Some(first) = item.slots.first() else {
        return Err(laravel::Error::msg("The playlist item has no screens."));
    };

    let mut views = Vec::with_capacity(item.slots.len());
    if item.layout == MashupLayout::Grid {
        for slot in item.slots.iter() {
            let size = item.layout.view_size(slot.position as usize, slot.cell);
            views.push(render_view(&slot.screen, size, slot.cell, device).await?);
        }
    } else {
        for (position, &size) in item.layout.sizes().iter().enumerate() {
            let view = match item.slots.iter().find(|slot| slot.position as usize == position) {
                Some(slot) => render_view(&slot.screen, size, None, device).await?,
                None => View::empty(size),
            };
            views.push(view);
        }
    }

    page(item.layout, views, &first.screen, model, palette)
}

/// One recipe rendered at the size of the view it fills.
#[derive(Serialize)]
struct View {
    size_class: &'static str,
    cell_classes: Option<String>,
    content: String,
}

impl View {
    fn empty(size: ViewSize) -> Self {
        Self {
            size_class: size.class(),
            cell_classes: None,
            content: String::new(),
        }
    }
}

async fn render_view(
    screen: &Screen,
    size: ViewSize,
    cell: Option<GridCell>,
    device: Option<&Device>,
) -> laravel::Result<View> {
    let markup = [screen.render_markup_shared.as_deref(), size.markup(screen)]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join("\n");

    let mut context = context(screen, device);
    context["size"] = size.name().into();

    Ok(View {
        size_class: size.class(),
        cell_classes: cell.map(|cell| cell.classes()),
        content: liquid(&markup, &context).await?,
    })
}

/// Wraps the views in the TRMNL page. A mashup takes its framework version and screen options from its first screen.
fn page(
    layout: MashupLayout,
    views: Vec<View>,
    screen: &Screen,
    model: Model,
    palette: Option<&str>,
) -> laravel::Result<String> {
    let mut classes = framework_classes(model, palette);
    if screen.no_bleed {
        classes.push_str(" screen--no-bleed");
    }
    if screen.dark_mode {
        classes.push_str(" screen--dark-mode");
    }

    Ok(view(
        "screens.recipe",
        data! {
            views,
            mashup_layout => (layout != MashupLayout::Full).then(|| layout.class()),
            screen_classes => classes,
            framework_version => screen.framework_version.as_deref().unwrap_or(DEFAULT_FRAMEWORK_VERSION),
        },
    )
    .render()?
    .into_string())
}

/// The polling URLs with the recipe's configuration filled in, one per line of `polling_url`.
pub async fn polling_urls(screen: &Screen) -> laravel::Result<Vec<String>> {
    let Some(polling_url) = screen.polling_url.as_deref() else {
        return Ok(Vec::new());
    };

    Ok(liquid(polling_url, &context(screen, None))
        .await?
        .lines()
        .map(str::trim)
        .filter(|url| !url.is_empty())
        .map(str::to_owned)
        .collect())
}

/// Fetches the recipe's data first if it was never fetched or its refresh interval has passed.
pub async fn refresh_if_due(screen: &mut Screen) -> laravel::Result<()> {
    if screen.is_due() {
        fetch(screen).await?;
    }

    Ok(())
}

/// Fetches the recipe's data, by polling its URLs and running its transform on the response, or for a static
/// recipe, or one whose polling URLs render empty, by running its transform alone.
///
/// A failed request keeps the last good data. A failed transform keeps the polled data untransformed, or without
/// polled data its last output, and records the error.
pub async fn fetch(screen: &mut Screen) -> laravel::Result<()> {
    let polled = if screen.runs_static_transform() {
        None
    } else {
        match poll(screen).await {
            Ok(polled) => polled,
            Err(error) => {
                return update!(screen {
                    error,
                    data_payload_updated_at: laravel::now(),
                })
                .await;
            }
        }
    };

    let Some(polled) = polled else {
        return run_transform_alone(screen).await;
    };

    let (data_payload, transform_error) = match screen.transform() {
        Some(_) => match transforms::run(screen, polled.clone()).await {
            Ok(transformed) => (transformed, None),
            Err(error) => (polled, Some(error)),
        },
        None => (polled, None),
    };

    update!(screen {
        data_payload,
        transform_error,
        error: None::<String>,
        data_payload_updated_at: laravel::now(),
    })
    .await
}

async fn run_transform_alone(screen: &mut Screen) -> laravel::Result<()> {
    let empty = Value::Object(Map::new());
    if screen.transform().is_none() {
        return update!(screen {
            data_payload: empty,
            error: None::<String>,
            data_payload_updated_at: laravel::now(),
        })
        .await;
    }

    match transforms::run(screen, empty).await {
        Ok(data_payload) => {
            update!(screen {
                data_payload,
                transform_error: None::<String>,
                error: None::<String>,
                data_payload_updated_at: laravel::now(),
            })
            .await
        }
        Err(transform_error) => {
            update!(screen {
                transform_error,
                data_payload_updated_at: laravel::now(),
            })
            .await
        }
    }
}

/// Polls the recipe's URLs, or returns `None` when they render empty.
async fn poll(screen: &Screen) -> Result<Option<Value>, String> {
    let urls = polling_urls(screen).await.map_err(|error| error.to_string())?;
    if urls.is_empty() {
        return Ok(None);
    }

    let context = context(screen, None);
    let headers = match screen.polling_headers.as_deref() {
        Some(headers) => parse_headers(&liquid(headers, &context).await.map_err(|error| error.to_string())?),
        None => Vec::new(),
    };
    let body = match screen.polling_body.as_deref().filter(|body| !body.trim().is_empty()) {
        Some(body) => Some(liquid(body, &context).await.map_err(|error| error.to_string())?),
        None => None,
    };

    let mut responses = Vec::with_capacity(urls.len());
    for url in &urls {
        let mut request = match screen.polling_verb {
            PollingVerb::Get => client::get(url),
            PollingVerb::Post => client::post(url),
        }
        .accept("application/json, */*;q=0.8")
        .headers(headers.clone());

        if let Some(body) = &body {
            request = request.body(body.clone(), "application/json");
        }

        let response = request.await.map_err(|error| error.to_string())?;
        if !response.successful() {
            return Err(format!("{url} returned {}", response.status()));
        }

        responses.push(polling_responses::data(
            response.header("content-type"),
            &response.text(),
        ));
    }

    Ok(Some(match <[Value; 1]>::try_from(responses) {
        Ok([response]) => response,
        Err(responses) => Value::Object(
            responses
                .into_iter()
                .enumerate()
                .map(|(index, response)| {
                    let response = match response {
                        Value::Array(_) => json!({ "data": response }),
                        response => response,
                    };
                    (format!("IDX_{index}"), response)
                })
                .collect(),
        ),
    }))
}

/// Parses TRMNL's polling headers, written as `name=value` pairs joined by `&` or new lines.
fn parse_headers(headers: &str) -> Vec<(String, String)> {
    headers
        .split(['&', '\n'])
        .filter_map(|pair| {
            let separator = match (pair.find(": "), pair.find('=')) {
                (Some(colon), equals) if equals.is_none_or(|equals| colon < equals) => ": ",
                _ => "=",
            };
            let (name, value) = pair.split_once(separator)?;

            (!name.trim().is_empty()).then(|| (name.trim().to_owned(), value.trim().to_owned()))
        })
        .collect()
}

/// The variables a recipe's Liquid sees: its settings, its data, and the `trmnl` object TRMNL provides.
pub fn context(screen: &Screen, device: Option<&Device>) -> Value {
    let configuration = liquid_configuration(&screen.configuration);
    let data = match screen.data_strategy {
        RecipeStrategy::Static if !screen.runs_static_transform() => screen.static_data.clone(),
        _ => screen.data_payload.clone(),
    }
    .unwrap_or(Value::Object(Map::new()));

    let mut context = configuration.clone();
    context.insert("size".into(), "full".into());
    context.insert("data".into(), data.clone());
    context.insert("config".into(), Value::Object(configuration.clone()));
    // Payload keys win over `data`, `config` and `size`, as in TRMNL: an API answering
    // `{"data": {...}}` is read as `data.…` by its recipe.
    if let Value::Object(data) = data {
        context.extend(data);
    }
    context.insert(
        "trmnl".into(),
        json!({
            "system": { "timestamp_utc": laravel::now().timestamp().as_second() },
            "user": {
                "name": "Admin",
                "locale": laravel::config().app.locale,
                "time_zone_iana": "UTC",
                "utc_offset": 0,
            },
            "device": device.map(|device| json!({
                "friendly_id": device.friendly_id,
                "width": device.width,
                "height": device.height,
                "model": device.model,
                "percent_charged": device.battery_percentage(),
                "wifi_strength": device.wifi_strength(),
                "refresh_interval_seconds": device.default_refresh_interval,
            })),
            "plugin_settings": {
                "instance_name": screen.name,
                "strategy": screen.data_strategy,
                "polling_url": screen.polling_url,
                "polling_headers": screen.polling_headers,
                "custom_fields_values": configuration,
                "refresh_interval_minutes": screen.data_stale_minutes,
                "dark_mode": if screen.dark_mode { "yes" } else { "no" },
                "no_screen_padding": if screen.no_bleed { "yes" } else { "no" },
                "data_fetched_utc": screen.data_payload_updated_at.map(|updated_at| updated_at.as_second()),
            },
        }),
    );

    Value::Object(context)
}

/// TRMNL recipes compare boolean settings with the strings "true" and "false".
fn liquid_configuration(configuration: &Value) -> Map<String, Value> {
    configuration
        .as_object()
        .into_iter()
        .flatten()
        .map(|(key, value)| match value {
            Value::Bool(value) => (key.clone(), Value::String(value.to_string())),
            value => (key.clone(), value.clone()),
        })
        .collect()
}

/// Renders Liquid with the external trmnl-liquid-cli, which implements TRMNL's filters and tags.
pub async fn liquid(markup: &str, context: &Value) -> laravel::Result<String> {
    if !markup.contains("{{") && !markup.contains("{%") {
        return Ok(markup.to_owned());
    }

    let context_file = std::env::temp_dir().join(format!("oxidepaper-liquid-{}.json", str::uuid7()));
    tokio::fs::write(&context_file, serde_json::to_vec(context)?).await?;

    let liquid_path = laravel::config().section::<Trmnl>().liquid_path.clone();
    let result = Process::new([
        liquid_path,
        "--markup-file".into(),
        "-".into(),
        "--context-file".into(),
        context_file.to_string_lossy().into_owned(),
    ])
    .input(markup.to_owned())
    .timeout(30.seconds())
    .run()
    .await;
    let _ = tokio::fs::remove_file(&context_file).await;

    let result = result?;
    if result.failed() {
        return Err(laravel::Error::msg(format!(
            "Liquid rendering failed: {}",
            result.error_output().trim()
        )));
    }

    Ok(result.output().into_owned())
}
