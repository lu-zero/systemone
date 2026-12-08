# systemone

[![LICENSE](https://img.shields.io/badge/license-MIT-blue.svg)](../LICENSE)
[![Crates.io](https://img.shields.io/crates/v/systemone.svg)](https://crates.io/crates/systemone)
[![Docs.rs](https://docs.rs/systemone/badge.svg)](https://docs.rs/systemone)

Rust client for the [TypeSafe AI](https://typesafe.ai) `systemone` API: send text or
structured state plus named questions, get back typed, probabilistic answers.

HTTP is [`reqwest`](https://docs.rs/reqwest) with rustls. Calls run on a [`tokio`](https://docs.rs/tokio)
runtime. Redirects are off, and each attempt uses the client's timeout. Retry backoff
sleeps with `tokio::time::sleep`. `Error::Connection` is the transport message, including
the cause chain.

The protocol types and builders (`choice`, `noul`, `score`, `ChoiceCriteria`, `RetryPolicy`,
`Dialect`, and the wire types) live in [`systemone-core`](../systemone-core) and are
re-exported here, so `use systemone::...` stays valid.

## Quickstart

Set `TYPESAFE_API_KEY` in your environment, then:

```rust
use std::collections::BTreeMap;
use systemone::{choice, Client, SystemOneRequest};

let client = Client::builder().build()?;

let mut questions = BTreeMap::new();
questions.insert(
    "category".to_string(),
    choice(
        "What is this ticket about?".into(),
        [("billing", None), ("technical", None), ("other", None)],
    ),
);

let result = client
    .system_one_raw(SystemOneRequest {
        state: "I was charged twice. Please fix this ASAP.".into(),
        images: Vec::new(),
        questions,
        model: None,
    })
    .await?;

println!("{:?}", result.answers["category"]);
```

`system_one_raw` returns answers as an untyped `BTreeMap<String, Answer>`. Deserialize
into your own type with `system_one::<YourAnswers>(request)` instead for typed fields, or
use the `systemone-macro`/`systemone-facet` crates for typed `choice` questions without
hand-writing both the labels sent to the API and the enum for the response.

`ClientBuilder::dialect(Dialect::OpenAi)` changes the path and the JSON, not the
host or the key. Set `.api_key` from `OPENAI_API_KEY`,
`.base_url("https://api.openai.com")`, and `.default_model("gpt-6-luna")`.
An unset model stays `jev-latest`. String state is sent as text. An object or
array is sent as `input_json` (OpenAI accepts an object or an array of objects).
Null, bool, and number state are sent as the text `null`, `true`, `false`, or
the number's digits. The default dialect is `POST /v1/systemone`. That is the route
[llama.cpp](https://github.com/ggml-org/llama.cpp) 0.9.0 (since 0.6.0) and
[vllm.cpp](https://github.com/mudler/vllm.cpp) serve. Neither registers
`/v1/decisions`.

| Example | What it calls |
|---------|----------------|
| `cargo run --example demo -p systemone` | Hosted TypeSafe. Needs `TYPESAFE_API_KEY`. |
| `cargo run --example local -p systemone` | `POST /v1/systemone` on `TYPESAFE_BASE_URL`, or `http://127.0.0.1:8080`. |
| `cargo run --example openai -p systemone` | OpenAI Decisions. Needs `OPENAI_API_KEY`. |

`local` does not call `GET /v1/models`. llama.cpp's list is the OpenAI shape, so
`Client::models` reads its `data` entries, but only `id`, `name`, and `owned_by`
survive the parse. Load a decision GGUF, such as Julia-1 Q8_0. A chat model returns
501. One loaded model ignores the request's `model` field.

## Configuration

`Client::builder()` resolves settings in this order: explicit builder call, then
environment variable, then the selected provider's default. Presets are `.typesafe()`
(the default), `.subq()`, `.regolo()`, and `.cloudflare(account_id)`; the last posts the
System One body to Cloudflare's `.../ai/run/@cf/cloudflare/{model}` endpoint.

| Setting | Builder method | Environment variable | Default |
|---------|-----------------|-----------------------|---------|
| Provider preset | `.typesafe()` / `.subq()` / `.regolo()` / `.cloudflare(..)` | — | TypeSafe |
| API key | `.api_key(..)` | `TYPESAFE_API_KEY` / `SUBQ_API_KEY` / `REGOLO_API_KEY` / `CLOUDFLARE_API_TOKEN` | *(required)* |
| Base URL | `.base_url(..)` | `TYPESAFE_BASE_URL` | provider host |
| Default model | `.default_model(..)` | `TYPESAFE_DEFAULT_MODEL` | provider model |
| Timeout per attempt | `.timeout(..)` | — | 10s |
| Retry policy | `.retry(..)` | — | see `RetryPolicy::default` |

`CLOUDFLARE_AUTH_TOKEN` is read when `CLOUDFLARE_API_TOKEN` is unset.

## Errors and retries

Requests are retried automatically for connection failures and for HTTP statuses in
`RetryPolicy::retryable_statuses` (408/429/5xx by default), honoring a server's
`Retry-After` header up to `RetryPolicy::max_retry_after`. Everything else — an
unretryable status, or retries exhausted — comes back as `Err(Error)`.

## License

MIT, see [`../LICENSE`](../LICENSE).
