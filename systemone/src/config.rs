use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::Duration;

use systemone_core::{Dialect, RetryPolicy};

use crate::client::Client;
use crate::error::Error;

/// Environment variable names read by [`ClientBuilder::build`].
pub struct Env;

impl Env {
    /// Required API key; read by default and by [`ClientBuilder::typesafe`].
    pub const API_KEY: &'static str = "TYPESAFE_API_KEY";
    /// API root; overrides the selected provider's host.
    pub const BASE_URL: &'static str = "TYPESAFE_BASE_URL";
    /// Default model name; overrides the selected provider's model.
    pub const DEFAULT_MODEL: &'static str = "TYPESAFE_DEFAULT_MODEL";
    /// API key read by [`ClientBuilder::subq`].
    pub const SUBQ_API_KEY: &'static str = "SUBQ_API_KEY";
    /// API key read by [`ClientBuilder::regolo`].
    pub const REGOLO_API_KEY: &'static str = "REGOLO_API_KEY";
    /// API token read by [`ClientBuilder::cloudflare`].
    pub const CLOUDFLARE_API_TOKEN: &'static str = "CLOUDFLARE_API_TOKEN";
    /// Fallback API token for [`ClientBuilder::cloudflare`].
    pub const CLOUDFLARE_AUTH_TOKEN: &'static str = "CLOUDFLARE_AUTH_TOKEN";
}

pub(crate) const DEFAULT_BASE_URL: &str = "https://api.typesafe.ai";
pub(crate) const DEFAULT_MODEL: &str = "jev-latest";
const SUBQ_BASE_URL: &str = "https://api.subq.ai";
const SUBQ_MODEL: &str = "subq-snap-latest";
const REGOLO_BASE_URL: &str = "https://api.regolo.ai";
const REGOLO_MODEL: &str = "clef-flash";
const CLOUDFLARE_BASE_URL: &str = "https://api.cloudflare.com";
const CLOUDFLARE_MODEL: &str = "clef";
pub(crate) const DEFAULT_TIMEOUT: Duration = Duration::from_secs(10);

/// Hosted API a [`ClientBuilder`] targets when nothing overrides it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) enum Provider {
    #[default]
    TypeSafe,
    Subq,
    Regolo,
    Cloudflare {
        account_id: String,
    },
}

impl Provider {
    fn key_envs(&self) -> &'static [&'static str] {
        match self {
            Self::TypeSafe => &[Env::API_KEY],
            Self::Subq => &[Env::SUBQ_API_KEY],
            Self::Regolo => &[Env::REGOLO_API_KEY],
            Self::Cloudflare { .. } => &[Env::CLOUDFLARE_API_TOKEN, Env::CLOUDFLARE_AUTH_TOKEN],
        }
    }

    fn base_url(&self) -> &'static str {
        match self {
            Self::TypeSafe => DEFAULT_BASE_URL,
            Self::Subq => SUBQ_BASE_URL,
            Self::Regolo => REGOLO_BASE_URL,
            Self::Cloudflare { .. } => CLOUDFLARE_BASE_URL,
        }
    }

    fn model(&self) -> &'static str {
        match self {
            Self::TypeSafe => DEFAULT_MODEL,
            Self::Subq => SUBQ_MODEL,
            Self::Regolo => REGOLO_MODEL,
            Self::Cloudflare { .. } => CLOUDFLARE_MODEL,
        }
    }
}

fn read_env(name: &str) -> Option<String> {
    std::env::var(name)
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

/// Builds a [`Client`]. Explicit values take precedence over environment variables, then
/// SDK defaults.
#[derive(Debug, Default)]
pub struct ClientBuilder {
    api_key: Option<String>,
    base_url: Option<String>,
    default_model: Option<String>,
    timeout: Option<Duration>,
    retry: Option<RetryPolicy>,
    default_headers: BTreeMap<String, String>,
    dialect: Dialect,
    provider: Provider,
}

impl ClientBuilder {
    /// API key; falls back to the selected provider's key variable.
    pub fn api_key(mut self, api_key: impl Into<String>) -> Self {
        self.api_key = Some(api_key.into());
        self
    }

    /// API root; falls back to `TYPESAFE_BASE_URL`, then the provider's host.
    pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = Some(base_url.into());
        self
    }

    /// Default model; falls back to `TYPESAFE_DEFAULT_MODEL`, then the provider's model.
    pub fn default_model(mut self, model: impl Into<String>) -> Self {
        self.default_model = Some(model.into());
        self
    }

    /// Timeout per attempt, without a total retry budget. Default: 10s.
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    /// Retry policy override. Default: [`RetryPolicy::default`].
    pub fn retry(mut self, retry: RetryPolicy) -> Self {
        self.retry = Some(retry);
        self
    }

    /// Add a header sent with every request.
    pub fn header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.default_headers.insert(name.into(), value.into());
        self
    }

    /// Decision API to post questions to. Default: [`Dialect::SystemOne`].
    pub fn dialect(mut self, dialect: Dialect) -> Self {
        self.dialect = dialect;
        self
    }

    /// Target SubQ: read `SUBQ_API_KEY`, defaulting to `https://api.subq.ai` and
    /// `subq-snap-latest`.
    pub fn subq(mut self) -> Self {
        self.provider = Provider::Subq;
        self
    }

    /// Target TypeSafe, the default: read `TYPESAFE_API_KEY`, defaulting to
    /// `https://api.typesafe.ai` and `jev-latest`.
    pub fn typesafe(mut self) -> Self {
        self.provider = Provider::TypeSafe;
        self
    }

    /// Target Regolo: read `REGOLO_API_KEY`, defaulting to `https://api.regolo.ai`
    /// and `clef-flash`.
    pub fn regolo(mut self) -> Self {
        self.provider = Provider::Regolo;
        self
    }

    /// Target Cloudflare Workers AI: read `CLOUDFLARE_API_TOKEN` (or
    /// `CLOUDFLARE_AUTH_TOKEN`), posting to the `@cf/cloudflare` model run endpoint
    /// for `account_id`, defaulting to `clef`.
    pub fn cloudflare(mut self, account_id: impl Into<String>) -> Self {
        self.provider = Provider::Cloudflare {
            account_id: account_id.into(),
        };
        self
    }

    /// Resolve configuration and build the client.
    ///
    /// # Errors
    /// Returns [`Error::MissingApiKey`] if no API key was set and none of the
    /// selected provider's key variables is set.
    pub fn build(self) -> Result<Client, Error> {
        let provider = self.provider;
        let key_envs = provider.key_envs();
        let api_key = self
            .api_key
            .or_else(|| key_envs.iter().find_map(|name| read_env(name)))
            .ok_or(Error::MissingApiKey(key_envs[0]))?;
        let base_url = self
            .base_url
            .or_else(|| read_env(Env::BASE_URL))
            .unwrap_or_else(|| provider.base_url().to_string());
        let base_url = base_url.trim_end_matches('/').to_string();
        let default_model = self
            .default_model
            .or_else(|| read_env(Env::DEFAULT_MODEL))
            .unwrap_or_else(|| provider.model().to_string());

        Ok(Client {
            api_key,
            base_url,
            default_model,
            timeout: self.timeout.unwrap_or(DEFAULT_TIMEOUT),
            retry: self.retry.unwrap_or_default(),
            default_headers: self.default_headers,
            dialect: self.dialect,
            provider,
            http: http_client()?,
            rng: Mutex::new(fastrand::Rng::with_seed(fastrand::u64(..))),
        })
    }
}

fn http_client() -> Result<reqwest::Client, Error> {
    // A 3xx must not replay the bearer token onto another origin.
    reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|err| Error::connection(&err))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_api_key_without_env_is_an_error() {
        // SAFETY: no other test in this binary reads the environment.
        unsafe { std::env::remove_var(Env::API_KEY) };
        let err = ClientBuilder::default().build().unwrap_err();
        assert!(matches!(err, Error::MissingApiKey(Env::API_KEY)));
    }

    #[test]
    fn base_url_trims_trailing_slashes() {
        let client = ClientBuilder::default()
            .api_key("k")
            .base_url("https://example.com///")
            .build()
            .unwrap();
        assert_eq!(client.base_url, "https://example.com");
    }

    #[test]
    fn provider_presets_select_their_profile() {
        let subq = ClientBuilder::default().subq();
        assert_eq!(subq.provider.key_envs(), &[Env::SUBQ_API_KEY]);
        assert_eq!(subq.provider.base_url(), "https://api.subq.ai");
        assert_eq!(subq.provider.model(), "subq-snap-latest");

        let regolo = ClientBuilder::default().regolo();
        assert_eq!(regolo.provider.key_envs(), &[Env::REGOLO_API_KEY]);
        assert_eq!(regolo.provider.base_url(), "https://api.regolo.ai");
        assert_eq!(regolo.provider.model(), "clef-flash");

        let cloudflare = ClientBuilder::default().cloudflare("abc");
        assert_eq!(
            cloudflare.provider.key_envs(),
            &[Env::CLOUDFLARE_API_TOKEN, Env::CLOUDFLARE_AUTH_TOKEN]
        );
        assert_eq!(cloudflare.provider.base_url(), "https://api.cloudflare.com");
        assert_eq!(cloudflare.provider.model(), "clef");
        assert_eq!(
            cloudflare.provider,
            Provider::Cloudflare {
                account_id: "abc".into()
            }
        );
    }
}
