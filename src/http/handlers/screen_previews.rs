use std::str::FromStr;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use epaper_pipeline::Model;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::{Deserialize, Serialize};

use crate::actions::{recipes, screens};
use crate::models::{Screen, model_options};

#[laravel::input]
#[validate(anyone)]
pub struct PreviewInput {
    #[validate(required)]
    pub model: String,
    pub palette: Option<String>,
    #[serde(default)]
    pub format: PreviewFormat,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PreviewFormat {
    Html,
    #[default]
    Image,
}

#[derive(Serialize)]
pub struct Preview {
    #[serde(skip_serializing_if = "Option::is_none")]
    html: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    image: Option<String>,
}

/// Renders the recipe for a device model, as HTML or as the device's image, without storing it.
pub async fn store(mut screen: Screen, Valid(input): Valid<PreviewInput>) -> laravel::Result<Json<Preview>> {
    let Some(option) = model_options().into_iter().find(|model| model.name == input.model) else {
        invalid!(model => "Choose one of the listed device models.");
    };
    if input
        .palette
        .as_ref()
        .is_some_and(|palette| !option.palette_ids.contains(palette))
    {
        invalid!(palette => "This palette isn't available for the selected model.");
    }

    let model = Model::from_str(&option.name).map_err(|error| laravel::Error::msg(error.to_string()))?;
    recipes::refresh_if_due(&mut screen).await?;
    let html = match recipes::render_html(&screen, model, input.palette.as_deref(), None).await {
        Ok(html) => html,
        Err(error) => invalid!(markup => error.to_string()),
    };

    if let PreviewFormat::Html = input.format {
        return Ok(Json(Preview {
            html: Some(html),
            image: None,
        }));
    }

    let image = screens::rasterize(model, input.palette, html).await?;
    let mime_type = model.get_mime_type();

    Ok(Json(Preview {
        html: None,
        image: Some(format!("data:{mime_type};base64,{}", STANDARD.encode(image))),
    }))
}
