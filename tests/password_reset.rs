use laravel::auth::{TwoFactorAuthenticatable as _, TwoFactorCredentials};
use laravel::model::update;
use laravel::testing::prelude::*;

use app::actions::admin;
use app::models::{Settings, User};

fn app_with_password() -> Application {
    app::testing::configure_with_password().create()
}

#[laravel::test(app = app_with_password)]
async fn it_sets_a_new_password_and_turns_off_two_factor(app: Application) -> laravel::Result<()> {
    let mut admin = admin::ensure_admin().await?;
    update!(admin {
        two_factor: &TwoFactorCredentials::generate()?
    })
    .await?;
    let old_session = app.post("/login").form([("password", "secret-password")]).await;

    app.command("password:reset")
        .expects_password("New password", "a-new-password")
        .expects_password("Confirm the password", "a-new-password")
        .await
        .assert_successful()
        .assert_error_output_contains("Log in as admin@oxidepaper.local with the new password.");

    assert!(!User::find_or_fail(admin.id).await?.has_two_factor());
    assert!(Settings::current().await?.password_protected);

    app.get("/devices")
        .with_cookies_from(&old_session)
        .await
        .assert_redirect_to("/login");
    app.post("/login")
        .form([("password", "secret-password")])
        .await
        .assert_guest();
    app.post("/login")
        .form([("password", "a-new-password")])
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&admin);

    Ok(())
}

#[laravel::test]
async fn it_sets_a_password_on_an_open_installation(app: Application) -> laravel::Result<()> {
    app.command("password:reset")
        .expects_password("New password", "a-new-password")
        .expects_password("Confirm the password", "a-new-password")
        .await
        .assert_successful();

    app.get("/devices").await.assert_redirect_to("/login");
    app.post("/login")
        .form([("password", "a-new-password")])
        .await
        .assert_authenticated();

    Ok(())
}

#[laravel::test(app = app_with_password)]
async fn remove_turns_the_password_off(app: Application) -> laravel::Result<()> {
    let mut admin = admin::ensure_admin().await?;
    update!(admin {
        two_factor: &TwoFactorCredentials::generate()?
    })
    .await?;

    app.command("password:reset --remove").await.assert_successful();

    assert!(!Settings::current().await?.password_protected);
    app.get("/devices").await.assert_ok().assert_authenticated_as(&admin);

    Ok(())
}

#[laravel::test(app = app_with_password)]
async fn it_needs_a_terminal_to_ask_for_the_password(app: Application) -> laravel::Result<()> {
    app.command("password:reset")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("pass --remove");

    assert!(Settings::current().await?.password_protected);

    Ok(())
}
