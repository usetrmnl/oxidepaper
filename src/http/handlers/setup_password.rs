use laravel::auth::{Auth, TwoFactor};
use laravel::prelude::*;

use super::security_settings::PasswordInput;
use super::setup;
use crate::models::{Settings, SetupStep, User};

pub async fn update(
    auth: Auth<User>,
    two_factor: TwoFactor<User>,
    Valid(input): Valid<PasswordInput>,
) -> laravel::Result<Redirect> {
    if Settings::current().await?.setup_completed() {
        return Ok(Redirect::to("/settings/general"));
    }

    input.save(&auth, &two_factor).await?;

    let mut setting = Settings::current().await?;
    setting.complete_setup_step(SetupStep::Password).await?;

    Ok(setup::next(&setting))
}
