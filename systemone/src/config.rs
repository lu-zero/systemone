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
}

pub(crate) const DEFAULT_BASE_URL: &str = "https://api.typesafe.ai";
pub(crate) const DEFAULT_MODEL: &str = "jev-latest";
const SUBQ_BASE_URL: &str = "https://api.subq.ai";
const SUBQ_MODEL: &str = "subq-snap-latest";
pub(crate) const DEFAULT_TIMEOUT: Duration = Duration::from_secs(10);

/// Hosted API a [`ClientBuilder`] targets when nothing overrides it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Provider {
    #[default]
    TypeSafe,
    Subq,
}

impl Provider {
    fn key_env(self) -> &'static str {
        match self {
            Self::TypeSafe => Env::API_KEY,
            Self::Subq => Env::SUBQ_API_KEY,
        }
    }

    fn base_url(self) -> &'static str {
        match self {
            Self::TypeSafe => DEFAULT_BASE_URL,
            Self::Subq => SUBQ_BASE_URL,
        }
    }

    fn model(self) -> &'static str {
        match self {
            Self::TypeSafe => DEFAULT_MODEL,
            Self::Subq => SUBQ_MODEL,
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
    /// API key; falls back to `TYPESAFE_API_KEY`.
    pub fn api_key(mut self, api_key: impl Into<String>) -> Self {
        self.api_key = Some(api_key.into());
        self
    }

    /// API root; falls back to `TYPESAFE_BASE_URL`, then `https://api.typesafe.ai`.
    pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = Some(base_url.into());
        self
    }

    /// Default model; falls back to `TYPESAFE_DEFAULT_MODEL`, then `jev-latest`.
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

    /// Resolve configuration and build the client.
    ///
    /// # Errors
    /// Returns [`Error::MissingApiKey`] if no API key was set and the selected
    /// provider's key variable is unset.
    pub fn build(self) -> Result<Client, Error> {
        let provider = self.provider;
        let api_key = self
            .api_key
            .or_else(|| read_env(provider.key_env()))
            .ok_or(Error::MissingApiKey(provider.key_env()))?;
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
    fn subq_preset_selects_the_subq_profile() {
        let builder = ClientBuilder::default().subq();
        assert_eq!(builder.provider, Provider::Subq);
        assert_eq!(builder.provider.key_env(), Env::SUBQ_API_KEY);
        assert_eq!(builder.provider.base_url(), "https://api.subq.ai");
        assert_eq!(builder.provider.model(), "subq-snap-latest");
    }
}
