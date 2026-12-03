use laravel::inertia::{HttpResponse, Inertia};
use laravel::model::update;
use laravel::prelude::*;

use crate::models::{Device, PlaylistItem};

#[laravel::input]
#[validate(anyone)]
pub struct PlaylistOrder {
    #[validate(required)]
    pub playlist_item_ids: Vec<u64>,
}

pub async fn update(
    inertia: Inertia,
    device: Device,
    Valid(input): Valid<PlaylistOrder>,
) -> laravel::Result<HttpResponse> {
    for (position, id) in input.playlist_item_ids.into_iter().enumerate() {
        update!(device.playlist_items().filter(PlaylistItem::id.eq(id)) {
            position: position as i32,
        })
        .await?;
    }

    Ok(inertia.back())
}
