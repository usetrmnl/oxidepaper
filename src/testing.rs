use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// Create a fresh application for tests, reading `.env.testing` or `.env` with the overrides below.
pub fn create() -> Application {
    configure().create()
}

/// A test application that has already been through the setup assistant.
pub fn configure() -> ApplicationBuilder {
    configure_fresh().seed(crate::seeders::setup_completed)
}

/// A set-up test application whose admin must log in with `secret-password`.
pub fn configure_with_password() -> ApplicationBuilder {
    configure().seed(password_protected_admin)
}

async fn password_protected_admin() -> laravel::Result<()> {
    laravel::model::create!(crate::models::User::factory() {
        name: "Admin",
        email: "admin@oxidepaper.local",
        password: "secret-password",
    })
    .await?;
    crate::models::Settings::current()
        .await?
        .set_password_protected(true)
        .await
}

/// A test application for a fresh installation, before the setup assistant has run.
pub fn configure_fresh() -> ApplicationBuilder {
    // Tests never need Chrome or ImageMagick...
    epaper_pipeline::EpaperPipeline::fake(None);

    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("APP_URL", "http://oxidepaper.test"),
            ("APP_DEBUG", "true"),
            ("BCRYPT_ROUNDS", "4"),
            ("BROADCAST_CONNECTION", "discard"),
            ("CACHE_STORE", "memory"),
            ("FEATURE_STORE", "memory"),
            ("INERTIA_SSR", "false"),
            ("MAIL_MAILER", "log"),
            ("OTEL_SDK_DISABLED", "true"),
            ("QUEUE_CONNECTION", "sync"),
            ("SEARCH_ENGINE", "database"),
            ("SESSION_DRIVER", "memory"),
            ("SMS_SENDER", "log"),
            ("TRANSFORM_RUNNER_URL", "http://transform.test"),
            ("WORKFLOW_STORE", "memory"),
        ])
        .refresh_database()
}

/// A trmnlp recipe archive with the given `settings.yml` and `full.liquid`, as TRMNL and trmnlp send them.
pub fn recipe_archive(settings_yaml: &str, full_liquid: &str) -> Vec<u8> {
    recipe_archive_with(&[("settings.yml", settings_yaml), ("full.liquid", full_liquid)])
}

/// A trmnlp recipe archive with the given files in its `src/` folder.
pub fn recipe_archive_with(files: &[(&str, &str)]) -> Vec<u8> {
    use std::io::{Cursor, Write};

    use zip::write::{SimpleFileOptions, ZipWriter};

    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, contents) in files {
        zip.start_file(format!("src/{name}"), SimpleFileOptions::default())
            .unwrap();
        zip.write_all(contents.as_bytes()).unwrap();
    }

    zip.finish().unwrap().into_inner()
}
