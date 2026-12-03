use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::User;

/// The account trmnlp shows after `trmnlp login`, in the shape of TRMNL's Account API.
pub async fn show(Authenticated(user): Authenticated<User>) -> Json<Value> {
    let (first_name, last_name) = user.name.split_once(' ').unwrap_or((&user.name, ""));

    Json(json!({
        "data": {
            "id": user.id,
            "name": user.name,
            "email": user.email,
            "first_name": first_name,
            "last_name": last_name,
            "locale": laravel::config().app.locale,
            "time_zone": "UTC",
            "time_zone_iana": "UTC",
            "utc_offset": 0,
        }
    }))
}
