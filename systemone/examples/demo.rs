//! Hosted TypeSafe JEV, the default dialect (`POST /v1/systemone`).
//!
//! ```sh
//! TYPESAFE_API_KEY=... cargo run --example demo -p systemone
//! ```

use std::collections::BTreeMap;

use systemone::{Client, Error, SystemOneRequest, choice, noul, score};

#[tokio::main]
async fn main() {
    if let Err(err) = run().await {
        eprintln!("error: {err}");
        std::process::exit(1);
    }
}

async fn run() -> Result<(), Error> {
    let client = Client::builder().build()?;

    let models: Vec<_> = client
        .models()
        .list()
        .await?
        .into_iter()
        .map(|m| m.name)
        .collect();
    println!("available models: {}", models.join(", "));

    let ticket = serde_json::json!({
        "subject": "Charged twice this month",
        "body": "Hi, I see two charges of $49 on my card for August. I only have one \
                 account. Please fix this ASAP, I'm pretty frustrated.",
    });

    let mut questions = BTreeMap::new();
    questions.insert(
        "is_billing".to_string(),
        noul("Is this ticket about billing?".into(), None),
    );
    questions.insert(
        "sentiment".to_string(),
        choice(
            "What is the customer's tone?".into(),
            [("calm", None), ("frustrated", None), ("angry", None)],
        ),
    );
    questions.insert(
        "urgency".to_string(),
        score(
            "How urgent is this ticket?".into(),
            vec![
                "can wait".into(),
                "this week".into(),
                "today".into(),
                "right now".into(),
            ],
        )?,
    );

    let result = client
        .system_one_raw(SystemOneRequest {
            state: ticket,
            images: Vec::new(),
            questions,
            model: None,
        })
        .await?;

    println!("model: {}", result.model);
    for (name, answer) in &result.answers {
        println!("{name}: {answer:?}");
    }
    println!(
        "tokens: {} in / {} out",
        result.usage.input_tokens, result.usage.output_tokens
    );
    Ok(())
}
