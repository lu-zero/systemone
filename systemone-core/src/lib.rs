#![no_std]

extern crate alloc;

use alloc::string::String;

mod criteria;
pub mod dialect;
mod error;
mod questions;
mod retry;
mod types;

pub use criteria::{ChoiceCriteria, choice_typed};
pub use dialect::Dialect;
pub use error::Error;
pub use questions::{choice, noul, score};
pub use retry::RetryPolicy;
pub use types::{
    Answer, ChoiceResponse, EntryType, Image, NoulCriteria, NoulResponse, Question, Questions,
    ScoreResponse, SystemOneRequest, SystemOneResult, Usage,
};

/// Hosted model metadata, as returned by `GET /v1/models`.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct ModelCard {
    /// Model ID on hosts that list one separately, such as SubQ; `None` on TypeSafe.
    #[serde(default)]
    pub id: Option<String>,
    /// Human-readable name; `Client::models` falls back to `id` when a host omits it.
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub release_date: String,
    /// Organization that owns the model, on OpenAI-compatible hosts.
    #[serde(default)]
    pub owned_by: Option<String>,
}
