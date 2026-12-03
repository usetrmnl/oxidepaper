use laravel::auth::TwoFactor;
use laravel::hash::Password;
use laravel::inertia::Inertia;
use laravel::prelude::*;
use serde_json::json;

use super::recovery_codes::flash_recovery_codes;
use super::two_factor::ensure_available;
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct ConfirmTwoFactor {
    #[validate(required)]
    pub code: Password,
}

pub async fn store(
    inertia: Inertia,
    Authenticated(user): Authenticated<User>,
    two_factor: TwoFactor<User>,
    Valid(input): Valid<ConfirmTwoFactor>,
) -> laravel::Result<Redirect> {
    ensure_available().await?;
    two_factor.confirm(&input.code).await?;
    flash_recovery_codes(&inertia, &user).await?;
    inertia.flash(
        "flux:toast",
        json!({ "text": "Two-factor authentication turned on", "variant": "success" }),
    );

    Ok(Redirect::back())
}
