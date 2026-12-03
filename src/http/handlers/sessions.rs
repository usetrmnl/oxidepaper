use laravel::auth::Auth;
use laravel::config::Section;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;

use crate::actions::admin;
use crate::config::services::Deploy;
use crate::http::handlers::pages;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct LoginInput {
    #[validate(required)]
    pub password: Password,
}

/// The login page, with how OxidePaper is deployed so it can tell how to reset a forgotten password.
#[laravel::auth::page(login)]
pub async fn create(deploy: Section<Deploy>) -> Page {
    let deploy_variant = if deploy.is_docker() { "docker" } else { "binary" };

    inertia::render("Auth/Login", props! { deploy_variant })
}

/// Logs the admin in, the only account there is, so the form asks for the password alone.
pub async fn store(auth: Auth<User>, Valid(input): Valid<LoginInput>) -> laravel::Result<Redirect> {
    let admin = admin::ensure_admin().await?;

    auth.attempt(&admin.email, &input.password).remember(true).await?;

    Ok(Redirect::intended(pages::dashboard, ()))
}

pub async fn destroy(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia.clear_history();

    Ok(Redirect::to("/login"))
}
