use laravel::inertia::Inertia;
use laravel::prelude::*;
use serde_json::json;

use crate::actions::recipes;
use crate::http::handlers::screens::toast;
use crate::models::Screen;

/// Polls the recipe's data right away instead of waiting for its refresh interval.
pub async fn store(inertia: Inertia, mut screen: Screen) -> laravel::Result<Redirect> {
    recipes::fetch(&mut screen).await?;

    if screen.error.is_some() {
        inertia.flash(
            "flux:toast",
            json!({ "text": "Fetching data failed", "variant": "danger" }),
        );
    } else {
        toast(&inertia, "Data refreshed");
    }

    Ok(Redirect::back())
}
