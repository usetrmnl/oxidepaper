use laravel::auth::PersonalAccessToken;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct TokenInput {
    #[validate(required, max_length(255))]
    pub name: String,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let mut tokens = PersonalAccessToken::of(&user).await?;
    tokens.reverse();

    Ok(inertia::render(
        "Settings/ApiTokens",
        props! { tokens, server_url => laravel::config().app.url.clone() },
    ))
}

/// Issues a token and flashes its plain text, which can't be shown again.
pub async fn store(
    inertia: Inertia,
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<TokenInput>,
) -> laravel::Result<Redirect> {
    let token = PersonalAccessToken::create(&user, &input.name).await?;
    inertia.flash("token", token.plain_text());

    Ok(Redirect::back())
}

pub async fn destroy(
    inertia: Inertia,
    Authenticated(user): Authenticated<User>,
    Params(id): Params<i64>,
) -> laravel::Result<Redirect> {
    PersonalAccessToken::find(&user, id)
        .await?
        .or_abort(404)?
        .revoke()
        .await?;
    inertia.flash("flux:toast", json!({ "text": "Token revoked", "variant": "success" }));

    Ok(Redirect::back())
}
