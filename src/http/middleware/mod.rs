mod handle_inertia_requests;

use laravel::auth::{Auth, RequirePassword};
use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use handle_inertia_requests::HandleInertiaRequests;

use crate::actions::admin;
use crate::models::{Settings, User};

/// Logs guests in as the admin unless an admin password is set.
#[middleware]
pub async fn log_in_admin(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    if !admin::password_required().await? && !auth.check().await? {
        auth.login(&admin::ensure_admin().await?).await?;
    }

    Ok(next.run(request).await)
}

/// Sends every page to the setup assistant while it has steps left.
#[middleware]
pub async fn ensure_setup_completed(request: Request, next: Next) -> laravel::Result<Response> {
    let path = request.path();
    let exempt = path == "/setup"
        || path.starts_with("/setup/")
        || matches!(
            path,
            "/login" | "/logout" | "/two-factor-challenge" | "/confirm-password"
        );
    if !exempt && !Settings::current().await?.setup_completed() {
        return Ok(Redirect::to("/setup").into_response());
    }

    Ok(next.run(request).await)
}

/// Asks for the password again before sensitive pages, unless there is no password to ask for.
#[middleware]
pub async fn confirm_password_if_protected(request: Request, next: Next) -> laravel::Result<Response> {
    if !admin::password_required().await? {
        return Ok(next.run(request).await);
    }

    RequirePassword::default().handle(request, next).await
}
