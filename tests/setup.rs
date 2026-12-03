use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::json;

use app::actions::admin;
use app::models::{Device, Settings, SetupStep};

fn fresh_app() -> Application {
    app::testing::configure_fresh().create()
}

fn fresh_app_on_localhost() -> Application {
    app::testing::configure_fresh()
        .with_env("APP_URL", "http://localhost:8000")
        .create()
}

#[laravel::test(app = fresh_app)]
async fn a_fresh_installation_starts_the_setup_assistant(app: Application) {
    app.get("/").await.assert_redirect_to("/setup");
    app.get("/devices").await.assert_redirect_to("/setup");

    app.get("/setup")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Setup")
        .equals("steps", json!(["password", "timezone"]))
        .equals("first_run", true)
        .equals("settings.timezone", "UTC");
}

#[laravel::test(app = fresh_app_on_localhost)]
async fn a_localhost_app_url_adds_the_server_address_step(app: Application) -> laravel::Result<()> {
    app.get("/setup")
        .await
        .assert_inertia()
        .equals("steps", json!(["password", "timezone", "server_url"]))
        .equals("app_url", "http://localhost:8000");

    app.put("/setup/password")
        .json(json!({ "require_password": false }))
        .await
        .assert_redirect_to("/setup");
    app.put("/setup/timezone")
        .json(json!({ "timezone": "UTC" }))
        .await
        .assert_redirect_to("/setup");
    app.get("/devices").await.assert_redirect_to("/setup");

    app.put("/setup/server-url").await.assert_redirect_to("/");

    assert!(Settings::current().await?.setup_completed());
    app.get("/devices").await.assert_ok();

    Ok(())
}

#[laravel::test(app = fresh_app)]
async fn devices_can_register_before_setup(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;

    app.get("/api/setup")
        .header("id", "AA:BB:CC:DD:EE:FF")
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test(app = fresh_app)]
async fn each_step_is_saved_on_its_own(app: Application) -> laravel::Result<()> {
    app.put("/setup/password")
        .json(json!({ "require_password": false }))
        .await
        .assert_redirect_to("/setup");

    assert_eq!(Settings::current().await?.pending_setup_steps(), [SetupStep::Timezone]);
    app.get("/devices").await.assert_redirect_to("/setup");
    app.get("/setup")
        .await
        .assert_inertia()
        .equals("steps", json!(["timezone"]))
        .equals("first_run", false);

    app.put("/setup/timezone")
        .json(json!({ "timezone": "Europe/Vienna" }))
        .await
        .assert_redirect_to("/");

    let setting = Settings::current().await?;
    assert_eq!(setting.timezone, "Europe/Vienna");
    assert!(setting.setup_completed());

    app.get("/devices").await.assert_ok();
    app.get("/setup").await.assert_redirect_to("/settings/general");

    Ok(())
}

#[laravel::test(app = fresh_app)]
async fn an_upgrade_asks_only_for_the_new_steps(app: Application) -> laravel::Result<()> {
    Settings::current()
        .await?
        .complete_setup_step(SetupStep::Timezone)
        .await?;

    app.get("/").await.assert_redirect_to("/setup");
    app.get("/setup")
        .await
        .assert_inertia()
        .equals("steps", json!(["password"]))
        .equals("first_run", false);

    app.put("/setup/password")
        .json(json!({ "require_password": false }))
        .await
        .assert_redirect_to("/");
    app.get("/devices").await.assert_ok();

    Ok(())
}

#[laravel::test(app = fresh_app)]
async fn setup_validates_the_timezone(app: Application) -> laravel::Result<()> {
    app.put("/setup/timezone")
        .json(json!({ "timezone": "Mars/Olympus_Mons" }))
        .await
        .assert_invalid(&["timezone"]);

    assert_eq!(
        Settings::current().await?.pending_setup_steps(),
        [SetupStep::Password, SetupStep::Timezone]
    );

    Ok(())
}

#[laravel::test(app = fresh_app)]
async fn requiring_a_password_needs_one(app: Application) -> laravel::Result<()> {
    app.put("/setup/password")
        .json(json!({ "require_password": true }))
        .await
        .assert_invalid(&["password"]);

    app.put("/setup/password")
        .json(json!({
            "require_password": true,
            "password": "a-long-password",
            "password_confirmation": "something-else",
        }))
        .await
        .assert_invalid(&["password"]);

    assert_eq!(
        Settings::current().await?.pending_setup_steps(),
        [SetupStep::Password, SetupStep::Timezone]
    );

    Ok(())
}

#[laravel::test(app = fresh_app)]
async fn a_password_set_during_setup_turns_off_automatic_login(app: Application) -> laravel::Result<()> {
    let response = app
        .put("/setup/password")
        .json(json!({
            "require_password": true,
            "password": "a-long-password",
            "password_confirmation": "a-long-password",
        }))
        .await;
    response.assert_redirect_to("/setup");

    app.put("/setup/timezone")
        .with_cookies_from(&response)
        .json(json!({ "timezone": "UTC" }))
        .await
        .assert_redirect_to("/");

    app.get("/devices").with_cookies_from(&response).await.assert_ok();
    app.get("/devices").await.assert_redirect_to("/login");

    app.post("/login")
        .form([("password", "a-long-password")])
        .await
        .assert_redirect_to("/")
        .assert_authenticated();

    Ok(())
}

#[laravel::test]
async fn general_settings_change_the_timezone(app: Application) -> laravel::Result<()> {
    app.get("/settings/general")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Settings/General")
        .equals("settings.timezone", "UTC");

    app.put("/settings/general")
        .json(json!({ "timezone": "America/Chicago" }))
        .await
        .assert_redirect();

    assert_eq!(Settings::current().await?.timezone, "America/Chicago");

    app.put("/settings/general")
        .json(json!({ "timezone": "Not/A_Zone" }))
        .await
        .assert_invalid(&["timezone"]);

    Ok(())
}

#[laravel::test]
async fn security_settings_turn_the_password_on_and_off(app: Application) -> laravel::Result<()> {
    app.get("/settings/security")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Settings/Security")
        .equals("settings.password_protected", false);

    app.put("/settings/security")
        .json(json!({
            "require_password": true,
            "password": "a-long-password",
            "password_confirmation": "a-long-password",
        }))
        .await
        .assert_redirect();

    assert!(Settings::current().await?.password_protected);
    app.get("/devices").await.assert_redirect_to("/login");

    let admin = admin::ensure_admin().await?;
    app.put("/settings/security")
        .acting_as(&admin)
        .json(json!({
            "require_password": false,
            "current_password": "a-long-password",
        }))
        .await
        .assert_redirect();

    assert!(!Settings::current().await?.password_protected);
    app.get("/devices").await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn turning_the_password_off_needs_the_current_password(app: Application) -> laravel::Result<()> {
    app.put("/settings/security")
        .json(json!({
            "require_password": true,
            "password": "a-long-password",
            "password_confirmation": "a-long-password",
        }))
        .await
        .assert_redirect();
    let admin = admin::ensure_admin().await?;

    app.put("/settings/security")
        .acting_as(&admin)
        .json(json!({ "require_password": false }))
        .await
        .assert_invalid(&["current_password"]);

    app.put("/settings/security")
        .acting_as(&admin)
        .json(json!({ "require_password": false, "current_password": "wrong-password" }))
        .await
        .assert_invalid(&["current_password"]);

    assert!(Settings::current().await?.password_protected);

    Ok(())
}

#[laravel::test]
async fn changing_the_password_needs_the_current_password(app: Application) -> laravel::Result<()> {
    app.put("/settings/security")
        .json(json!({
            "require_password": true,
            "password": "a-long-password",
            "password_confirmation": "a-long-password",
        }))
        .await
        .assert_redirect();
    let admin = admin::ensure_admin().await?;
    let new_password = json!({
        "require_password": true,
        "password": "another-long-password",
        "password_confirmation": "another-long-password",
    });

    app.put("/settings/security")
        .acting_as(&admin)
        .json(new_password.clone())
        .await
        .assert_invalid(&["current_password"]);

    let mut wrong = new_password.clone();
    wrong["current_password"] = json!("wrong-password");
    app.put("/settings/security")
        .acting_as(&admin)
        .json(wrong)
        .await
        .assert_invalid(&["current_password"]);

    let mut right = new_password;
    right["current_password"] = json!("a-long-password");
    app.put("/settings/security")
        .acting_as(&admin)
        .json(right)
        .await
        .assert_redirect();

    app.post("/login")
        .form([("password", "a-long-password")])
        .await
        .assert_guest();
    app.post("/login")
        .form([("password", "another-long-password")])
        .await
        .assert_authenticated();

    Ok(())
}

#[laravel::test]
async fn new_devices_start_in_the_default_timezone(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;
    let existing = Device::factory().create().await?;

    app.put("/settings/general")
        .json(json!({ "timezone": "Europe/Vienna" }))
        .await
        .assert_redirect();

    app.get("/api/setup")
        .header("id", "AA:BB:CC:DD:EE:FF")
        .await
        .assert_ok();

    let device = Device::first_where(Device::mac_address.eq("AA:BB:CC:DD:EE:FF"))
        .await?
        .unwrap();
    assert_eq!(device.timezone, "Europe/Vienna");
    assert_eq!(Device::find(existing.id).await?.unwrap().timezone, "UTC");

    Ok(())
}
