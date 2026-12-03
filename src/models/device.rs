use std::str::FromStr;

use epaper_pipeline::Model;
use epaper_pipeline::data::{ModelData, PaletteData};
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::{Timestamp, ZonedDateTime};
use laravel::{db, str};
use serde::{Deserialize, Serialize};

use crate::models::PlaylistItem;

#[model]
pub struct Device {
    pub id: u64,
    pub user_id: Option<u64>,
    pub name: Option<String>,
    pub mac_address: String,
    #[serde(skip)]
    pub api_key: String,
    pub friendly_id: String,
    pub model: String,
    pub palette: Option<String>,
    pub width: Option<i32>,
    pub height: Option<i32>,
    #[default]
    pub default_refresh_interval: i32,
    #[default]
    pub special_function: SpecialFunction,
    #[default]
    pub maximum_compatibility: bool,
    #[default]
    pub temperature_profile: TemperatureProfile,
    pub last_battery_voltage: Option<f64>,
    pub last_rssi_level: Option<i32>,
    pub last_firmware_version: Option<String>,
    pub current_screen_image: Option<String>,
    #[default]
    pub playlist_index: i32,
    pub screen_started_at: Option<Timestamp>,
    #[default]
    pub timezone: String,
    pub last_refreshed_at: Option<Timestamp>,
    pub approved_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub playlist_items: HasMany<PlaylistItem>,
    #[has_many]
    pub logs: HasMany<DeviceLog>,
}

/// Days of the week (0 is Sunday) and a time window, in the device's timezone, when a screen may show.
#[laravel::input]
#[derive(Clone, Debug, PartialEq, Serialize, db::Json)]
pub struct ScheduleRule {
    #[validate(required, max_items(7), distinct, each(between(0, 6)))]
    pub days: Vec<i8>,
    #[validate(required, regex(r"\A([01][0-9]|2[0-3]):[0-5][0-9]\z"))]
    pub from: String,
    #[validate(required, regex(r"\A([01][0-9]|2[0-3]):[0-5][0-9]\z"))]
    pub to: String,
}

impl ScheduleRule {
    /// A window that ends before it starts runs past midnight and belongs to the day it starts on.
    pub fn covers(&self, now: &ZonedDateTime) -> bool {
        let today = now.weekday().to_sunday_zero_offset();
        let yesterday = (today + 6) % 7;
        let time = now.strftime("%H:%M").to_string();
        let (from, to) = (self.from.as_str(), self.to.as_str());

        if from < to {
            self.days.contains(&today) && from <= time.as_str() && time.as_str() < to
        } else if from > to {
            (self.days.contains(&today) && time.as_str() >= from)
                || (self.days.contains(&yesterday) && time.as_str() < to)
        } else {
            self.days.contains(&today)
        }
    }
}

#[model]
pub struct DeviceLog {
    pub id: u64,
    pub device_id: u64,
    /// When the firmware wrote the entry, by its own clock.
    pub device_timestamp: Timestamp,
    pub log_entry: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl DeviceLog {
    /// Firmware only sends logs when something goes wrong, so a month is plenty to debug with.
    pub async fn prune() -> laravel::Result<()> {
        Self::query()
            .filter(Self::created_at.lt(laravel::now().minus(30.days()).timestamp()))
            .delete()
            .await?;

        Ok(())
    }
}

impl Device {
    /// Finds the device by its API key, also matching the MAC address when the request sends one.
    pub async fn authenticate(mac_address: Option<&str>, api_key: &str) -> laravel::Result<Option<Self>> {
        let device = Self::first_where(Self::api_key.eq(api_key)).await?;

        Ok(device.filter(|device| mac_address.is_none_or(|mac| mac.eq_ignore_ascii_case(&device.mac_address))))
    }

    pub fn epaper_model(&self) -> Model {
        Model::from_str(&self.model).map_or(Model::OG_PLUS, two_bit_og)
    }

    /// The chosen palette when the model supports it, otherwise the model's default.
    pub fn palette_id(&self) -> Option<String> {
        let model = self.epaper_model();
        self.palette
            .clone()
            .filter(|palette| model.get_palette_ids().contains(palette))
            .or_else(|| model.get_default_palette_id())
    }

    /// The TRMNL Framework classes for this device's model and palette, such as `screen--v2 screen--4bit`.
    pub fn framework_classes(&self) -> String {
        framework_classes(self.epaper_model(), self.palette_id().as_deref())
    }

    /// The current time in the device's timezone, which schedules are written in.
    pub fn local_now(&self) -> ZonedDateTime {
        let now = laravel::now();
        now.in_tz(&self.timezone).unwrap_or(now)
    }

    pub fn battery_percentage(&self) -> Option<u8> {
        self.last_battery_voltage
            .map(|volts| trmnl::battery_percentage((volts * 1000.0) as u32))
    }

    /// Signal quality as a percentage, the way TRMNL reports `wifi_strength`: -100 dBm is 0%, -50 dBm and above is 100%.
    pub fn wifi_strength(&self) -> Option<u8> {
        self.last_rssi_level.map(|rssi| (2 * (rssi + 100)).clamp(0, 100) as u8)
    }
}

/// The TRMNL Framework classes for a model and palette in trmnlp's order: palette, device, then size, such as
/// `screen--4bit screen--v2 screen--lg`.
pub fn framework_classes(model: Model, palette_id: Option<&str>) -> String {
    let palette = palette_id
        .and_then(PaletteData::get_by_id)
        .map(|palette| palette.framework_class);
    let device = match model.get_css() {
        Some(css) => vec![css.classes.device, css.classes.size],
        None => vec![format!("screen--{}", model.value())],
    };

    palette
        .into_iter()
        .chain(device)
        .filter(|class| !class.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// A device model from epaper-pipeline that the settings page offers.
#[derive(Clone, Debug, Serialize)]
pub struct ModelOption {
    pub name: String,
    pub label: String,
    pub kind: String,
    pub width: i32,
    pub height: i32,
    pub palette_ids: Vec<String>,
    pub default_palette_id: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct PaletteOption {
    pub id: String,
    pub name: String,
    /// Whether the palette has colors beyond grays.
    pub color: bool,
}

/// The 1-bit OG models are superseded by the 2-bit OG, and the pipeline can't render Tidbyt or Vestaboard.
const UNOFFERED_MODELS: [&str; 4] = ["og_png", "og_bmp", "tidbyt", "vestaboard"];

/// The TRMNL OG runs as the 2-bit OG, whichever of its legacy names it was stored or announced as.
fn two_bit_og(model: Model) -> Model {
    match model {
        Model::OG | Model::OG_PNG | Model::OG_BMP | Model::TRMNL_OG => Model::OG_PLUS,
        other => other,
    }
}

/// Models the pipeline can render, TRMNL first, then grouped by kind and sorted by label.
pub fn model_options() -> Vec<ModelOption> {
    let kind_order = |kind: &str| match kind {
        "trmnl" => 0,
        "byod" => 1,
        "kindle" => 2,
        _ => 3,
    };

    let mut models: Vec<ModelOption> = ModelData::load_from_json()
        .into_values()
        .filter(|data| Model::from_str(&data.name).is_ok() && !UNOFFERED_MODELS.contains(&data.name.as_str()))
        .map(|data| ModelOption {
            name: data.name,
            label: data.label,
            kind: data.kind,
            width: data.width,
            height: data.height,
            palette_ids: data.palette_ids,
            default_palette_id: data.default_palette_id,
        })
        .collect();

    models.sort_by(|a, b| (kind_order(&a.kind), &a.label).cmp(&(kind_order(&b.kind), &b.label)));
    models
}

pub fn palette_options() -> Vec<PaletteOption> {
    PaletteData::get_all_ids()
        .into_iter()
        .filter_map(|id| PaletteData::get_by_id(&id))
        .map(|palette| PaletteOption {
            color: palette.colors.is_some(),
            id: palette.id,
            name: palette.name,
        })
        .collect()
}

/// Maps the firmware's `Model` header (`og`, `x`) onto an epaper-pipeline model, the OG as the 2-bit OG.
pub fn model_from_header(value: Option<&str>) -> Model {
    match value {
        Some("x") => Model::TRMNL_X,
        Some(name) => Model::from_str(name).map_or(Model::OG_PLUS, two_bit_og),
        None => Model::OG_PLUS,
    }
}

pub fn generate_api_key() -> String {
    str::random(32)
}

pub fn generate_friendly_id() -> String {
    str::random(6).to_uppercase()
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum SpecialFunction {
    None,
    #[default]
    Sleep,
    AddWifi,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum TemperatureProfile {
    #[default]
    Default,
    A,
    B,
}

#[factory(Device)]
pub struct DeviceFactory;

impl DeviceFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Device> {
        let mac_address = (0..6)
            .map(|_| format!("{:02X}", fake.number(0u8..=255)))
            .collect::<Vec<_>>()
            .join(":");

        create!(Device {
            mac_address,
            api_key: generate_api_key(),
            friendly_id: generate_friendly_id(),
            model: Model::OG_PLUS.value(),
        })
    }

    pub fn approved(self) -> Self {
        self.state(|device, _| device.approved_at(laravel::now()))
    }
}
