use std::net::IpAddr;

/// The address devices are told to use, from `APP_URL`.
pub fn app_url() -> String {
    laravel::config().app.url.clone()
}

/// Whether `APP_URL` points at this machine only, which a TRMNL on the network can't reach.
pub fn is_local() -> bool {
    is_local_url(&app_url())
}

/// Whether `APP_URL` uses HTTPS.
pub fn is_https() -> bool {
    app_url()
        .get(..8)
        .is_some_and(|scheme| scheme.eq_ignore_ascii_case("https://"))
}

fn is_local_url(url: &str) -> bool {
    let authority = url.split_once("://").map_or(url, |(_, rest)| rest);
    let authority = authority.split(['/', '?', '#']).next().unwrap_or_default();
    let host = match authority.strip_prefix('[') {
        Some(bracketed) => bracketed.split(']').next().unwrap_or_default(),
        None => authority.split(':').next().unwrap_or_default(),
    }
    .to_ascii_lowercase();

    host == "localhost"
        || host.ends_with(".localhost")
        || host
            .parse::<IpAddr>()
            .is_ok_and(|ip| ip.is_loopback() || ip.is_unspecified())
}

#[cfg(test)]
mod tests {
    use super::is_local_url;

    #[test]
    fn loopback_addresses_are_local() {
        for url in [
            "http://localhost:8000",
            "http://LOCALHOST",
            "http://app.localhost/",
            "http://127.0.0.1:8000",
            "http://0.0.0.0:8000",
            "http://[::1]:8000",
        ] {
            assert!(is_local_url(url), "{url}");
        }
    }

    #[test]
    fn network_addresses_are_not_local() {
        for url in [
            "http://raspberrypi.local:8000",
            "http://192.168.1.10:8000",
            "https://oxidepaper.example.com",
            "http://[fe80::1]:8000",
        ] {
            assert!(!is_local_url(url), "{url}");
        }
    }
}
