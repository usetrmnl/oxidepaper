use laravel::inertia::{self, HttpResponse, Inertia, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::tz::TimeZone;
use laravel::validation::{Sometimes, invalid};

use crate::models::{Device, SpecialFunction, TemperatureProfile, model_options, palette_options};

/// Every field is optional, because the settings page saves each change on its own.
#[laravel::input(fills = Device)]
#[validate(anyone)]
pub struct DeviceSettings {
    #[validate(max_length(255))]
    pub name: Sometimes<Option<String>>,
    #[validate(required)]
    pub model: Sometimes<String>,
    pub palette: Sometimes<Option<String>>,
    #[validate(required, between(60, 86_400))]
    pub default_refresh_interval: Sometimes<i32>,
    pub special_function: Sometimes<SpecialFunction>,
    pub temperature_profile: Sometimes<TemperatureProfile>,
    pub maximum_compatibility: Sometimes<bool>,
    #[validate(required)]
    pub timezone: Sometimes<String>,
}

pub async fn edit(device: Device) -> laravel::Result<Page> {
    Ok(inertia::render(
        "Devices/Settings",
        props! {
            models => model_options(),
            palettes => palette_options(),
            device_model => device.epaper_model().resolved_name(),
            device_palette => device.palette_id(),
            device,
        },
    ))
}

pub async fn update(
    inertia: Inertia,
    mut device: Device,
    Valid(mut input): Valid<DeviceSettings>,
) -> laravel::Result<HttpResponse> {
    if let Some(timezone) = input.timezone.present()
        && TimeZone::get(timezone).is_err()
    {
        invalid!(timezone => "Choose a valid timezone.");
    }

    let model_name = match input.model.present() {
        Some(name) => name.clone(),
        None => device.epaper_model().resolved_name().to_owned(),
    };
    let Some(model) = model_options().into_iter().find(|model| model.name == model_name) else {
        invalid!(model => "Choose one of the listed device models.");
    };

    let palette = match &input.palette {
        Sometimes::Present(palette) => palette.clone(),
        Sometimes::Missing => device.palette.clone(),
    };
    match &palette {
        Some(palette) if !model.palette_ids.contains(palette) => {
            if input.palette.is_missing() {
                input.palette = Sometimes::Present(None);
            } else {
                invalid!(palette => "This palette isn't available for the selected model.");
            }
        }
        _ => {}
    }

    let display_changed = input.model.present().is_some_and(|name| *name != device.model)
        || input
            .palette
            .present()
            .is_some_and(|palette| *palette != device.palette);

    update!(device { ..input }).await?;

    if display_changed {
        update!(device {
            width: model.width,
            height: model.height,
            current_screen_image: None::<String>,
        })
        .await?;
    }

    Ok(inertia.back())
}
