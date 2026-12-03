use laravel::auth::{Auth, RememberToken, TwoFactor, TwoFactorAuthenticatable as _, TwoFactorCredentials};
use laravel::crypt::Encrypted;
use laravel::hash::Password;
use laravel::model::{create, update};
use laravel::str;

use crate::models::{Settings, SetupStep, User};

/// The admin is the first user, created with a random password on a fresh installation.
pub async fn ensure_admin() -> laravel::Result<User> {
    if let Some(admin) = User::query().order_by(User::id).first().await? {
        return Ok(admin);
    }

    create!(User {
        name: "Admin",
        email: "admin@oxidepaper.local",
        email_verified_at: laravel::now(),
        password: str::random(40),
    })
    .await
}

/// Whether guests must log in, rather than being logged in as the admin automatically. An admin with
/// two-factor authentication always logs in.
pub async fn password_required() -> laravel::Result<bool> {
    if Settings::current().await?.password_protected {
        return Ok(true);
    }

    Ok(User::query()
        .order_by(User::id)
        .first()
        .await?
        .is_some_and(|admin| admin.has_two_factor()))
}

/// Turns the admin password on with the given password, or off when `None`. The logged-in admin stays logged in,
/// while their other sessions must log in with the new password. Without a password, two-factor authentication
/// would protect nothing, so turning the password off turns it off too.
pub async fn set_password(
    auth: &Auth<User>,
    two_factor: &TwoFactor<User>,
    password: Option<&Password>,
) -> laravel::Result<()> {
    let mut setting = Settings::current().await?;

    match password {
        Some(password) => auth.update_password(password).await?,
        None => two_factor.disable().await?,
    }

    setting.set_password_protected(password.is_some()).await?;

    Ok(())
}

/// Regains access from the console: sets a new password, or turns it off when `None`. Two-factor
/// authentication and remembered logins are cleared too, since whoever forgot the password may have lost
/// their authenticator as well.
pub async fn reset_password(password: Option<&str>) -> laravel::Result<User> {
    let mut admin = ensure_admin().await?;
    let mut setting = Settings::current().await?;

    update!(admin {
        two_factor: None::<Encrypted<TwoFactorCredentials>>,
        remember_token: None::<RememberToken>,
    })
    .await?;
    if let Some(password) = password {
        update!(admin { password }).await?;
    }

    setting.set_password_protected(password.is_some()).await?;
    setting.complete_setup_step(SetupStep::Password).await?;

    Ok(admin)
}
