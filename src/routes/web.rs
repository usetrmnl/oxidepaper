use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{
    api_tokens, device_approvals, device_logs, device_pairing, device_settings, devices, general_settings,
    other_sessions, pages, password_confirmations, playlist_item_order, playlist_items, recipe_catalog, recovery_codes,
    screen_duplicates, screen_fetches, screen_icons, screen_imports, screen_previews, screens, security_settings,
    sessions, setup, setup_password, setup_server_url, setup_timezone, trmnlp, two_factor, two_factor_challenges,
    two_factor_confirmations,
};
use crate::http::middleware::confirm_password_if_protected;

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
        route.get("/two-factor-challenge", two_factor_challenges::show);
        route.post("/two-factor-challenge", two_factor_challenges::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);

        route.get("/confirm-password", password_confirmations::show);
        route
            .post("/confirm-password", password_confirmations::store)
            .middleware(Throttle::per_minute(5).bucket("confirm-password"));

        route.get("/setup", setup::edit);
        route.put("/setup/password", setup_password::update);
        route.put("/setup/timezone", setup_timezone::update);
        route.put("/setup/server-url", setup_server_url::update);

        route.get("/", pages::dashboard);

        route.get("/devices", devices::index);
        route.post("/devices/pairing", device_pairing::store);
        route.delete("/devices/pairing", device_pairing::destroy);
        route.get("/devices/{device}", devices::show);
        route.delete("/devices/{device}", devices::destroy);
        route.post("/devices/{device}/approval", device_approvals::store);
        route.post("/devices/{device}/playlist-items", playlist_items::store);
        route
            .put(
                "/devices/{device}/playlist-items/{playlist_item}",
                playlist_items::update,
            )
            .scope_bindings();
        route
            .delete(
                "/devices/{device}/playlist-items/{playlist_item}",
                playlist_items::destroy,
            )
            .scope_bindings();
        route.put("/devices/{device}/playlist-order", playlist_item_order::update);
        route.get("/devices/{device}/settings", device_settings::edit);
        route.put("/devices/{device}/settings", device_settings::update);
        route.get("/devices/{device}/logs", device_logs::index);
        route.delete("/devices/{device}/logs", device_logs::destroy);

        route.get("/screens", screens::index);
        route.get("/screens/create", screens::create);
        route.post("/screens/imports", screen_imports::store);
        route.get("/screens/{screen}", screens::show);
        route.put("/screens/{screen}", screens::update);
        route.delete("/screens/{screen}", screens::destroy);
        route.post("/screens/{screen}/duplicates", screen_duplicates::store);
        route.post("/screens/{screen}/fetch", screen_fetches::store);
        route.post("/screens/{screen}/icon", screen_icons::store);
        route.post("/screens/{screen}/preview", screen_previews::store);

        route.get("/recipe-catalog", recipe_catalog::index);
        route.get("/recipe-catalog/{recipe}", recipe_catalog::show);

        route.get("/settings", async || Redirect::to("/settings/general"));
        route.get("/settings/general", general_settings::edit);
        route.put("/settings/general", general_settings::update);
        route.get("/settings/security", security_settings::edit);
        route.put("/settings/security", security_settings::update);
        route.get("/settings/api-tokens", api_tokens::index);
        route
            .post("/settings/api-tokens", api_tokens::store)
            .middleware(confirm_password_if_protected);
        route.delete("/settings/api-tokens/{token}", api_tokens::destroy);

        route.middleware(confirm_password_if_protected).group(|route| {
            route.post("/settings/two-factor", two_factor::store);
            route.delete("/settings/two-factor", two_factor::destroy);
            route.post("/settings/two-factor/confirmation", two_factor_confirmations::store);
            route.post("/settings/two-factor/recovery-codes", recovery_codes::store);
        });
        route.delete("/settings/other-sessions", other_sessions::destroy);

        // Pages trmnlp links to on the TRMNL server.
        route.get("/account", async || Redirect::to("/settings/api-tokens"));
        route.get("/playlists", async || Redirect::to("/devices"));
        route.get(
            "/plugin_settings/{screen:trmnlp_id}/edit",
            trmnlp::plugin_settings::edit,
        );
    });

    route.fallback(async || laravel::abort(404));
}
