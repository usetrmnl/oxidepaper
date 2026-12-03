use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::handlers::pages;
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct ConfirmPassword {
    #[validate(required)]
    pub password: Password,
}

#[laravel::auth::page(confirm_password)]
pub async fn show() -> Page {
    inertia::render("Auth/ConfirmPassword", props! {})
}

pub async fn store(auth: Auth<User>, Valid(input): Valid<ConfirmPassword>) -> laravel::Result<Redirect> {
    auth.confirm_password(&input.password).await?;

    Ok(Redirect::intended(pages::dashboard, ()))
}
