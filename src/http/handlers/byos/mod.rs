//! Endpoints the TRMNL firmware calls.

pub mod display;
pub mod logs;
pub mod setup;

use laravel::prelude::*;

use crate::models::Device;

/// The headers the firmware sends on every request.
struct DeviceHeaders<'a> {
    mac_address: Option<&'a str>,
    access_token: Option<&'a str>,
    model: Option<&'a str>,
    width: Option<i32>,
    height: Option<i32>,
    battery_voltage: Option<f64>,
    rssi: Option<i32>,
    firmware_version: Option<&'a str>,
    special_function: Option<&'a str>,
}

impl<'a> DeviceHeaders<'a> {
    fn from(request: &'a Request) -> Self {
        let parsed = |name| request.header(name).and_then(|value| value.parse().ok());

        Self {
            mac_address: request.header("id"),
            access_token: request.header("access-token"),
            model: request.header("model"),
            width: parsed("width"),
            height: parsed("height"),
            battery_voltage: request.header("battery-voltage").and_then(|value| value.parse().ok()),
            rssi: parsed("rssi"),
            firmware_version: request.header("fw-version"),
            special_function: request.header("special_function"),
        }
    }

    /// A TRMNL X's back tap, asking for the previous screen.
    fn rewinds(&self) -> bool {
        self.special_function == Some("rewind")
    }

    async fn authenticate(&self) -> laravel::Result<Device> {
        let access_token = self.access_token.or_abort(401)?;

        Device::authenticate(self.mac_address, access_token)
            .await?
            .or_abort(401)
    }
}
