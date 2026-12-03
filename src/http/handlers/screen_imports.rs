use laravel::inertia::Inertia;
use laravel::prelude::*;

use crate::actions::{recipe_catalog, screens};
use crate::http::handlers::screens::{ForDevice, toast};
use crate::models::{Device, MashupLayout};

#[laravel::input]
#[validate(anyone)]
pub struct ImportInput {
    #[validate(required)]
    pub catalog_id: u64,
}

/// Installs a recipe from the TRMNL catalog, adding it to the device it was chosen for.
pub async fn store(
    inertia: Inertia,
    Query(target): Query<ForDevice>,
    Valid(input): Valid<ImportInput>,
) -> laravel::Result<Redirect> {
    let device = match target.device {
        Some(id) => Some(Device::find_or_fail(id).await?),
        None => None,
    };

    let screen = recipe_catalog::install(input.catalog_id).await?;

    if let Some(device) = device {
        screens::add_item(&device, MashupLayout::Full, &[(screen.id, None)]).await?;
    }
    toast(&inertia, &format!("{} has been installed", screen.name));

    Ok(Redirect::back())
}
