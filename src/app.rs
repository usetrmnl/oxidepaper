use laravel::foundation::ApplicationBuilder;
use laravel::head::{Head, Icon, ImageType};
use laravel::{Application, inertia, model};

use crate::config::services::Proxies;
use crate::http::middleware::{HandleInertiaRequests, ensure_setup_completed, log_in_admin};
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
            auth.tokens().prefix("op_");
        })
        .with_head(|head, _| {
            head.defaults(
                Head::new()
                    .theme_color("#f8654b")
                    .icon(Icon::new("/favicon.ico").sizes("32x32"))
                    .icon(Icon::new("/favicon.svg").mime(ImageType::Svg))
                    .apple_touch_icon(Icon::new("/apple-touch-icon.png").sizes("180x180"))
                    .manifest("/site.webmanifest"),
            );
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, config| {
            if let Some(proxies) = config
                .section::<Proxies>()
                .trusted
                .as_ref()
                .filter(|proxies| !proxies.is_empty())
            {
                middleware.trust_proxies(proxies.clone());
            }

            middleware.web(|web| {
                web.append(log_in_admin)
                    .append(ensure_setup_completed)
                    .append(inertia::middleware(HandleInertiaRequests));
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
