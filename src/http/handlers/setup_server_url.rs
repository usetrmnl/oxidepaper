use laravel::prelude::*;

use super::setup;
use crate::models::{Settings, SetupStep};

/// There is nothing to save: `APP_URL` comes from the environment, so the step only asks for an acknowledgement.
pub async fn update() -> laravel::Result<Redirect> {
    let mut setting = Settings::current().await?;
    if setting.setup_completed() {
        return Ok(Redirect::to("/settings/general"));
    }

    setting.complete_setup_step(SetupStep::ServerUrl).await?;

    Ok(setup::next(&setting))
}
