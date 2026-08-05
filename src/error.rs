//! Errors returned by failed API Requests.

use crate::types::{ResponseError, ResponseStatus};
use serde::Deserialize;
use std::fmt;

/// Result of an API Request.
pub type Result<T> = std::result::Result<T, Error>;

/// Errors returned by failed API Requests.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The API returned an error Response
    #[error(transparent)]
    Api(Box<WebServiceException>),

    /// The Request could not be sent, e.g. a connection, DNS or timeout error
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),

    /// The Request DTO could not be serialized or the Response deserialized
    #[error("Serialization failed: {0}")]
    Serialization(#[from] serde_json::Error),
}

impl From<WebServiceException> for Error {
    fn from(error: WebServiceException) -> Self {
        Error::Api(Box::new(error))
    }
}

impl Error {
    /// The HTTP Status Code of a failed API Request, if the Server returned one.
    pub fn status_code(&self) -> Option<u16> {
        match self {
            Error::Api(ex) => Some(ex.status_code),
            Error::Http(err) => err.status().map(|x| x.as_u16()),
            _ => None,
        }
    }

    /// The structured error of a failed API Request, if the Server returned one.
    pub fn response_status(&self) -> Option<&ResponseStatus> {
        match self {
            Error::Api(ex) => ex.response_status.as_ref(),
            _ => None,
        }
    }

    /// The `ErrorCode` of a failed API Request, e.g. "NotFound".
    pub fn error_code(&self) -> Option<&str> {
        self.response_status().map(|x| x.error_code.as_str())
    }

    /// The error message of a failed API Request.
    pub fn error_message(&self) -> Option<&str> {
        self.response_status().map(|x| x.message.as_str())
    }

    /// The validation error message for `field_name`, if it has one.
    pub fn field_error(&self, field_name: &str) -> Option<&str> {
        self.response_status()
            .and_then(|x| x.field_error(field_name))
    }

    /// Whether the Request requires Authentication (401).
    pub fn is_unauthorized(&self) -> bool {
        self.status_code() == Some(401)
    }

    /// Whether the User was denied access to the Request (403).
    pub fn is_forbidden(&self) -> bool {
        self.status_code() == Some(403)
    }

    /// Whether the Request returned 404 NotFound.
    pub fn is_not_found(&self) -> bool {
        self.status_code() == Some(404)
    }

    /// Whether the Response contains field validation errors.
    pub fn is_validation_error(&self) -> bool {
        self.response_status()
            .map(|x| !x.errors.is_empty())
            .unwrap_or(false)
    }

    /// Converts this error into the `ResponseStatus` returned in [`crate::ApiResult`].
    pub fn to_response_status(&self) -> ResponseStatus {
        match self {
            Error::Api(ex) => ex
                .response_status
                .clone()
                .unwrap_or_else(|| ResponseStatus {
                    error_code: ex.status_description.clone(),
                    message: ex.to_string(),
                    ..Default::default()
                }),
            Error::Http(err) => ResponseStatus {
                error_code: "HttpError".to_string(),
                message: err.to_string(),
                ..Default::default()
            },
            Error::Serialization(err) => ResponseStatus {
                error_code: "SerializationException".to_string(),
                message: err.to_string(),
                ..Default::default()
            },
        }
    }
}

/// The error Response of a failed API Request, containing the HTTP Status Code
/// and the structured [`ResponseStatus`] error when the Server returned one.
#[derive(Debug, Clone)]
pub struct WebServiceException {
    /// HTTP Status Code of the error Response
    pub status_code: u16,
    /// HTTP Status Description of the error Response
    pub status_description: String,
    /// Structured error returned by the API
    pub response_status: Option<ResponseStatus>,
    /// Raw error Response Body, useful when the Service returned a non JSON error
    pub response_body: String,
}

impl WebServiceException {
    /// The `ErrorCode` of the error, e.g. "NotFound".
    pub fn error_code(&self) -> &str {
        self.response_status
            .as_ref()
            .map(|x| x.error_code.as_str())
            .unwrap_or_default()
    }

    /// The error message.
    pub fn error_message(&self) -> &str {
        self.response_status
            .as_ref()
            .map(|x| x.message.as_str())
            .unwrap_or_default()
    }

    /// Any field validation errors.
    pub fn field_errors(&self) -> &[ResponseError] {
        self.response_status
            .as_ref()
            .map(|x| x.errors.as_slice())
            .unwrap_or_default()
    }

    /// The validation error message for `field_name`, if it has one.
    pub fn field_error(&self, field_name: &str) -> Option<&str> {
        self.response_status
            .as_ref()
            .and_then(|x| x.field_error(field_name))
    }

    /// Whether the Request requires Authentication (401).
    pub fn is_unauthorized(&self) -> bool {
        self.status_code == 401
    }

    /// Whether the Request returned 404 NotFound.
    pub fn is_not_found(&self) -> bool {
        self.status_code == 404
    }

    /// Whether the Response contains field validation errors.
    pub fn is_validation_error(&self) -> bool {
        !self.field_errors().is_empty()
    }

    /// Creates a `WebServiceException` from an error Response.
    pub fn from_response(status_code: u16, status_description: &str, body: &str) -> Self {
        #[derive(Deserialize)]
        struct ErrorResponse {
            #[serde(rename = "responseStatus")]
            response_status: Option<ResponseStatus>,
        }

        let response_status = serde_json::from_str::<ErrorResponse>(body)
            .ok()
            .and_then(|x| x.response_status)
            // Fallback for Services that return a bare ResponseStatus
            .or_else(|| {
                serde_json::from_str::<ResponseStatus>(body)
                    .ok()
                    .filter(|x| !x.error_code.is_empty() || !x.message.is_empty())
            })
            .or_else(|| {
                Some(ResponseStatus {
                    error_code: status_description.to_string(),
                    message: status_description.to_string(),
                    ..Default::default()
                })
            });

        Self {
            status_code,
            status_description: status_description.to_string(),
            response_status,
            response_body: body.to_string(),
        }
    }
}

impl fmt::Display for WebServiceException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = self.error_message();
        let message = if message.is_empty() {
            self.status_description.as_str()
        } else {
            message
        };
        let error_code = self.error_code();
        if !error_code.is_empty() && error_code != message {
            write!(f, "{} {}: {}", self.status_code, error_code, message)
        } else {
            write!(f, "{} {}", self.status_code, message)
        }
    }
}

impl std::error::Error for WebServiceException {}
