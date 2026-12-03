use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Settings, SetupStep, User};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    // User::factory().count(10).create().await?;

    create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

    Ok(())
}

/// Marks the setup assistant as completed, as on an installation that is already set up.
#[seeder]
pub async fn setup_completed() -> laravel::Result<()> {
    let mut settings = Settings::current().await?;
    for step in SetupStep::ALL {
        settings.complete_setup_step(step).await?;
    }

    Ok(())
}
