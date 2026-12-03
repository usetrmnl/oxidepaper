use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::url;
use serde::Serialize;

use super::DeviceHeaders;
use crate::actions::screens;
use crate::http::handlers::device_pairing;
use crate::models::{Device, DeviceLog, Settings, generate_api_key, generate_friendly_id, model_from_header};

#[derive(Serialize)]
pub struct SetupResponse {
    status: u16,
    api_key: String,
    friendly_id: String,
    image_url: String,
    message: String,
}

pub async fn show(request: Request) -> laravel::Result<Json<SetupResponse>> {
    let headers = DeviceHeaders::from(&request);
    let mac_address = headers.mac_address.or_abort(400)?;

    let mut device = match Device::first_where(Device::mac_address.eq(mac_address)).await? {
        Some(device) if !device_pairing::is_open().await? => return deny(device).await,
        Some(device) => device,
        None => {
            create!(Device {
                mac_address,
                api_key: generate_api_key(),
                friendly_id: generate_friendly_id(),
                model: model_from_header(headers.model).value(),
                width: headers.width,
                height: headers.height,
                last_firmware_version: headers.firmware_version,
                timezone: Settings::current().await?.timezone,
                ..
            })
            .await?
        }
    };

    let filename = match &device.current_screen_image {
        Some(filename) => filename.clone(),
        None => {
            let filename = screens::render_welcome(&device).await?;
            update!(device {
                current_screen_image: &filename
            })
            .await?;
            filename
        }
    };

    Ok(Json(SetupResponse {
        status: 200,
        image_url: screens::screen_url(&device, &filename).await?,
        message: format!(
            "Approve Device ID '{}' in the Devices tab at {}",
            device.friendly_id,
            url::to("/")
        ),
        api_key: device.api_key,
        friendly_id: device.friendly_id,
    }))
}

async fn deny(device: Device) -> laravel::Result<Json<SetupResponse>> {
    tracing::warn!(device_id = device.id, friendly_id = %device.friendly_id, "Setup request denied: 'Add Device' modal is currently not open");
    create!(DeviceLog {
        device_id: device.id,
        device_timestamp: laravel::now(),
        log_entry: "Setup request denied: open Add device to set this device up again".to_string(),
    })
    .await?;

    Err(laravel::abort(403))
}
