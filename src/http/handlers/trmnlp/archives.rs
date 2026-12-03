use laravel::http::{Download, UploadedFile};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::actions::recipe_archives::{self, Recipe};
use crate::models::Screen;

#[laravel::input]
#[validate(anyone)]
pub struct ArchiveUpload {
    #[validate(required, max_kilobytes(10240))]
    pub file: UploadedFile,
}

/// `trmnlp pull`: the screen as a recipe archive.
pub async fn show(screen: Screen) -> laravel::Result<Download> {
    Ok(Download::new(
        format!("{}.zip", screen.trmnlp_id),
        recipe_archives::to_zip(&screen)?,
    ))
}

/// `trmnlp push`: replaces the screen's recipe, creating the screen when the id is new here.
pub async fn store(
    Params(trmnlp_id): Params<String>,
    Valid(upload): Valid<ArchiveUpload>,
) -> laravel::Result<Json<Value>> {
    let recipe = match Recipe::from_zip(&upload.file.bytes().await?) {
        Ok(recipe) => recipe,
        Err(error) => invalid!(file => error),
    };

    let screen = match Screen::first_where(Screen::trmnlp_id.eq(&trmnlp_id)).await? {
        Some(mut screen) => {
            recipe_archives::replace(&mut screen, recipe).await?;
            screen
        }
        None => recipe_archives::create(recipe, trmnlp_id).await?,
    };

    Ok(Json(json!({
        "message": "Plugin settings archive processed successfully",
        "data": { "settings_yaml": recipe_archives::settings_yaml(&screen) },
    })))
}
