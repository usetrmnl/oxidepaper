use laravel::auth::TwoFactor;
use laravel::inertia::Inertia;
use laravel::prelude::*;
use serde_json::json;

use crate::actions::admin;
use crate::models::User;

/// The two-factor state the security settings page shows. Recovery codes are only flashed, right after they're made.
pub async fn settings_props(user: &User, two_factor: &TwoFactor<User>) -> laravel::Result<serde_json::Value> {
    let setup = match two_factor.pending()? {
        Some(setup) => Some(json!({ "qr_code": setup.qr_code_svg()?, "key": setup.secret() })),
        None => None,
    };

    Ok(json!({
        "available": admin::password_required().await?,
        "enabled": user.two_factor.is_some(),
        "setup": setup,
        "recovery_codes_left": user.two_factor.as_ref().map(|credentials| credentials.recovery_codes().len()),
    }))
}

/// Starts setup. Without a password, two-factor authentication would protect nothing.
pub async fn store(two_factor: TwoFactor<User>) -> laravel::Result<Redirect> {
    ensure_available().await?;
    two_factor.enable().await?;

    Ok(Redirect::back())
}

pub async fn destroy(inertia: Inertia, two_factor: TwoFactor<User>) -> laravel::Result<Redirect> {
    two_factor.disable().await?;
    inertia.flash(
        "flux:toast",
        json!({ "text": "Two-factor authentication turned off", "variant": "success" }),
    );

    Ok(Redirect::back())
}

pub async fn ensure_available() -> laravel::Result<()> {
    if !admin::password_required().await? {
        laravel::abort!(403, "Require a password before turning on two-factor authentication.");
    }

    Ok(())
}
