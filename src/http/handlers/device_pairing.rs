use laravel::cache;
use laravel::inertia::{HttpResponse, Inertia};
use laravel::prelude::*;

const KEY: &str = "device-pairing";

/// The Add device modal keeps this open while it is showing; a closed tab lets it lapse quickly.
pub async fn store(inertia: Inertia) -> laravel::Result<HttpResponse> {
    cache::put(KEY, true, 2.minutes()).await?;

    Ok(inertia.back())
}

pub async fn destroy(inertia: Inertia) -> laravel::Result<HttpResponse> {
    cache::forget(KEY).await?;

    Ok(inertia.back())
}

/// Registered devices may fetch their API key again only while someone is adding a device.
pub async fn is_open() -> laravel::Result<bool> {
    cache::has(KEY).await
}
