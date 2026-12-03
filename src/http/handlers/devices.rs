use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::url;
use serde_json::{Value, json};

use crate::actions::{screens, server_url};
use crate::http::handlers::screens::toast;
use crate::models::{Device, Screen};

pub async fn index() -> laravel::Result<Page> {
    let devices = approved_devices().await?;
    let pending_devices = Device::query()
        .filter(Device::approved_at.is_null())
        .order_by(Device::created_at.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "Devices/Index",
        props! {
            devices,
            pending_devices,
            server_url => url::to("/"),
            app_url => server_url::app_url(),
            app_url_is_local => server_url::is_local(),
        },
    ))
}

pub async fn show(device: Device) -> laravel::Result<Page> {
    let playlist = screens::playlist(&device).await?;
    let up_next = screens::current_position(&device, &playlist, &device.local_now()).map(|(index, _)| index);

    let mut items = Vec::with_capacity(playlist.len());
    for item in &playlist {
        items.push(json!({
            "id": item.id,
            "layout": item.layout,
            "name": item.name(),
            "screens": item.slots.iter().map(|slot| json!({
                "id": slot.screen_id,
                "name": slot.screen.name,
                "cell": slot.cell,
            })).collect::<Vec<_>>(),
            "image_url": screens::cached_item_url(&device, item).await?,
            "duration": item.duration,
            "schedule": item.schedule,
        }));
    }

    let current_image_url = match &device.current_screen_image {
        Some(filename) => Some(screens::screen_url(&device, filename).await?),
        None => None,
    };

    Ok(inertia::render(
        "Devices/Show",
        props! {
            available_screens => available_screens().await?,
            playlist_items => items,
            up_next,
            current_image_url,
            device,
        },
    ))
}

/// The device's playlist and logs go with it; the device itself must be reset and set up again to reconnect.
pub async fn destroy(inertia: Inertia, device: Device) -> laravel::Result<Redirect> {
    device.delete().await?;
    toast(&inertia, "Device deleted");

    Ok(Redirect::to("/devices"))
}

/// Devices that may show screens, oldest first.
pub async fn approved_devices() -> laravel::Result<Vec<Device>> {
    Device::query()
        .filter(Device::approved_at.is_not_null())
        .order_by(Device::created_at.asc())
        .get()
        .await
}

/// Screens offered by the "Add Screen" and "Add to Playlist" dialogs.
pub async fn available_screens() -> laravel::Result<Vec<Value>> {
    Ok(Screen::query()
        .order_by(Screen::name.asc())
        .get()
        .await?
        .into_iter()
        .map(|screen| json!({ "id": screen.id, "name": screen.name }))
        .collect())
}
