//! Calls the live https://test.servicestack.net Services with the sync client:
//!
//! ```bash
//! cargo run --example hello_blocking --features blocking
//! ```

use serde::{Deserialize, Serialize};
use servicestack::blocking::JsonServiceClient;
use servicestack::{IRequest, IReturn};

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

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = JsonServiceClient::new("https://test.servicestack.net");

    let res = client.send(&Hello {
        name: "World".to_string(),
    })?;
    println!("{}", res.result);

    Ok(())
}
