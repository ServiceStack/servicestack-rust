//! Calls the live https://test.servicestack.net Services with the async client:
//!
//! ```bash
//! cargo run --example hello
//! ```

use serde::{Deserialize, Serialize};
use servicestack::{IRequest, IReturn, JsonServiceClient, ResponseStatus};

// DTOs of the remote API, normally generated with:
//   npx get-dtos rust https://test.servicestack.net

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(default, rename_all = "camelCase")]
struct Hello {
    name: String,
}

impl IRequest for Hello {
    const NAME: &'static str = "Hello";
    const VERB: &'static str = servicestack::HTTP_GET;
}
impl IReturn for Hello {
    type Response = HelloResponse;
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(default, rename_all = "camelCase")]
struct HelloResponse {
    result: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(default, rename_all = "camelCase")]
struct ThrowValidation {
    age: i32,
    email: String,
}

impl IRequest for ThrowValidation {
    const NAME: &'static str = "ThrowValidation";
    const VERB: &'static str = servicestack::HTTP_POST;
}
impl IReturn for ThrowValidation {
    type Response = ThrowValidationResponse;
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(default, rename_all = "camelCase")]
struct ThrowValidationResponse {
    age: i32,
    email: String,
    response_status: Option<ResponseStatus>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(default, rename_all = "camelCase")]
struct HelloSecure {
    name: String,
}

impl IRequest for HelloSecure {
    const NAME: &'static str = "HelloSecure";
    const VERB: &'static str = servicestack::HTTP_GET;
}
impl IReturn for HelloSecure {
    type Response = HelloResponse;
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = JsonServiceClient::new("https://test.servicestack.net");

    // Typed API Request, res is a HelloResponse
    let res = client
        .send(&Hello {
            name: "World".to_string(),
        })
        .await?;
    println!("send: {}", res.result);

    // Batched Requests
    let responses = client
        .send_all(&[
            Hello {
                name: "A".to_string(),
            },
            Hello {
                name: "B".to_string(),
            },
        ])
        .await?;
    for response in responses {
        println!("send_all: {}", response.result);
    }

    // Structured validation errors
    if let Err(err) = client.send(&ThrowValidation::default()).await {
        println!(
            "ThrowValidation: {} {}",
            err.status_code().unwrap_or_default(),
            err.error_message().unwrap_or_default()
        );
        if let Some(status) = err.response_status() {
            for field_error in &status.errors {
                println!("  {}: {}", field_error.field_name, field_error.message);
            }
        }
    }

    // Authenticated Requests
    client.authenticate("test", "test").await?;
    let secure = client
        .send(&HelloSecure {
            name: "World".to_string(),
        })
        .await?;
    println!("HelloSecure: {}", secure.result);

    Ok(())
}
