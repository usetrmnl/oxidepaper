use laravel::inertia::{HttpResponse, Inertia};
use laravel::model::update;
use serde_json::json;

use crate::models::Device;

pub async fn store(inertia: Inertia, mut device: Device) -> laravel::Result<HttpResponse> {
    update!(device {
        approved_at: laravel::now()
    })
    .await?;

    Ok(inertia
        .flash("flux:toast", json!({ "text": "Device approved", "variant": "success" }))
        .back())
}
