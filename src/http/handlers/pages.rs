use laravel::inertia::{self, Page, props};
use serde_json::json;

use crate::actions::screens;
use crate::models::Device;

pub async fn dashboard() -> laravel::Result<Page> {
    let devices = Device::query()
        .filter(Device::approved_at.is_not_null())
        .order_by(Device::created_at.asc())
        .get()
        .await?;

    let mut entries = Vec::with_capacity(devices.len());
    for device in devices {
        let image_url = match &device.current_screen_image {
            Some(filename) => Some(screens::screen_url(&device, filename).await?),
            None => None,
        };
        entries.push(json!({ "device": device, "image_url": image_url }));
    }

    Ok(inertia::render("Dashboard", props! { devices => entries }))
}
