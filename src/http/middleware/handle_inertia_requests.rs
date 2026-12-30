use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use crate::actions::{admin, server_url};

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        Ok(props! {
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            can_log_out => admin::password_required().await?,
        })
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        // Browsers only offer Web Crypto over HTTPS; without it, Inertia's page visits never finish.
        config.encrypt_history(server_url::is_https())
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
