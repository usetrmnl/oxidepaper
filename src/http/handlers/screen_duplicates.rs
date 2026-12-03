use laravel::inertia::Inertia;
use laravel::model::create;
use laravel::prelude::*;
use laravel::str;

use crate::http::handlers::screens::toast;
use crate::models::Screen;

#[laravel::input]
#[validate(anyone)]
pub struct DuplicateInput {
    #[validate(required, max_length(255))]
    pub name: String,
}

/// Copies the screen under a new name and trmnlp id, without adding it to any device.
pub async fn store(inertia: Inertia, screen: Screen, Valid(input): Valid<DuplicateInput>) -> laravel::Result<Redirect> {
    let copy = create!(Screen {
        name: input.name,
        trmnlp_id: str::uuid7().to_string(),
        ..screen.replicate()
    })
    .await?;
    toast(&inertia, "Screen duplicated");

    Ok(Redirect::to(format!("/screens/{}", copy.id)))
}
