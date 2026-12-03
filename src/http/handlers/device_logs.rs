use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{Device, DeviceLog};

#[laravel::query]
pub struct LogQuery {
    pub search: Option<String>,
}

pub async fn index(device: Device, Query(query): Query<LogQuery>) -> laravel::Result<Page> {
    let search = query
        .search
        .map(|search| search.trim().to_string())
        .filter(|search| !search.is_empty());
    let logs = device
        .logs()
        .filter(DeviceLog::log_entry.contains_if_some(search.clone()))
        .order_by(DeviceLog::id.desc())
        .limit(100)
        .get()
        .await?;

    Ok(inertia::render("Devices/Logs", props! { logs, device, search }))
}

pub async fn destroy(inertia: Inertia, device: Device) -> laravel::Result<Redirect> {
    device.logs().delete().await?;
    inertia.flash("flux:toast", json!({ "text": "Logs cleared", "variant": "success" }));

    Ok(Redirect::back())
}
