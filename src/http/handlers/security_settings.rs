use laravel::auth::{Auth, TwoFactor};
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::json;

use super::general_settings::settings_props;
use super::two_factor;
use crate::actions::admin;
use crate::models::{Settings, User};

#[laravel::input]
#[validate(anyone)]
pub struct PasswordInput {
    #[serde(default)]
    pub require_password: bool,
    #[validate(password, confirmed)]
    pub password: Option<Password>,
    #[validate(current_password)]
    pub current_password: Option<Password>,
}

impl PasswordInput {
    /// Turns the admin password on or off. Changing a password that's already set needs the current one.
    pub async fn save(&self, auth: &Auth<User>, two_factor: &TwoFactor<User>) -> laravel::Result<()> {
        let setting = Settings::current().await?;
        let changes_password = !self.require_password || self.password.is_some();
        if setting.password_protected && changes_password && self.current_password.is_none() {
            invalid!(current_password => "Enter the current password to change it.");
        }

        match (self.require_password, &self.password) {
            (true, Some(password)) => admin::set_password(auth, two_factor, Some(password)).await?,
            (true, None) if !setting.password_protected => invalid!(password => "Choose a password."),
            (false, _) if setting.password_protected => admin::set_password(auth, two_factor, None).await?,
            _ => {}
        }

        Ok(())
    }
}

pub async fn edit(Authenticated(user): Authenticated<User>, two_factor: TwoFactor<User>) -> laravel::Result<Page> {
    let setting = Settings::current().await?;

    Ok(inertia::render(
        "Settings/Security",
        props! {
            settings => settings_props(&setting),
            two_factor => two_factor::settings_props(&user, &two_factor).await?,
        },
    ))
}

pub async fn update(
    inertia: Inertia,
    auth: Auth<User>,
    two_factor: TwoFactor<User>,
    Valid(input): Valid<PasswordInput>,
) -> laravel::Result<Redirect> {
    input.save(&auth, &two_factor).await?;
    inertia.flash("flux:toast", json!({ "text": "Settings saved", "variant": "success" }));

    Ok(Redirect::back())
}
