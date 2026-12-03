use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::Settings;

#[laravel::input]
#[validate(anyone)]
pub struct GeneralSettingsInput {
    #[validate(required, timezone)]
    pub timezone: String,
}

impl GeneralSettingsInput {
    pub async fn save(&self) -> laravel::Result<()> {
        let mut setting = Settings::current().await?;
        setting.set_timezone(&self.timezone).await?;

        Ok(())
    }
}

/// The props the setup assistant and the general and security settings pages render with.
pub fn settings_props(setting: &Settings) -> serde_json::Value {
    json!({
        "timezone": setting.timezone,
        "password_protected": setting.password_protected,
    })
}

pub async fn edit() -> laravel::Result<Page> {
    let setting = Settings::current().await?;

    Ok(inertia::render(
        "Settings/General",
        props! { settings => settings_props(&setting) },
    ))
}

pub async fn update(inertia: Inertia, Valid(input): Valid<GeneralSettingsInput>) -> laravel::Result<Redirect> {
    input.save().await?;
    inertia.flash("flux:toast", json!({ "text": "Settings saved", "variant": "success" }));

    Ok(Redirect::back())
}
