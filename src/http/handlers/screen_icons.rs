use laravel::http::UploadedFile;
use laravel::inertia::Inertia;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;
use laravel::{storage, str};

use crate::actions::icons;
use crate::http::handlers::screens::toast;
use crate::models::Screen;

#[laravel::input]
#[validate(anyone)]
pub struct IconUpload {
    #[validate(required, max_kilobytes(1024))]
    pub icon: UploadedFile,
}

/// Sets or replaces the screen's icon. The previous file stays, because duplicated screens share their icon URL.
pub async fn store(
    inertia: Inertia,
    mut screen: Screen,
    Valid(upload): Valid<IconUpload>,
) -> laravel::Result<Redirect> {
    let pending = match upload.icon.content_type() {
        Some("image/png" | "image/jpeg" | "image/webp") => upload.icon.store("screens/icons"),
        None | Some("text/xml") if icons::is_safe_svg(&upload.icon.bytes().await?) => {
            upload.icon.store_as("screens/icons", format!("{}.svg", str::uuid7()))
        }
        _ => {
            invalid!(icon => "The icon must be a PNG, JPEG, WebP or SVG image, and an SVG may only contain drawing markup.")
        }
    };
    let path = pending.disk("public").await?;
    let url = storage::disk("public")?.url(&path).await?;

    update!(screen { icon_url: Some(url) }).await?;
    toast(&inertia, "Icon updated");

    Ok(Redirect::back())
}
