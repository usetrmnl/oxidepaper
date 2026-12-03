use laravel::model::{create, model};
use laravel::time::Timestamp;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::actions::server_url;

/// One stored setting in larapaper's layout: a JSON payload named by its group and name.
#[model]
pub struct Setting {
    pub id: u64,
    pub group: String,
    pub name: String,
    #[default]
    pub locked: bool,
    pub payload: Value,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// OxidePaper's own settings keep to one group, apart from the rows larapaper leaves behind.
const GROUP: &str = "oxidepaper";

/// The application's settings, each stored as a `Setting` row.
#[derive(Clone, Debug)]
pub struct Settings {
    /// The IANA timezone new devices start in. Times are still stored and calculated in UTC.
    pub timezone: String,
    /// Whether the admin set a password in the app, which turns off automatic login.
    pub password_protected: bool,
    pub completed_setup_steps: Vec<SetupStep>,
}

/// A step of the setup assistant.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SetupStep {
    Password,
    Timezone,
    /// Shown only while `APP_URL` points at localhost.
    ServerUrl,
}

impl SetupStep {
    /// The assistant's order. Installations set up by an earlier version see only the steps added since.
    pub const ALL: [SetupStep; 3] = [SetupStep::Password, SetupStep::Timezone, SetupStep::ServerUrl];
}

impl Settings {
    pub async fn current() -> laravel::Result<Self> {
        let rows = Setting::query().filter(Setting::group.eq(GROUP)).get().await?;
        let read = |name: &str| rows.iter().find(|row| row.name == name).map(|row| row.payload.clone());

        Ok(Self {
            timezone: payload(read("timezone")).unwrap_or_else(|| "UTC".into()),
            password_protected: payload(read("password_protected")).unwrap_or_default(),
            completed_setup_steps: payload(read("completed_setup_steps")).unwrap_or_default(),
        })
    }

    pub async fn set_timezone(&mut self, timezone: &str) -> laravel::Result<()> {
        store("timezone", json!(timezone)).await?;
        self.timezone = timezone.to_owned();

        Ok(())
    }

    pub async fn set_password_protected(&mut self, password_protected: bool) -> laravel::Result<()> {
        store("password_protected", json!(password_protected)).await?;
        self.password_protected = password_protected;

        Ok(())
    }

    pub fn pending_setup_steps(&self) -> Vec<SetupStep> {
        SetupStep::ALL
            .into_iter()
            .filter(|step| !self.completed_setup_steps.contains(step))
            .filter(|step| *step != SetupStep::ServerUrl || server_url::is_local())
            .collect()
    }

    pub fn setup_completed(&self) -> bool {
        self.pending_setup_steps().is_empty()
    }

    pub async fn complete_setup_step(&mut self, step: SetupStep) -> laravel::Result<()> {
        if self.completed_setup_steps.contains(&step) {
            return Ok(());
        }

        self.completed_setup_steps.push(step);
        store("completed_setup_steps", json!(self.completed_setup_steps)).await
    }
}

/// A stored payload that no longer reads as its setting counts as unset.
fn payload<T: DeserializeOwned>(value: Option<Value>) -> Option<T> {
    value.and_then(|value| serde_json::from_value(value).ok())
}

async fn store(name: &str, payload: Value) -> laravel::Result<()> {
    Setting::update_or_create(
        Setting::group.eq(GROUP) & Setting::name.eq(name),
        create!(Setting { payload, .. }),
    )
    .await?;

    Ok(())
}
