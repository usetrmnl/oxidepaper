use laravel::inertia::{self, Inertia, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use serde::Serialize;
use serde_json::{Map, Value, json};

use super::devices::{approved_devices, available_screens};
use crate::actions::{recipe_archives, recipes, transforms};
use crate::models::{Device, RecipeStrategy, Screen, Settings, model_options, palette_options};

#[laravel::input]
#[validate(anyone)]
pub struct ScreenInput {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, min_value(1), max_value(10080))]
    pub data_stale_minutes: i32,
    #[serde(default)]
    pub configuration: Map<String, Value>,
}

/// The device a new screen is created for, so it lands on that device's playlist.
#[laravel::query]
pub struct ForDevice {
    pub device: Option<u64>,
}

/// The URLs a polling recipe fetches with its current configuration, or why they can't be rendered.
#[derive(Default, Serialize)]
pub struct Polling {
    urls: Vec<String>,
    error: Option<String>,
}

pub async fn index() -> laravel::Result<Page> {
    let screens = Screen::query()
        .with_count(Screen::slots)
        .order_by(Screen::name.asc())
        .get()
        .await?;

    Ok(inertia::render("Screens/Index", props! { screens }))
}

pub async fn create(Query(target): Query<ForDevice>) -> laravel::Result<Page> {
    let device = match target.device {
        Some(id) => Device::find(id).await?,
        None => None,
    };

    Ok(inertia::render(
        "Screens/Create",
        props! { device, server_url => laravel::config().app.url.clone() },
    ))
}

pub async fn show(screen: Screen) -> laravel::Result<Page> {
    let form_fields: Vec<Value> = screen.form_fields().into_iter().cloned().collect();
    let source_files = recipe_archives::files(&screen);
    let polled = screen.clone();

    Ok(inertia::render(
        "Screens/Show",
        props! {
            screen,
            form_fields,
            source_files,
            // Rendering Liquid starts an external process, which would hold up the page...
            polling => inertia::defer(async move || polling(&polled).await),
            transforms_enabled => transforms::runner_url().is_some(),
            default_timezone => Settings::current().await?.timezone,
            models => model_options(),
            palettes => palette_options(),
            devices => approved_devices().await?,
            available_screens => available_screens().await?,
            server_url => laravel::config().app.url.clone(),
        },
    ))
}

async fn polling(screen: &Screen) -> Polling {
    if screen.data_strategy != RecipeStrategy::Polling {
        return Polling::default();
    }

    match recipes::polling_urls(screen).await {
        Ok(urls) => Polling { urls, error: None },
        Err(error) => Polling {
            urls: Vec::new(),
            error: Some(error.to_string()),
        },
    }
}

pub async fn update(
    inertia: Inertia,
    mut screen: Screen,
    Valid(input): Valid<ScreenInput>,
) -> laravel::Result<Redirect> {
    let keynames: Vec<String> = screen
        .form_fields()
        .iter()
        .filter_map(|field| field["keyname"].as_str().map(str::to_owned))
        .collect();
    let configuration: Map<String, Value> = input
        .configuration
        .into_iter()
        .filter(|(key, _)| keynames.contains(key))
        .collect();

    update!(screen {
        name: input.name,
        data_stale_minutes: input.data_stale_minutes,
        configuration: Value::Object(configuration),
    })
    .await?;
    toast(&inertia, "Screen saved");

    Ok(Redirect::back())
}

pub async fn destroy(inertia: Inertia, screen: Screen) -> laravel::Result<Redirect> {
    screen.delete().await?;
    toast(&inertia, "Screen deleted");

    Ok(Redirect::to("/screens"))
}

pub fn toast(inertia: &Inertia, text: &str) {
    inertia.flash("flux:toast", json!({ "text": text, "variant": "success" }));
}
