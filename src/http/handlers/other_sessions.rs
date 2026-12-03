use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::Inertia;
use laravel::prelude::*;
use serde_json::json;

use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct LogoutOtherSessions {
    #[validate(required)]
    pub password: Password,
}

/// Signs the admin out everywhere but here. API tokens keep working.
pub async fn destroy(
    inertia: Inertia,
    auth: Auth<User>,
    Valid(input): Valid<LogoutOtherSessions>,
) -> laravel::Result<Redirect> {
    auth.logout_other_devices(&input.password).await?;
    inertia.flash(
        "flux:toast",
        json!({ "text": "Logged out of other devices", "variant": "success" }),
    );

    Ok(Redirect::back())
}
