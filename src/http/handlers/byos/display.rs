use laravel::model::update;
use laravel::prelude::*;
use serde::Serialize;

use super::DeviceHeaders;
use crate::actions::screens::{self, Playback};
use crate::models::{SpecialFunction, TemperatureProfile};

#[derive(Serialize)]
pub struct DisplayResponse {
    status: u16,
    /// `guest_mode` answers a rewind with the previous screen.
    #[serde(skip_serializing_if = "Option::is_none")]
    action: Option<&'static str>,
    image_url: String,
    filename: String,
    refresh_rate: i32,
    reset_firmware: bool,
    update_firmware: bool,
    firmware_url: Option<String>,
    special_function: SpecialFunction,
    maximum_compatibility: bool,
    temperature_profile: TemperatureProfile,
}

pub async fn show(request: Request) -> laravel::Result<Json<DisplayResponse>> {
    let headers = DeviceHeaders::from(&request);
    let mut device = headers.authenticate().await?;

    update!(device {
        width: headers.width.or(device.width),
        height: headers.height.or(device.height),
        last_battery_voltage: headers.battery_voltage.or(device.last_battery_voltage),
        last_rssi_level: headers.rssi.or(device.last_rssi_level),
        last_firmware_version: headers
            .firmware_version
            .map(str::to_owned)
            .or(device.last_firmware_version.clone()),
        last_refreshed_at: laravel::now(),
    })
    .await?;

    let previous = if headers.rewinds() {
        screens::previous_screen(&mut device).await?
    } else {
        None
    };
    let action = previous.is_some().then_some("guest_mode");
    let playback = match previous {
        Some(item) => Playback::Showing {
            item: Box::new(item),
            ends_at: None,
        },
        None => screens::next_screen(&mut device).await?,
    };

    let mut refresh_rate = device.default_refresh_interval;
    let filename = match playback {
        Playback::Showing { mut item, ends_at } => {
            if let Some(ends_at) = ends_at {
                let remaining = ends_at.duration_since(laravel::now().timestamp()).as_secs();
                refresh_rate = refresh_rate.min(remaining.max(1) as i32);
            }
            screens::render_item(&device, &mut item).await?
        }
        Playback::Unscheduled => match &device.current_screen_image {
            Some(filename) if !filename.starts_with("welcome-") => filename.clone(),
            _ => screens::render_caught_up(&device).await?,
        },
        Playback::Empty if device.approved_at.is_none() => match &device.current_screen_image {
            Some(filename) if filename.starts_with("welcome-") => filename.clone(),
            _ => screens::render_welcome(&device).await?,
        },
        Playback::Empty => match &device.current_screen_image {
            Some(filename) if filename.starts_with("caught_up-") => filename.clone(),
            _ => screens::render_caught_up(&device).await?,
        },
    };

    if device.current_screen_image.as_deref() != Some(&filename) {
        update!(device {
            current_screen_image: &filename
        })
        .await?;
    }

    Ok(Json(DisplayResponse {
        status: 0,
        action,
        image_url: screens::screen_url(&device, &filename).await?,
        filename: screens::firmware_filename(&filename),
        refresh_rate,
        reset_firmware: false,
        update_firmware: false,
        firmware_url: None,
        special_function: device.special_function,
        maximum_compatibility: device.maximum_compatibility,
        temperature_profile: device.temperature_profile,
    }))
}
