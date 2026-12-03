use laravel::inertia::{self, props};
use laravel::prelude::*;

use super::general_settings::settings_props;
use crate::actions::server_url;
use crate::models::Settings;

/// The setup assistant asks only for the steps not completed yet; afterwards the settings pages change them.
pub async fn edit() -> laravel::Result<Response> {
    let setting = Settings::current().await?;
    if setting.setup_completed() {
        return Ok(Redirect::to("/settings/general").into_response());
    }

    Ok(inertia::render(
        "Setup",
        props! {
            settings => settings_props(&setting),
            steps => setting.pending_setup_steps(),
            first_run => setting.completed_setup_steps.is_empty(),
            app_url => server_url::app_url(),
        },
    )
    .into_response())
}

/// Where the assistant goes after a step: the next pending step, or the dashboard once all are done.
pub fn next(setting: &Settings) -> Redirect {
    if setting.setup_completed() {
        Redirect::to("/")
    } else {
        Redirect::to("/setup")
    }
}
