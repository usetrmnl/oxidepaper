use laravel::auth::Authenticate;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use laravel::rate_limit::Limit;
use serde_json::json;

use crate::http::handlers::{byos, trmnlp};

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    // Setup runs once per device, so it stays tight even for several devices behind one home router.
    route
        .get("/setup", byos::setup::show)
        .middleware(Throttle::per_minute(3).and(Limit::per_hour(10)).bucket("device-setup"));
    // Devices behind one home router share an address, so these allow far more than a single device needs.
    route
        .get("/display", byos::display::show)
        .middleware(Throttle::per_minute(60).bucket("device-display"));
    route
        .post("/log", byos::logs::store)
        .middleware(Throttle::per_minute(30).bucket("device-log"));

    route
        .middleware(Authenticate)
        .middleware(Throttle::per_minute(120).bucket("trmnlp"))
        .group(|route| {
            route.get("/me", trmnlp::accounts::show);
            route.get("/plugin_settings", trmnlp::plugin_settings::index);
            route.post("/plugin_settings", trmnlp::plugin_settings::store);
            route.delete("/plugin_settings/{screen:trmnlp_id}", trmnlp::plugin_settings::destroy);
            route.get("/plugin_settings/{screen:trmnlp_id}/archive", trmnlp::archives::show);
            route.post("/plugin_settings/{trmnlp_id}/archive", trmnlp::archives::store);
        });
}
