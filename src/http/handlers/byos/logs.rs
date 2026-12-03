use laravel::http::StatusCode;
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde_json::Value;

use super::DeviceHeaders;
use crate::models::DeviceLog;

/// Firmware sends a handful of entries at a time; the caps keep a misbehaving client from filling the database.
const MAX_ENTRIES: usize = 50;
const MAX_MESSAGE_BYTES: usize = 4096;

pub async fn store(request: Request) -> laravel::Result<StatusCode> {
    let device = DeviceHeaders::from(&request).authenticate().await?;
    let payload: Value = request.json()?;

    for entry in payload["logs"].as_array().into_iter().flatten().take(MAX_ENTRIES) {
        let message = truncate(entry.to_string());
        tracing::warn!(device_id = device.id, friendly_id = %device.friendly_id, entry = %message, "Device log");
        create!(DeviceLog {
            device_id: device.id,
            device_timestamp: written_at(entry),
            log_entry: message,
        })
        .await?;
    }

    Ok(StatusCode::NO_CONTENT)
}

/// Firmware stamps each entry in unix seconds, as `created_at` or `creation_timestamp` depending on its version.
/// Entries without a usable stamp count as written now.
fn written_at(entry: &Value) -> Timestamp {
    entry["created_at"]
        .as_i64()
        .or_else(|| entry["creation_timestamp"].as_i64())
        .filter(|seconds| *seconds > 0)
        .and_then(|seconds| Timestamp::from_second(seconds).ok())
        .unwrap_or_else(|| laravel::now().timestamp())
}

fn truncate(mut message: String) -> String {
    let mut end = message.len().min(MAX_MESSAGE_BYTES);
    while !message.is_char_boundary(end) {
        end -= 1;
    }
    message.truncate(end);

    message
}
