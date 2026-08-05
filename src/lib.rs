//! Typed Rust Client Library for consuming [ServiceStack](https://servicestack.net) APIs.
//!
//! Generate typed DTOs for a remote ServiceStack API with
//! [get-dtos](https://www.npmjs.com/package/get-dtos):
//!
//! ```bash
//! npx get-dtos rust https://blazor-vue.web-templates.io
//! ```
//!
//! Then send them with the client, which infers each API's Response Type from
//! its Request DTO:
//!
//! ```no_run
//! use servicestack::JsonServiceClient;
//! # use servicestack::{IRequest, IReturn};
//! # use serde::{Serialize, Deserialize};
//! # #[derive(Serialize, Default)] struct Hello { name: String }
//! # #[derive(Deserialize, Default)] struct HelloResponse { result: String }
//! # impl IRequest for Hello { const NAME: &'static str = "Hello"; const VERB: &'static str = "GET"; }
//! # impl IReturn for Hello { type Response = HelloResponse; }
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let client = JsonServiceClient::new("https://blazor-vue.web-templates.io");
//!
//!     let res = client.send(&Hello { name: "World".to_string() }).await?;
//!     println!("{}", res.result);
//!     Ok(())
//! }
//! ```
//!
//! Enable the `blocking` feature for a sync client in [`blocking`], for CLIs and
//! scripts that don't have an async runtime.

#![cfg_attr(docsrs, feature(doc_cfg))]
#![warn(missing_docs)]

pub mod client;
pub mod error;
pub mod traits;
pub mod types;
pub mod url;

mod common;

#[cfg(feature = "blocking")]
#[cfg_attr(docsrs, doc(cfg(feature = "blocking")))]
pub mod blocking;

pub use client::JsonServiceClient;
pub use error::{Error, Result, WebServiceException};
pub use traits::{IRequest, IReturn, IReturnVoid};
pub use types::*;

#[cfg(feature = "multipart")]
#[cfg_attr(docsrs, doc(cfg(feature = "multipart")))]
pub use client::UploadFile;

/// HTTP GET Method
pub const HTTP_GET: &str = "GET";
/// HTTP POST Method
pub const HTTP_POST: &str = "POST";
/// HTTP PUT Method
pub const HTTP_PUT: &str = "PUT";
/// HTTP PATCH Method
pub const HTTP_PATCH: &str = "PATCH";
/// HTTP DELETE Method
pub const HTTP_DELETE: &str = "DELETE";
/// HTTP OPTIONS Method
pub const HTTP_OPTIONS: &str = "OPTIONS";
/// HTTP HEAD Method
pub const HTTP_HEAD: &str = "HEAD";

/// The base path of ServiceStack's pre-defined /api route, e.g. /api/{RequestDto}
pub const DEFAULT_BASE_PATH: &str = "api";

/// JSON Content-Type
pub const MIME_TYPE_JSON: &str = "application/json";

/// Either the typed Response of a successful API Request or the structured
/// [`ResponseStatus`] error of a failed one, returned by
/// [`JsonServiceClient::api`](client::JsonServiceClient::api).
#[derive(Debug, Clone, PartialEq)]
pub struct ApiResult<T> {
    /// The typed Response of a successful API Request
    pub response: Option<T>,
    /// The structured error of a failed API Request
    pub error: Option<ResponseStatus>,
}

impl<T> ApiResult<T> {
    /// Creates a successful result.
    pub fn ok(response: T) -> Self {
        Self {
            response: Some(response),
            error: None,
        }
    }

    /// Creates a failed result.
    pub fn error(error: ResponseStatus) -> Self {
        Self {
            response: None,
            error: Some(error),
        }
    }

    /// Whether the API Request succeeded.
    pub fn succeeded(&self) -> bool {
        self.error.is_none()
    }

    /// Whether the API Request failed.
    pub fn failed(&self) -> bool {
        self.error.is_some()
    }

    /// The `ErrorCode` of a failed API Request.
    pub fn error_code(&self) -> Option<&str> {
        self.error.as_ref().map(|x| x.error_code.as_str())
    }

    /// The error message of a failed API Request.
    pub fn error_message(&self) -> Option<&str> {
        self.error.as_ref().map(|x| x.message.as_str())
    }

    /// The validation error message for `field_name`, if it has one.
    pub fn field_error(&self, field_name: &str) -> Option<&str> {
        self.error.as_ref().and_then(|x| x.field_error(field_name))
    }

    /// The typed Response of a successful API Request.
    pub fn response(&self) -> Option<&T> {
        self.response.as_ref()
    }

    /// Converts this result into a [`Result`].
    #[allow(clippy::result_large_err)]
    pub fn into_result(self) -> std::result::Result<T, ResponseStatus> {
        match (self.response, self.error) {
            (Some(response), None) => Ok(response),
            (_, Some(error)) => Err(error),
            (None, None) => Err(ResponseStatus {
                error_code: "NoResponse".to_string(),
                message: "No Response was returned".to_string(),
                ..Default::default()
            }),
        }
    }
}
