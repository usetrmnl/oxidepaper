use laravel::http::NoContent;
use laravel::model::create;
use laravel::prelude::*;
use laravel::str;
use serde_json::{Value, json};

use crate::models::Screen;

pub async fn index() -> laravel::Result<Json<Value>> {
    let screens = Screen::query().order_by(Screen::name.asc()).get().await?;
    let data: Vec<Value> = screens
        .into_iter()
        .map(|screen| json!({ "id": screen.trmnlp_id, "name": screen.name, "plugin_id": null }))
        .collect();

    Ok(Json(json!({ "data": data })))
}

/// Creates the empty screen `trmnlp push` uploads a new recipe into.
pub async fn store() -> laravel::Result<Json<Value>> {
    let screen = create!(Screen {
        name: "New TRMNLP Plugin",
        trmnlp_id: str::uuid7().to_string(),
    })
    .await?;

    Ok(Json(json!({ "data": { "id": screen.trmnlp_id } })))
}

/// Where trmnlp sends the browser after a push.
pub async fn edit(screen: Screen) -> Redirect {
    Redirect::to(format!("/screens/{}", screen.id))
}

pub async fn destroy(screen: Screen) -> laravel::Result<NoContent> {
    screen.delete().await?;

    Ok(NoContent)
}
