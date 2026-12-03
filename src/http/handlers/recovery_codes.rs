use laravel::auth::TwoFactor;
use laravel::inertia::Inertia;
use laravel::prelude::*;

use crate::models::User;

pub async fn store(
    inertia: Inertia,
    Authenticated(user): Authenticated<User>,
    two_factor: TwoFactor<User>,
) -> laravel::Result<Redirect> {
    two_factor.regenerate_recovery_codes().await?;
    flash_recovery_codes(&inertia, &user).await?;

    Ok(Redirect::back())
}

/// Flashes the admin's recovery codes, which the settings page shows only once.
pub async fn flash_recovery_codes(inertia: &Inertia, user: &User) -> laravel::Result<()> {
    let user = User::find_or_fail(user.id).await?;
    if let Some(credentials) = &user.two_factor {
        inertia.flash("recovery_codes", credentials.recovery_codes());
    }

    Ok(())
}
