//! Unit tests for the sync client, served by a mock HTTP Server.
#![cfg(feature = "blocking")]

mod dtos;

use dtos::*;
use servicestack::blocking::JsonServiceClient;
use servicestack::QueryDb;

#[test]
fn sends_get_request_in_query_string() {
    let mut server = mockito::Server::new();
    let mock = server
        .mock("GET", "/api/HelloGet?id=1")
        .with_status(200)
        .with_body(r#"{"result":"Hello, World!"}"#)
        .create();

    let client = JsonServiceClient::new(&server.url());
    let res = client
        .send(&HelloGet { id: 1 })
        .expect("send failed");

    assert_eq!(res.result, "Hello, World!");
    mock.assert();
}

#[test]
fn sends_post_request_in_json_body() {
    let mut server = mockito::Server::new();
    let mock = server
        .mock("POST", "/api/Hello")
        .match_body(r#"{"name":"World","title":"Mr"}"#)
        .with_status(200)
        .with_body(r#"{"result":"Hello, World!"}"#)
        .create();

    let client = JsonServiceClient::new(&server.url());
    let res = client
        .send(&Hello {
            name: "World".to_string(),
            title: "Mr".to_string(),
        })
        .expect("send failed");

    assert_eq!(res.result, "Hello, World!");
    mock.assert();
}

#[test]
fn infers_generic_query_response() {
    let mut server = mockito::Server::new();
    server
        .mock("GET", mockito::Matcher::Any)
        .with_status(200)
        .with_body(r#"{"offset":0,"total":1,"results":[{"id":1,"name":"First Booking"}]}"#)
        .create();

    let client = JsonServiceClient::new(&server.url());
    let res = client
        .send(&QueryBookings {
            query_db: QueryDb {
                take: Some(5),
                ..Default::default()
            },
            ..Default::default()
        })
        .expect("send failed");

    assert_eq!(res.results[0].name, "First Booking");
}

#[test]
fn sends_void_request() {
    let mut server = mockito::Server::new();
    let mock = server
        .mock("DELETE", "/api/DeleteBooking?id=1")
        .with_status(200)
        .with_body("")
        .create();

    let client = JsonServiceClient::new(&server.url());
    client
        .send_void(&DeleteBooking { id: 1 })
        .expect("send_void failed");

    mock.assert();
}

#[test]
fn returns_structured_error() {
    let mut server = mockito::Server::new();
    server
        .mock("POST", mockito::Matcher::Any)
        .with_status(400)
        .with_body(
            r#"{"responseStatus":{"errorCode":"NotEmpty","message":"'Name' must not be empty.","errors":[{"errorCode":"NotEmpty","fieldName":"Name","message":"'Name' must not be empty."}]}}"#,
        )
        .create();

    let client = JsonServiceClient::new(&server.url());
    let err = client
        .send(&Hello::default())
        .expect_err("expected an error");

    assert_eq!(err.status_code(), Some(400));
    assert_eq!(err.error_code(), Some("NotEmpty"));
    assert_eq!(err.field_error("name"), Some("'Name' must not be empty."));
    assert!(err.is_validation_error());
}

#[test]
fn api_returns_error_status_instead_of_error() {
    let mut server = mockito::Server::new();
    server
        .mock("POST", mockito::Matcher::Any)
        .with_status(400)
        .with_body(
            r#"{"responseStatus":{"errorCode":"NotEmpty","message":"'Name' must not be empty."}}"#,
        )
        .create();

    let client = JsonServiceClient::new(&server.url());
    let api = client.api(&Hello::default());

    assert!(api.failed());
    assert_eq!(api.error_code(), Some("NotEmpty"));
}

#[test]
fn sends_bearer_token() {
    let mut server = mockito::Server::new();
    let mock = server
        .mock("POST", mockito::Matcher::Any)
        .match_header("authorization", "Bearer TOKEN")
        .with_status(200)
        .with_body(r#"{"result":"ok"}"#)
        .create();

    let mut client = JsonServiceClient::new(&server.url());
    client.set_bearer_token("TOKEN");
    client.send(&Hello::default()).expect("send failed");

    mock.assert();
}

#[test]
fn refreshes_bearer_token_and_retries() {
    let mut server = mockito::Server::new();

    let unauthorized = server
        .mock("POST", mockito::Matcher::Any)
        .match_header("authorization", mockito::Matcher::Missing)
        .with_status(401)
        .with_body(r#"{"responseStatus":{"errorCode":"Unauthorized"}}"#)
        .expect(1)
        .create();

    let get_access_token = server
        .mock("POST", "/api/GetAccessToken")
        .with_status(200)
        .with_body(r#"{"accessToken":"NEW_TOKEN"}"#)
        .expect(1)
        .create();

    let authorized = server
        .mock("POST", mockito::Matcher::Any)
        .match_header("authorization", "Bearer NEW_TOKEN")
        .with_status(200)
        .with_body(r#"{"result":"Hello, World!"}"#)
        .expect(1)
        .create();

    let mut client = JsonServiceClient::new(&server.url());
    client.set_refresh_token("REFRESH_TOKEN");
    let res = client.send(&Hello::default()).expect("send failed");

    assert_eq!(res.result, "Hello, World!");
    assert_eq!(client.bearer_token().as_deref(), Some("NEW_TOKEN"));
    unauthorized.assert();
    get_access_token.assert();
    authorized.assert();
}

#[test]
fn sends_batched_requests() {
    let mut server = mockito::Server::new();
    let mock = server
        .mock("POST", "/api/Hello[]")
        .with_status(200)
        .with_body(r#"[{"result":"Hello, A!"},{"result":"Hello, B!"}]"#)
        .create();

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
        .expect("send_all failed");

    assert_eq!(responses.len(), 2);
    mock.assert();
}

#[test]
fn sends_requests_to_custom_urls() {
    let mut server = mockito::Server::new();
    server
        .mock("GET", "/hello/World")
        .with_status(200)
        .with_body(r#"{"result":"Hello, World!"}"#)
        .create();

    let client = JsonServiceClient::new(&server.url());
    let res: HelloResponse = client.get_url("/hello/World").expect("get_url failed");

    assert_eq!(res.result, "Hello, World!");
}
