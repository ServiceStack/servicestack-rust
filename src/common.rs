//! Internals shared by the async and blocking clients.

use crate::error::{Error, Result, WebServiceException};
use crate::traits::IRequest;
use crate::url::{append_dto_query_string, combine_with, has_request_body, to_absolute_url};
use crate::{types::ResponseStatus, DEFAULT_BASE_PATH};
use serde::de::DeserializeOwned;
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

/// Credentials and tokens, shared behind a lock so Requests sent through a
/// `&self` client can refresh an expired Bearer Token.
#[derive(Debug, Default, Clone)]
pub(crate) struct AuthState {
    pub bearer_token: Option<String>,
    pub refresh_token: Option<String>,
    pub user_name: Option<String>,
    pub password: Option<String>,
}

/// Client configuration shared by the async and blocking clients.
#[derive(Debug, Clone)]
pub(crate) struct ClientCore {
    pub base_url: String,
    pub reply_base_url: String,
    pub oneway_base_url: String,
    pub headers: HashMap<String, String>,
    pub user_agent: Option<String>,
    pub refresh_token_uri: Option<String>,
    pub auth: Arc<RwLock<AuthState>>,
}

impl ClientCore {
    pub fn new(base_url: &str) -> Self {
        let mut core = Self {
            base_url: base_url.trim_end_matches('/').to_string(),
            reply_base_url: String::new(),
            oneway_base_url: String::new(),
            headers: HashMap::new(),
            user_agent: None,
            refresh_token_uri: None,
            auth: Arc::new(RwLock::new(AuthState::default())),
        };
        core.set_base_path(DEFAULT_BASE_PATH);
        core
    }

    pub fn set_base_path(&mut self, base_path: &str) {
        if base_path.is_empty() {
            self.reply_base_url = combine_with(&self.base_url, "json/reply");
            self.oneway_base_url = combine_with(&self.base_url, "json/oneway");
        } else {
            self.reply_base_url = combine_with(&self.base_url, base_path);
            self.oneway_base_url = combine_with(&self.base_url, base_path);
        }
    }

    pub fn to_absolute_url(&self, path_or_url: &str) -> String {
        to_absolute_url(&self.base_url, path_or_url)
    }

    /// The URL a Request DTO is sent to, appending the populated DTO properties
    /// to the QueryString for Requests without a Body.
    pub fn create_url_from_dto<T: IRequest>(&self, method: &str, request: &T) -> Result<String> {
        let url = combine_with(&self.reply_base_url, T::NAME);
        if has_request_body(method) {
            Ok(url)
        } else {
            append_dto_query_string(&url, request)
        }
    }

    /// The URL multiple Request DTOs of the same Type are sent to.
    pub fn batch_url<T: IRequest>(&self) -> String {
        combine_with(&self.reply_base_url, &format!("{}[]", T::NAME))
    }

    /// The one-way URL a Request DTO is sent to.
    pub fn oneway_url<T: IRequest>(&self) -> String {
        combine_with(&self.oneway_base_url, T::NAME)
    }

    /// The URL used to fetch a new Access Token from the Refresh Token.
    pub fn access_token_url(&self) -> String {
        match &self.refresh_token_uri {
            Some(uri) => self.to_absolute_url(uri),
            None => combine_with(&self.reply_base_url, "GetAccessToken"),
        }
    }

    pub fn bearer_token(&self) -> Option<String> {
        self.auth.read().unwrap().bearer_token.clone()
    }

    pub fn refresh_token(&self) -> Option<String> {
        self.auth.read().unwrap().refresh_token.clone()
    }

    pub fn set_bearer_token(&self, token: Option<String>) {
        self.auth.write().unwrap().bearer_token = token;
    }

    pub fn set_refresh_token(&self, token: Option<String>) {
        self.auth.write().unwrap().refresh_token = token;
    }

    pub fn set_credentials(&self, user_name: Option<String>, password: Option<String>) {
        let mut auth = self.auth.write().unwrap();
        auth.user_name = user_name;
        auth.password = password;
    }

    /// The Authorization header to send with each Request, if any.
    pub fn auth_header(&self) -> Option<String> {
        let auth = self.auth.read().unwrap();
        if let Some(token) = &auth.bearer_token {
            return Some(format!("Bearer {token}"));
        }
        if auth.user_name.is_some() || auth.password.is_some() {
            let credentials = format!(
                "{}:{}",
                auth.user_name.clone().unwrap_or_default(),
                auth.password.clone().unwrap_or_default()
            );
            use base64::Engine;
            let encoded = base64::engine::general_purpose::STANDARD.encode(credentials);
            return Some(format!("Basic {encoded}"));
        }
        None
    }
}

/// Deserializes a Response Body, treating an empty Body as an empty Response.
pub(crate) fn deserialize_response<R: DeserializeOwned>(body: &str) -> Result<R> {
    let json = body.trim();
    if json.is_empty() {
        return serde_json::from_str::<R>("null")
            .or_else(|_| serde_json::from_str::<R>("{}"))
            .map_err(Error::from);
    }
    serde_json::from_str::<R>(json).map_err(Error::from)
}

/// Converts an error Response into an [`Error`].
pub(crate) fn to_error(status_code: u16, status_description: &str, body: &str) -> Error {
    Error::from(WebServiceException::from_response(
        status_code,
        status_description,
        body,
    ))
}

/// Converts an [`Error`] into the [`ResponseStatus`] returned by `api()`.
pub(crate) fn to_error_status(error: &Error) -> ResponseStatus {
    error.to_response_status()
}
