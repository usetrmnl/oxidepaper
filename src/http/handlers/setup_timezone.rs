use laravel::prelude::*;

use super::general_settings::GeneralSettingsInput;
use super::setup;
use crate::models::{Settings, SetupStep};

pub async fn update(Valid(input): Valid<GeneralSettingsInput>) -> laravel::Result<Redirect> {
    if Settings::current().await?.setup_completed() {
        return Ok(Redirect::to("/settings/general"));
    }

    input.save().await?;

    let mut setting = Settings::current().await?;
    setting.complete_setup_step(SetupStep::Timezone).await?;

    Ok(setup::next(&setting))
}
