//! Unit tests for the async client, served by a mock HTTP Server.

mod dtos;

use dtos::*;
use servicestack::{JsonServiceClient, QueryDb};

fn error_body(error_code: &str, message: &str) -> String {
    format!(
        r#"{{"responseStatus":{{"errorCode":"{error_code}","message":"{message}","errors":[{{"errorCode":"{error_code}","fieldName":"Name","message":"{message}"}}]}}}}"#
    )
}

#[tokio::test]
async fn sends_get_request_in_query_string() {
    let mut server = mockito::Server::new_async().await;
    let mock = server
        .mock("GET", "/api/HelloGet?id=1")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"result":"Hello, World!"}"#)
        .create_async()
        .await;

    let client = JsonServiceClient::new(&server.url());
    let res = client
        .send(&HelloGet { id: 1 })
        .await
        .expect("send failed");

    assert_eq!(res.result, "Hello, World!");
    mock.assert_async().await;
}

#[tokio::test]
async fn sends_post_request_in_json_body() {
    let mut server = mockito::Server::new_async().await;
    let mock = server
        .mock("POST", "/api/Hello")
        .match_header("content-type", "application/json")
        .match_body(r#"{"name":"World","title":"Mr"}"#)
        .with_status(200)
        .with_body(r#"{"result":"Hello, World!"}"#)
        .create_async()
        .await;

    let client = JsonServiceClient::new(&server.url());
    let res = client
        .send(&Hello {
            name: "World".to_string(),
            title: "Mr".to_string(),
        })
        .await
        .expect("send failed");

    assert_eq!(res.result, "Hello, World!");
    mock.assert_async().await;
}

#[tokio::test]
async fn infers_generic_query_response() {
    let mut server = mockito::Server::new_async().await;
    let mock = server
        .mock(
            "GET",
            mockito::Matcher::Regex(r"/api/QueryBookings.*".into()),
        )
        .with_status(200)
        .with_body(r#"{"offset":0,"total":1,"results":[{"id":1,"name":"First Booking"}]}"#)
        .create_async()
        .await;

    let client = JsonServiceClient::new(&server.url());
    let res = client
        .send(&QueryBookings {
            query_db: QueryDb {
                take: Some(5),
                ..Default::default()
            },
            ..Default::default()
        })
        .await
        .expect("send failed");

    assert_eq!(res.total, 1);
    assert_eq!(res.results.len(), 1);
    assert_eq!(res.results[0].name, "First Booking");
    mock.assert_async().await;
}

#[tokio::test]
async fn flattens_inherited_query_params_into_query_string() {
    let mut server = mockito::Server::new_async().await;
    let mock = server
        .mock("GET", "/api/QueryBookings")
        .match_query(mockito::Matcher::AllOf(vec![
            mockito::Matcher::UrlEncoded("skip".into(), "5".into()),
            mockito::Matcher::UrlEncoded("take".into(), "10".into()),
            mockito::Matcher::UrlEncoded("orderBy".into(), "id".into()),
        ]))
        .with_status(200)
        .with_body(r#"{"offset":0,"total":0,"results":[]}"#)
        .create_async()
        .await;

    let client = JsonServiceClient::new(&server.url());
    client
        .send(&QueryBookings {
            query_db: QueryDb {
                skip: Some(5),
                take: Some(10),
                order_by: Some("id".to_string()),
                ..Default::default()
            },
            ..Default::default()
        })
        .await
        .expect("send failed");

    mock.assert_async().await;
}

#[tokio::test]
async fn sends_void_request() {
    let mut server = mockito::Server::new_async().await;
    let mock = server
        .mock("DELETE", "/api/DeleteBooking?id=1")
        .with_status(200)
        .with_body("")
        .create_async()
        .await;

    let client = JsonServiceClient::new(&server.url());
    client
        .send_void(&DeleteBooking { id: 1 })
        .await
        .expect("send_void failed");

    mock.assert_async().await;
}

#[tokio::test]
async fn returns_structured_error() {
    let mut server = mockito::Server::new_async().await;
    server
        .mock("POST", mockito::Matcher::Any)
        .with_status(400)
        .with_body(error_body("NotEmpty", "'Name' must not be empty."))
        .create_async()
        .await;

    let client = JsonServiceClient::new(&server.url());
    let err = client
        .send(&Hello::default())
        .await
        .expect_err("expected an error");

    assert_eq!(err.status_code(), Some(400));
    assert_eq!(err.error_code(), Some("NotEmpty"));
    assert_eq!(err.error_message(), Some("'Name' must not be empty."));
    assert_eq!(err.field_error("name"), Some("'Name' must not be empty."));
    assert!(err.is_validation_error());
    assert!(!err.is_unauthorized());
}

#[tokio::test]
async fn returns_error_for_non_json_error_response() {
    let mut server = mockito::Server::new_async().await;
    server
        .mock("POST", mockito::Matcher::Any)
        .with_status(404)
        .with_body("<html>Not Found</html>")
        .create_async()
        .await;

    let client = JsonServiceClient::new(&server.url());
    let err = client
        .send(&Hello::default())
        .await
        .expect_err("expected an error");

    assert!(err.is_not_found());
    assert!(err.to_string().contains("404"));
}

#[tokio::test]
async fn api_returns_error_status_instead_of_error() {
    let mut server = mockito::Server::new_async().await;
    server
        .mock("POST", mockito::Matcher::Any)
        .with_status(400)
        .with_body(error_body("NotEmpty", "'Name' must not be empty."))
        .create_async()
        .await;

    let client = JsonServiceClient::new(&server.url());
    let api = client.api(&Hello::default()).await;

    assert!(api.failed());
    assert_eq!(api.error_code(), Some("NotEmpty"));
    assert_eq!(api.field_error("Name"), Some("'Name' must not be empty."));
}

#[tokio::test]
async fn api_returns_typed_response() {
    let mut server = mockito::Server::new_async().await;
    server
        .mock("POST", mockito::Matcher::Any)
        .with_status(200)
        .with_body(r#"{"result":"Hello, World!"}"#)
        .create_async()
        .await;

    let client = JsonServiceClient::new(&server.url());
    let api = client
        .api(&Hello {
            name: "World".to_string(),
            ..Default::default()
        })
        .await;

    assert!(api.succeeded());
    assert_eq!(api.response().unwrap().result, "Hello, World!");
    assert_eq!(api.field_error("Name"), None);
}

#[tokio::test]
async fn sends_bearer_token_and_basic_auth() {
    let mut server = mockito::Server::new_async().await;
    let bearer = server
        .mock("POST", mockito::Matcher::Any)
        .match_header("authorization", "Bearer TOKEN")
        .with_status(200)
        .with_body(r#"{"result":"ok"}"#)
        .create_async()
        .await;

    let mut client = JsonServiceClient::new(&server.url());
    client.set_bearer_token("TOKEN");
    client.send(&Hello::default()).await.expect("send failed");
    bearer.assert_async().await;

    let basic = server
        .mock("POST", mockito::Matcher::Any)
        .match_header("authorization", "Basic dXNlcjpwYXNz")
        .with_status(200)
        .with_body(r#"{"result":"ok"}"#)
        .create_async()
        .await;

    let mut client = JsonServiceClient::new(&server.url());
    client.set_credentials("user", "pass");
    client.send(&Hello::default()).await.expect("send failed");
    basic.assert_async().await;
}

#[tokio::test]
async fn sends_custom_headers() {
    let mut server = mockito::Server::new_async().await;
    let mock = server
        .mock("POST", mockito::Matcher::Any)
        .match_header("x-api-key", "KEY")
        .with_status(200)
        .with_body(r#"{"result":"ok"}"#)
        .create_async()
        .await;

    let mut client = JsonServiceClient::new(&server.url());
    client.set_header("X-Api-Key", "KEY");
    client.send(&Hello::default()).await.expect("send failed");

    mock.assert_async().await;
}

#[tokio::test]
async fn refreshes_bearer_token_and_retries() {
    let mut server = mockito::Server::new_async().await;

    let unauthorized = server
        .mock("POST", mockito::Matcher::Any)
        .match_header("authorization", mockito::Matcher::Missing)
        .with_status(401)
        .with_body(error_body("Unauthorized", "Unauthorized"))
        .expect(1)
        .create_async()
        .await;

    let get_access_token = server
        .mock("POST", "/api/GetAccessToken")
        .with_status(200)
        .with_body(r#"{"accessToken":"NEW_TOKEN"}"#)
        .expect(1)
        .create_async()
        .await;

    let authorized = server
        .mock("POST", mockito::Matcher::Any)
        .match_header("authorization", "Bearer NEW_TOKEN")
        .with_status(200)
        .with_body(r#"{"result":"Hello, World!"}"#)
        .expect(1)
        .create_async()
        .await;

    let mut client = JsonServiceClient::new(&server.url());
    client.set_refresh_token("REFRESH_TOKEN");

    let res = client
        .send(&Hello {
            name: "World".to_string(),
            ..Default::default()
        })
        .await
        .expect("send failed");

    assert_eq!(res.result, "Hello, World!");
    assert_eq!(client.bearer_token().as_deref(), Some("NEW_TOKEN"));
    unauthorized.assert_async().await;
    get_access_token.assert_async().await;
    authorized.assert_async().await;
}

#[tokio::test]
async fn unauthorized_without_refresh_token_returns_error() {
    let mut server = mockito::Server::new_async().await;
    let mock = server
        .mock("POST", mockito::Matcher::Any)
        .with_status(401)
        .with_body(error_body("Unauthorized", "Unauthorized"))
        .expect(1)
        .create_async()
        .await;

    let client = JsonServiceClient::new(&server.url());
    let err = client
        .send(&Hello::default())
        .await
        .expect_err("expected an error");

    assert!(err.is_unauthorized());
    mock.assert_async().await;
}

#[tokio::test]
async fn sends_batched_requests() {
    let mut server = mockito::Server::new_async().await;
    let mock = server
        .mock("POST", "/api/Hello[]")
        .match_body(r#"[{"name":"A","title":""},{"name":"B","title":""}]"#)
        .with_status(200)
        .with_body(r#"[{"result":"Hello, A!"},{"result":"Hello, B!"}]"#)
        .create_async()
        .await;

    let client = JsonServiceClient::new(&server.url());
    let responses = client
        .send_all(&[
            Hello {
                name: "A".to_string(),
                ..Default::default()
            },
            Hello {
                name: "B".to_string(),
                ..Default::default()
            },
        ])
        .await
        .expect("send_all failed");

    assert_eq!(responses.len(), 2);
    assert_eq!(responses[1].result, "Hello, B!");
    mock.assert_async().await;
}

#[tokio::test]
async fn publishes_one_way_request() {
    let mut server = mockito::Server::new_async().await;
    let mock = server
        .mock("POST", "/api/HelloVoid")
        .with_status(200)
        .with_body("")
        .create_async()
        .await;

    let client = JsonServiceClient::new(&server.url());
    client
        .publish(&HelloVoid {
            name: "World".to_string(),
        })
        .await
        .expect("publish failed");

    mock.assert_async().await;
}

#[tokio::test]
async fn sends_requests_to_custom_urls() {
    let mut server = mockito::Server::new_async().await;
    let mock = server
        .mock("GET", "/hello/World")
        .with_status(200)
        .with_body(r#"{"result":"Hello, World!"}"#)
        .create_async()
        .await;

    let client = JsonServiceClient::new(&server.url());
    let res: HelloResponse = client
        .get_url("/hello/World")
        .await
        .expect("get_url failed");

    assert_eq!(res.result, "Hello, World!");
    mock.assert_async().await;
}

#[tokio::test]
async fn returns_raw_response_body() {
    let mut server = mockito::Server::new_async().await;
    server
        .mock("GET", "/text")
        .with_status(200)
        .with_body("plain text")
        .create_async()
        .await;

    let client = JsonServiceClient::new(&server.url());
    let text = client
        .get_url_string("/text")
        .await
        .expect("get_url_string failed");

    assert_eq!(text, "plain text");
}

#[tokio::test]
async fn authenticates_and_uses_returned_tokens() {
    let mut server = mockito::Server::new_async().await;
    server
        .mock("POST", "/api/Authenticate")
        .with_status(200)
        .with_body(r#"{"userName":"user","bearerToken":"BEARER","refreshToken":"REFRESH"}"#)
        .create_async()
        .await;

    let client = JsonServiceClient::new(&server.url());
    let res = client
        .authenticate("user", "pass")
        .await
        .expect("authenticate failed");

    assert_eq!(res.user_name, "user");
    assert_eq!(client.bearer_token().as_deref(), Some("BEARER"));
}

#[tokio::test]
async fn configures_base_paths() {
    let client = JsonServiceClient::new("https://example.org/");
    assert_eq!(client.reply_base_url(), "https://example.org/api");

    let client = JsonServiceClient::new_json_service_client("https://example.org");
    assert_eq!(client.reply_base_url(), "https://example.org/json/reply");

    let mut client = JsonServiceClient::new("https://example.org");
    client.set_base_path("custom/api");
    assert_eq!(client.reply_base_url(), "https://example.org/custom/api");
}

#[tokio::test]
async fn returns_error_for_invalid_json_response() {
    let mut server = mockito::Server::new_async().await;
    server
        .mock("POST", mockito::Matcher::Any)
        .with_status(200)
        .with_body("<html>not json</html>")
        .create_async()
        .await;

    let client = JsonServiceClient::new(&server.url());
    let err = client
        .send(&Hello::default())
        .await
        .expect_err("expected an error");

    assert!(matches!(err, servicestack::Error::Serialization(_)));
}

#[tokio::test]
async fn returns_error_for_connection_failure() {
    let client = JsonServiceClient::new("http://127.0.0.1:1");
    let err = client
        .send(&Hello::default())
        .await
        .expect_err("expected an error");

    assert!(matches!(err, servicestack::Error::Http(_)));
}

#[tokio::test]
async fn on_authentication_required_retries_once() {
    let mut server = mockito::Server::new_async().await;

    let unauthorized = server
        .mock("POST", mockito::Matcher::Any)
        .match_header("authorization", mockito::Matcher::Missing)
        .with_status(401)
        .with_body(error_body("Unauthorized", "Unauthorized"))
        .expect(1)
        .create_async()
        .await;

    let authorized = server
        .mock("POST", mockito::Matcher::Any)
        .match_header("authorization", "Bearer TOKEN")
        .with_status(200)
        .with_body(r#"{"result":"Authenticated"}"#)
        .expect(1)
        .create_async()
        .await;

    let mut client = JsonServiceClient::new(&server.url());
    client.set_on_authentication_required(|mut client| {
        Box::pin(async move {
            client.set_bearer_token("TOKEN");
            Ok(())
        })
    });

    let res = client.send(&Hello::default()).await.expect("send failed");

    assert_eq!(res.result, "Authenticated");
    unauthorized.assert_async().await;
    authorized.assert_async().await;
}

#[tokio::test]
async fn on_authentication_required_failure_returns_original_401() {
    let mut server = mockito::Server::new_async().await;
    server
        .mock("POST", mockito::Matcher::Any)
        .with_status(401)
        .with_body(error_body("Unauthorized", "Unauthorized"))
        .create_async()
        .await;

    let mut client = JsonServiceClient::new(&server.url());
    client.set_on_authentication_required(|_client| {
        Box::pin(async move {
            Err(servicestack::Error::Serialization(
                serde_json::from_str::<i32>("not json").unwrap_err(),
            ))
        })
    });

    let err = client
        .send(&Hello::default())
        .await
        .expect_err("expected an error");

    assert!(err.is_unauthorized());
}

#[tokio::test]
async fn refresh_token_takes_precedence_over_callback() {
    let mut server = mockito::Server::new_async().await;

    server
        .mock("POST", mockito::Matcher::Any)
        .match_header("authorization", mockito::Matcher::Missing)
        .with_status(401)
        .with_body(error_body("Unauthorized", "Unauthorized"))
        .create_async()
        .await;

    let get_access_token = server
        .mock("POST", "/api/GetAccessToken")
        .with_status(200)
        .with_body(r#"{"accessToken":"REFRESHED"}"#)
        .expect(1)
        .create_async()
        .await;

    server
        .mock("POST", mockito::Matcher::Any)
        .match_header("authorization", "Bearer REFRESHED")
        .with_status(200)
        .with_body(r#"{"result":"Hello, World!"}"#)
        .create_async()
        .await;

    let called = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let flag = called.clone();

    let mut client = JsonServiceClient::new(&server.url());
    client.set_refresh_token("REFRESH_TOKEN");
    client.set_on_authentication_required(move |_client| {
        let flag = flag.clone();
        Box::pin(async move {
            flag.store(true, std::sync::atomic::Ordering::SeqCst);
            Ok(())
        })
    });

    let res = client.send(&Hello::default()).await.expect("send failed");

    assert_eq!(res.result, "Hello, World!");
    assert_eq!(client.bearer_token().as_deref(), Some("REFRESHED"));
    assert!(
        !called.load(std::sync::atomic::Ordering::SeqCst),
        "expected the Refresh Token to be used instead of the callback"
    );
    get_access_token.assert_async().await;
}
