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

impl ModelsWire {
    fn into_cards(self) -> Vec<ModelCard> {
        let mut cards = if self.models.is_empty() {
            self.data
        } else {
            self.models
        };
        for card in &mut cards {
            if card.name.is_empty() {
                card.name = card.id.clone().unwrap_or_default();
            }
        }
        cards
    }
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
        Ok(wire.into_cards())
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
        let cards = typesafe.into_cards();
        assert_eq!(cards[0].name, "jev");
        assert_eq!(cards[0].description, "decision");

        let subq: ModelsWire = serde_json::from_str(
            r#"{"object":"list","data":[{"id":"subq-snap-1.3","name":"SubQ Snap 1.3"},{"id":"clef-flash"}]}"#,
        )
        .unwrap();
        let cards = subq.into_cards();
        assert_eq!(cards[0].name, "SubQ Snap 1.3");
        assert_eq!(cards[1].name, "clef-flash");
    }
}
