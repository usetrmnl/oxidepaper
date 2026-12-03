use laravel::auth::TwoFactor;
use laravel::hash::Password;
use laravel::inertia::{self, props};
use laravel::prelude::*;

use crate::http::handlers::pages;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Challenge {
    #[validate(required)]
    pub code: Password,
}

#[laravel::auth::page(two_factor_challenge)]
pub async fn show(two_factor: TwoFactor<User>) -> laravel::Result<Response> {
    if two_factor.challenged_user().await?.is_none() {
        return Ok(Redirect::to("/login").into_response());
    }

    Ok(inertia::render("Auth/TwoFactorChallenge", props! {}).into_response())
}

pub async fn store(two_factor: TwoFactor<User>, Valid(input): Valid<Challenge>) -> laravel::Result<Redirect> {
    two_factor.challenge(&input.code).await?;

    Ok(Redirect::intended(pages::dashboard, ()))
}
