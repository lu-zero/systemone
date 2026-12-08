use http::Method;
use serde::Deserialize;

use systemone_core::ModelCard;

use crate::client::Client;
use crate::error::Error;

/// Response body for `GET /v1/models`: TypeSafe lists `models`, SubQ and other
/// OpenAI-compatible hosts list `data`.
#[derive(Debug, Deserialize)]
struct ModelsWire {
    #[serde(default)]
    models: Vec<ModelCard>,
    #[serde(default)]
    data: Vec<ModelCard>,
}

/// Access to the models API resource, borrowed from [`Client::models`].
pub struct Models<'a> {
    client: &'a Client,
}

impl<'a> Models<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// List the models available to the account.
    pub async fn list(&self) -> Result<Vec<ModelCard>, Error> {
        let wire: ModelsWire = self
            .client
            .request(Method::GET, "/v1/models", None::<&()>)
            .await?;
        Ok(if wire.models.is_empty() {
            wire.data
        } else {
            wire.models
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_models_from_either_list_shape() {
        let typesafe: ModelsWire = serde_json::from_str(
            r#"{"models":[{"name":"jev","description":"decision","release_date":"2026-01-01"}]}"#,
        )
        .unwrap();
        assert_eq!(typesafe.models[0].name, "jev");
        assert!(typesafe.data.is_empty());

        let subq: ModelsWire = serde_json::from_str(
            r#"{"object":"list","data":[{"id":"subq-snap-1.3","name":"SubQ Snap 1.3","owned_by":"subquadratic"}]}"#,
        )
        .unwrap();
        assert!(subq.models.is_empty());
        assert_eq!(subq.data[0].id.as_deref(), Some("subq-snap-1.3"));
    }
}
