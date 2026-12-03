use laravel::http::client;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::recipes;
use crate::config::services::Transform;
use crate::models::Screen;

/// The longest runner error shown to the recipe owner.
const MAX_ERROR_BYTES: usize = 1024;

/// The runner's base URL, when transforms are enabled.
pub fn runner_url() -> Option<String> {
    laravel::config()
        .section::<Transform>()
        .runner_url
        .as_deref()
        .map(|url| url.trim().trim_end_matches('/'))
        .filter(|url| url.starts_with("http://") || url.starts_with("https://"))
        .map(str::to_owned)
}

/// Runs the recipe's transform on its data on the transform runner, as TRMNL's serverless transforms do: the
/// script sees the data's top-level keys plus the `trmnl` object, and its output becomes the recipe's data.
pub async fn run(screen: &Screen, data: Value) -> Result<Value, String> {
    let (language, code) = screen.transform().ok_or("The recipe has no transform.")?;
    let url = runner_url().ok_or("Transforms are not enabled (TRANSFORM_RUNNER_URL).")?;
    let Value::Object(mut input) = data else {
        return Err("A transform needs data that is a JSON object.".into());
    };
    input.insert("trmnl".into(), trmnl_context(screen));

    let app_config = laravel::config();
    let config = app_config.section::<Transform>();
    let timeout = config.timeout_seconds.max(1);
    let mut request = client::post(format!("{url}/run"))
        .accept_json()
        .json(json!({ "language": language, "code": code, "input": input, "timeout": timeout }))
        .timeout((timeout as i64 + 2).seconds());
    if let Some(token) = config.runner_token.as_deref().filter(|token| !token.is_empty()) {
        request = request.token(token);
    }

    // Transport errors may name the runner's URL or credentials, so only a summary reaches the owner.
    let response = request.await.map_err(|_| "Transform runner request failed")?;
    let body: Value = serde_json::from_str(&response.text()).unwrap_or(Value::Null);

    if !response.successful() {
        let runner_error = body["error"].as_str().map(truncate).unwrap_or_default();
        return Err(
            format!("Transform runner returned HTTP {}\n{runner_error}", response.status())
                .trim()
                .to_owned(),
        );
    }

    match body.get("output").cloned() {
        Some(Value::Object(mut output)) => {
            output.remove("trmnl");
            Ok(Value::Object(output))
        }
        Some(output @ Value::Array(_)) => Ok(output),
        _ => Err("The transform must return an object or an array.".into()),
    }
}

/// The `trmnl` object a transform sees: no device is bound while data is fetched, and the time is render-time only.
fn trmnl_context(screen: &Screen) -> Value {
    let mut context = recipes::context(screen, None);
    let mut trmnl = context["trmnl"].take();
    if let Value::Object(trmnl) = &mut trmnl {
        trmnl.remove("system");
        trmnl.remove("device");
    }

    trmnl
}

fn truncate(text: &str) -> &str {
    let mut end = text.len().min(MAX_ERROR_BYTES);
    while !text.is_char_boundary(end) {
        end -= 1;
    }

    &text[..end]
}
