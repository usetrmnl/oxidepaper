use laravel::auth::{PersonalAccessToken, TwoFactorAuthenticatable as _, TwoFactorCredentials};
use laravel::model::{create, update};
use laravel::testing::prelude::*;

use app::actions::admin;
use app::models::{Settings, User};

fn app_with_password() -> Application {
    app::testing::configure_with_password().create()
}

#[laravel::test]
async fn without_a_password_the_admin_is_logged_in_automatically(app: Application) -> laravel::Result<()> {
    app.get("/devices").await.assert_ok();

    let admin = User::first_where(User::email.eq("admin@oxidepaper.local")).await?;
    assert!(admin.is_some());

    Ok(())
}

#[laravel::test]
async fn the_first_user_is_the_admin(app: Application) -> laravel::Result<()> {
    let first = User::factory().create().await?;
    User::factory().create().await?;

    app.get("/devices").await.assert_ok().assert_authenticated_as(&first);

    Ok(())
}

#[laravel::test(app = app_with_password)]
async fn with_a_password_guests_must_log_in(app: Application) {
    app.get("/devices").await.assert_redirect_to("/login");
    app.get("/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Auth/Login");
}

#[laravel::test(app = app_with_password)]
async fn the_login_page_knows_a_binary_deployment(app: Application) {
    app.get("/login")
        .await
        .assert_inertia()
        .equals("deploy_variant", "binary");
}

fn docker_app_with_password() -> Application {
    app::testing::configure_with_password()
        .with_env("DEPLOY_VARIANT", "docker")
        .create()
}

#[laravel::test(app = docker_app_with_password)]
async fn the_login_page_knows_a_docker_deployment(app: Application) {
    app.get("/login")
        .await
        .assert_inertia()
        .equals("deploy_variant", "docker");
}

#[laravel::test(app = app_with_password)]
async fn the_admin_logs_in_with_the_password(app: Application) -> laravel::Result<()> {
    app.post("/login")
        .form([("password", "wrong")])
        .await
        .assert_redirect()
        .assert_guest();

    app.post("/login")
        .form([("password", "secret-password")])
        .await
        .assert_redirect_to("/")
        .assert_authenticated();

    Ok(())
}

#[laravel::test]
async fn api_tokens_can_be_created_and_revoked(app: Application) -> laravel::Result<()> {
    app.post("/settings/api-tokens")
        .form([("name", "trmnlp")])
        .await
        .assert_redirect();

    let admin = admin::ensure_admin().await?;
    let tokens = PersonalAccessToken::of(&admin).await?;
    assert_eq!(tokens.len(), 1);
    assert_eq!(tokens[0].name, "trmnlp");

    app.get("/settings/api-tokens")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Settings/ApiTokens")
        .has_count("tokens", 1);

    app.delete(format!("/settings/api-tokens/{}", tokens[0].id))
        .await
        .assert_redirect();

    assert!(PersonalAccessToken::of(&admin).await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn tokens_of_other_users_cannot_be_revoked(app: Application) -> laravel::Result<()> {
    admin::ensure_admin().await?;
    let other = User::factory().create().await?;
    let token = PersonalAccessToken::create(&other, "theirs").await?;

    app.delete(format!("/settings/api-tokens/{}", token.token().id))
        .await
        .assert_not_found();

    assert_eq!(PersonalAccessToken::of(&other).await?.len(), 1);

    Ok(())
}

#[laravel::test(app = app_with_password)]
async fn creating_a_token_needs_the_password_confirmed(app: Application) -> laravel::Result<()> {
    let admin = admin::ensure_admin().await?;

    app.post("/settings/api-tokens")
        .acting_as(&admin)
        .form([("name", "trmnlp")])
        .await
        .assert_redirect_to("/confirm-password");

    app.post("/confirm-password")
        .acting_as(&admin)
        .form([("password", "wrong")])
        .await
        .assert_invalid(&["password"]);

    app.post("/settings/api-tokens")
        .acting_as(&admin)
        .password_confirmed()
        .form([("name", "trmnlp")])
        .await
        .assert_redirect();

    assert_eq!(PersonalAccessToken::of(&admin).await?.len(), 1);

    Ok(())
}

#[laravel::test(app = app_with_password)]
async fn the_admin_can_turn_on_two_factor_authentication(app: Application) -> laravel::Result<()> {
    let admin = admin::ensure_admin().await?;

    app.post("/settings/two-factor")
        .acting_as(&admin)
        .await
        .assert_redirect_to("/confirm-password");

    let setup = app
        .post("/settings/two-factor")
        .acting_as(&admin)
        .password_confirmed()
        .await;
    setup.assert_redirect();

    app.get("/settings/security")
        .acting_as(&admin)
        .with_cookies_from(&setup)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Settings/Security")
        .equals("two_factor.available", true)
        .equals("two_factor.enabled", false)
        .has("two_factor.setup.qr_code");

    app.post("/settings/two-factor/confirmation")
        .acting_as(&admin)
        .password_confirmed()
        .with_cookies_from(&setup)
        .form([("code", setup.two_factor_code())])
        .await
        .assert_redirect()
        .assert_valid(&["code"]);

    let admin = User::find_or_fail(admin.id).await?;
    assert!(admin.has_two_factor());

    app.get("/settings/security")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("two_factor.enabled", true)
        .equals("two_factor.recovery_codes_left", 8);

    Ok(())
}

#[laravel::test(app = app_with_password)]
async fn logging_in_with_two_factor_needs_a_code(app: Application) -> laravel::Result<()> {
    let credentials = TwoFactorCredentials::generate()?;
    let mut admin = admin::ensure_admin().await?;
    update!(admin {
        two_factor: &credentials
    })
    .await?;

    let response = app.post("/login").form([("password", "secret-password")]).await;
    response.assert_redirect_to("/two-factor-challenge").assert_guest();

    app.post("/two-factor-challenge")
        .with_cookies_from(&response)
        .form([("code", "000000")])
        .await
        .assert_invalid(&["code"])
        .assert_guest();

    app.post("/two-factor-challenge")
        .with_cookies_from(&response)
        .form([("code", credentials.current_code())])
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&admin);

    Ok(())
}

#[laravel::test]
async fn two_factor_needs_a_password_first(app: Application) {
    app.get("/settings/security")
        .await
        .assert_ok()
        .assert_inertia()
        .equals("two_factor.available", false);

    app.post("/settings/two-factor").await.assert_forbidden();
}

#[laravel::test]
async fn an_admin_with_two_factor_is_never_logged_in_automatically(app: Application) -> laravel::Result<()> {
    create!(User::factory() {
        email: "admin@oxidepaper.local",
        two_factor: &TwoFactorCredentials::generate()?,
    })
    .await?;

    app.get("/devices").await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn turning_the_password_off_turns_two_factor_off(app: Application) -> laravel::Result<()> {
    let admin = create!(User::factory() {
        email: "admin@oxidepaper.local",
        password: "a-long-password",
        two_factor: &TwoFactorCredentials::generate()?,
    })
    .await?;
    let mut setting = Settings::current().await?;
    setting.set_password_protected(true).await?;

    app.put("/settings/security")
        .acting_as(&admin)
        .json(json!({ "require_password": false, "current_password": "a-long-password" }))
        .await
        .assert_redirect();

    assert!(!User::find_or_fail(admin.id).await?.has_two_factor());
    app.get("/devices").await.assert_ok();

    Ok(())
}

#[laravel::test(app = app_with_password)]
async fn logging_out_other_devices_needs_the_password(app: Application) -> laravel::Result<()> {
    let admin = admin::ensure_admin().await?;

    app.delete("/settings/other-sessions")
        .acting_as(&admin)
        .form([("password", "wrong")])
        .await
        .assert_invalid(&["password"]);

    app.delete("/settings/other-sessions")
        .acting_as(&admin)
        .form([("password", "secret-password")])
        .await
        .assert_redirect()
        .assert_valid(&["password"]);

    Ok(())
}
