use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

/// How OxidePaper is deployed; the Docker image sets `docker`.
#[derive(Debug, Clone, Section)]
pub struct Deploy {
    #[env("DEPLOY_VARIANT")]
    pub variant: Option<String>,
}

impl Deploy {
    pub fn is_docker(&self) -> bool {
        self.variant.as_deref() == Some("docker")
    }
}

#[derive(Debug, Clone, Section)]
pub struct Trmnl {
    /// Where the recipe catalog and recipe archives are fetched from.
    #[env("TRMNL_BASE_URL", default = "https://trmnl.com")]
    pub base_url: String,
    #[env("TRMNL_LIQUID_PATH", default = "/usr/local/bin/trmnl-liquid-cli")]
    pub liquid_path: String,
}

#[derive(Debug, Clone, Section)]
pub struct Chrome {
    /// Containers without unprivileged user namespaces can't start Chrome's sandbox.
    #[env("CHROME_NO_SANDBOX", default = false)]
    pub no_sandbox: bool,
}

/// The external runner (bnussbau/byos-transform-runner) that executes recipe transforms.
#[derive(Debug, Clone, Section)]
pub struct Transform {
    /// Without a runner URL, transforms are disabled.
    #[env("TRANSFORM_RUNNER_URL")]
    pub runner_url: Option<String>,
    #[env("TRANSFORM_RUNNER_TOKEN")]
    pub runner_token: Option<String>,
    #[env("TRANSFORM_TIMEOUT_SECONDS", default = 5)]
    pub timeout_seconds: u64,
}

/// The reverse proxies whose `X-Forwarded-*` headers name the client, such as `*` or `172.16.0.0/12`.
#[derive(Debug, Clone, Section)]
pub struct Proxies {
    #[env("TRUSTED_PROXIES", separator = ",")]
    pub trusted: Option<Vec<String>>,
}
