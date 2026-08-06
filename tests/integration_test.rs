//! Integration tests against the live <https://test.servicestack.net> Services:
//!
//! ```bash
//! cargo test --all-features -- --ignored
//! ```
//!
//! Use SERVICESTACK_TEST_URL to run them against a different ServiceStack instance.

mod dtos;

use dtos::*;
use servicestack::JsonServiceClient;

fn test_url() -> String {
    std::env::var("SERVICESTACK_TEST_URL")
        .unwrap_or_else(|_| "https://test.servicestack.net".to_string())
}

#[tokio::test]
#[ignore = "integration test, run with --ignored"]
async fn sends_typed_request() {
    let client = JsonServiceClient::new(&test_url());
    let res = client
        .send(&Hello {
            name: "World".to_string(),
            title: "Mr".to_string(),
        })
        .await
        .expect("Hello failed");

    assert_eq!(res.result, "Hello, Mr. World!");
}

#[tokio::test]
#[ignore = "integration test, run with --ignored"]
async fn returns_validation_errors() {
    let client = JsonServiceClient::new(&test_url());
    let err = client
        .send(&ThrowValidation::default())
        .await
        .expect_err("expected validation errors");

    assert_eq!(err.status_code(), Some(400));
    assert!(err.is_validation_error());
    assert!(err
        .field_error("Age")
        .unwrap_or_default()
        .contains("must be between 1 and 120"));
    assert!(err.field_error("Email").is_some());
}

#[tokio::test]
#[ignore = "integration test, run with --ignored"]
async fn returns_error_status_codes() {
    let client = JsonServiceClient::new(&test_url());
    let err = client
        .send(&ThrowType {
            r#type: "NotFound".to_string(),
            message: "Not Here".to_string(),
        })
        .await
        .expect_err("expected an error");

    assert!(err.is_not_found());
    assert_eq!(err.error_code(), Some("NotFound"));
    assert_eq!(err.error_message(), Some("Not Here"));
}

#[tokio::test]
#[ignore = "integration test, run with --ignored"]
async fn requires_authentication() {
    let client = JsonServiceClient::new(&test_url());
    let api = client
        .api(&HelloSecure {
            name: "World".to_string(),
        })
        .await;

    assert!(api.failed());
    assert_eq!(api.error_code(), Some("Unauthorized"));
}

#[tokio::test]
#[ignore = "integration test, run with --ignored"]
async fn authenticates_then_calls_secure_service() {
    let client = JsonServiceClient::new(&test_url());
    let auth = client
        .authenticate("test", "test")
        .await
        .expect("authenticate failed");
    assert_eq!(auth.user_name, "test");

    // The authenticated Session is maintained in the client's cookie jar
    let res = client
        .send(&HelloSecure {
            name: "World".to_string(),
        })
        .await
        .expect("HelloSecure failed");

    assert_eq!(res.result, "Hello, World!");
}

#[tokio::test]
#[ignore = "integration test, run with --ignored"]
async fn sends_batched_requests() {
    let client = JsonServiceClient::new(&test_url());
    let responses = client
        .send_all(&[
            Hello {
                name: "A".to_string(),
                title: "Mr".to_string(),
            },
            Hello {
                name: "B".to_string(),
                title: "Ms".to_string(),
            },
        ])
        .await
        .expect("send_all failed");

    assert_eq!(responses.len(), 2);
    assert_eq!(responses[0].result, "Hello, Mr. A!");
    assert_eq!(responses[1].result, "Hello, Ms. B!");
}

#[tokio::test]
#[ignore = "integration test, run with --ignored"]
async fn sends_request_to_custom_route() {
    let client = JsonServiceClient::new(&test_url());
    let res: HelloResponse = client
        .get_url("/hello/World")
        .await
        .expect("get_url failed");

    assert_eq!(res.result, "Hello, World!");
}

#[cfg(feature = "blocking")]
#[test]
#[ignore = "integration test, run with --ignored"]
fn blocking_client_sends_typed_request() {
    let client = servicestack::blocking::JsonServiceClient::new(&test_url());
    let res = client
        .send(&Hello {
            name: "World".to_string(),
            title: "Mr".to_string(),
        })
        .expect("Hello failed");

    assert_eq!(res.result, "Hello, Mr. World!");
}

#[tokio::test]
#[ignore = "integration test, run with --ignored"]
async fn on_authentication_required_authenticates_and_retries() {
    let client = JsonServiceClient::new(&test_url());

    let mut client = client;
    client.set_on_authentication_required(|client| {
        Box::pin(async move {
            client.authenticate("test", "test").await?;
            Ok(())
        })
    });

    // HelloSecure returns 401 until the callback signs in, then it's retried
    let res = client
        .send(&HelloSecure {
            name: "World".to_string(),
        })
        .await
        .expect("HelloSecure failed");

    assert_eq!(res.result, "Hello, World!");
}

// ── AI Chat ──

/// Model the ChatCompletion integration test uses, available on test.servicestack.net
const CHAT_MODEL: &str = "openai/gpt-oss-120b";

/// Sends a Request to ServiceStack AI Chat's OpenAI-compatible ChatCompletion API
#[tokio::test]
#[ignore = "integration test, run with --ignored"]
async fn sends_chat_completion() {
    let client = JsonServiceClient::new(&test_url());

    // The ChatCompletion API requires an authenticated User
    client
        .authenticate("test", "test")
        .await
        .expect("authenticate failed");

    let request = ChatCompletion {
        model: CHAT_MODEL.to_string(),
        messages: vec![AiMessage {
            role: "user".to_string(),
            // Content parts are polymorphic, e.g. text, image_url or input_audio
            content: Some(vec![serde_json::to_value(AiTextContent {
                ai_content: AiContent {
                    r#type: "text".to_string(),
                },
                text: "Capital of France? Answer in 3 words".to_string(),
            })
            .unwrap()]),
            ..Default::default()
        }],
        ..Default::default()
    };

    let res = match client.send(&request).await {
        Ok(res) => res,
        Err(err) => {
            // A shared LLM can be rate limited or temporarily unavailable
            if matches!(err.status_code(), Some(429 | 502 | 503 | 504)) {
                eprintln!("skipping, ChatCompletion unavailable: {err}");
                return;
            }
            panic!("ChatCompletion failed: {err}");
        }
    };

    assert!(!res.choices.is_empty(), "got no choices: {res:?}");
    assert!(
        !res.choices[0].message.content.is_empty(),
        "got an empty message: {res:?}"
    );
    assert_eq!(res.model, CHAT_MODEL);
}
