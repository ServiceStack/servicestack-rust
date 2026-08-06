//! Sync client for consuming ServiceStack APIs, for CLIs and scripts without
//! an async runtime. Enabled with the `blocking` feature:
//!
//! ```toml
//! servicestack = { version = "0.1", features = ["blocking"] }
//! ```

use crate::common::{deserialize_response, to_error, to_error_status, ClientCore};
use crate::error::Result;
use crate::traits::{IRequest, IReturn, IReturnVoid};
use crate::types::{AuthenticateResponse, GetAccessToken};
use crate::url::{append_query_string, has_request_body};
use crate::{ApiResult, Authenticate, HTTP_DELETE, HTTP_GET, HTTP_PATCH, HTTP_POST, HTTP_PUT};
use serde::de::DeserializeOwned;
use serde::Serialize;
use std::time::Duration;

/// Callback invoked when a Request returns 401 Unauthorized, letting the client
/// re-authenticate before the Request is retried once.
pub type OnAuthenticationRequired =
    std::sync::Arc<dyn Fn(&JsonServiceClient) -> Result<()> + Send + Sync>;

/// Sync client for consuming ServiceStack APIs.
///
/// ```no_run
/// use servicestack::blocking::JsonServiceClient;
/// # use servicestack::{IRequest, IReturn};
/// # use serde::{Serialize, Deserialize};
/// # #[derive(Serialize, Default)] struct Hello { name: String }
/// # #[derive(Deserialize, Default)] struct HelloResponse { result: String }
/// # impl IRequest for Hello { const NAME: &'static str = "Hello"; const VERB: &'static str = "GET"; }
/// # impl IReturn for Hello { type Response = HelloResponse; }
///
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let client = JsonServiceClient::new("https://blazor-vue.web-templates.io");
/// let res = client.send(&Hello { name: "World".to_string() })?;
/// println!("{}", res.result);
/// # Ok(())
/// # }
/// ```
#[derive(Clone)]
pub struct JsonServiceClient {
    core: ClientCore,
    http: reqwest::blocking::Client,
    on_authentication_required: Option<OnAuthenticationRequired>,
}

impl std::fmt::Debug for JsonServiceClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("JsonServiceClient")
            .field("base_url", &self.core.base_url)
            .field(
                "on_authentication_required",
                &self.on_authentication_required.is_some(),
            )
            .finish()
    }
}

impl JsonServiceClient {
    /// Creates a client that sends Requests to ServiceStack's pre-defined /api route.
    pub fn new(base_url: &str) -> Self {
        let http = reqwest::blocking::Client::builder()
            .timeout(Duration::from_secs(60))
            .cookie_store(true)
            .build()
            .expect("failed to build reqwest client");
        Self::with_client(base_url, http)
    }

    /// Creates a client that sends Requests to ServiceStack's pre-defined
    /// /json/reply route, for older ServiceStack instances.
    pub fn new_json_service_client(base_url: &str) -> Self {
        let mut client = Self::new(base_url);
        client.set_base_path("");
        client
    }

    /// Creates a client using a pre-configured [`reqwest::blocking::Client`].
    pub fn with_client(base_url: &str, http: reqwest::blocking::Client) -> Self {
        Self {
            core: ClientCore::new(base_url),
            http,
            on_authentication_required: None,
        }
    }

    /// The Base URL of the remote ServiceStack instance.
    pub fn base_url(&self) -> &str {
        &self.core.base_url
    }

    /// The base URL Request DTOs are sent to, e.g. `https://example.org/api`
    pub fn reply_base_url(&self) -> &str {
        &self.core.reply_base_url
    }

    /// Changes the base path Request DTOs are sent to, e.g. "api".
    pub fn set_base_path(&mut self, base_path: &str) -> &mut Self {
        self.core.set_base_path(base_path);
        self
    }

    /// Sets the JWT or API Key sent in the Bearer Authorization header.
    pub fn set_bearer_token(&mut self, token: &str) -> &mut Self {
        self.core.set_bearer_token(Some(token.to_string()));
        self
    }

    /// The Bearer Token sent with each Request.
    pub fn bearer_token(&self) -> Option<String> {
        self.core.bearer_token()
    }

    /// Sets the Refresh Token used to fetch a new Bearer Token on 401 Unauthorized.
    pub fn set_refresh_token(&mut self, token: &str) -> &mut Self {
        self.core.set_refresh_token(Some(token.to_string()));
        self
    }

    /// Sets the UserName and Password sent in the HTTP Basic Auth header.
    pub fn set_credentials(&mut self, user_name: &str, password: &str) -> &mut Self {
        self.core
            .set_credentials(Some(user_name.to_string()), Some(password.to_string()));
        self
    }

    /// Sets a HTTP Header sent with each Request.
    pub fn set_header(&mut self, name: &str, value: &str) -> &mut Self {
        self.core
            .headers
            .insert(name.to_string(), value.to_string());
        self
    }

    /// Sets the User-Agent sent with each Request.
    pub fn set_user_agent(&mut self, user_agent: &str) -> &mut Self {
        self.core.user_agent = Some(user_agent.to_string());
        self
    }

    /// Sets the callback invoked when a Request returns 401 Unauthorized, letting
    /// the client re-authenticate before the Request is retried once, e.g:
    ///
    /// ```no_run
    /// # use servicestack::blocking::JsonServiceClient;
    /// # let mut client = JsonServiceClient::new("https://example.org");
    /// client.set_on_authentication_required(|client| {
    ///     client.authenticate("username", "password")?;
    ///     Ok(())
    /// });
    /// ```
    ///
    /// A configured Refresh Token takes precedence, the callback is only used
    /// when no Refresh Token is set or refreshing it failed.
    pub fn set_on_authentication_required<F>(&mut self, callback: F) -> &mut Self
    where
        F: Fn(&JsonServiceClient) -> Result<()> + Send + Sync + 'static,
    {
        self.on_authentication_required = Some(std::sync::Arc::new(callback));
        self
    }

    /// Sets the URL used to fetch a new Access Token from the Refresh Token.
    pub fn set_refresh_token_uri(&mut self, uri: &str) -> &mut Self {
        self.core.refresh_token_uri = Some(uri.to_string());
        self
    }

    // ── Typed API ──

    /// Sends a Request DTO with the HTTP Method it's annotated with.
    pub fn send<T: IReturn>(&self, request: &T) -> Result<T::Response> {
        self.send_dto(T::VERB, request)
    }

    /// Sends a Request DTO with a GET Request.
    pub fn get<T: IReturn>(&self, request: &T) -> Result<T::Response> {
        self.send_dto(HTTP_GET, request)
    }

    /// Sends a Request DTO with a POST Request.
    pub fn post<T: IReturn>(&self, request: &T) -> Result<T::Response> {
        self.send_dto(HTTP_POST, request)
    }

    /// Sends a Request DTO with a PUT Request.
    pub fn put<T: IReturn>(&self, request: &T) -> Result<T::Response> {
        self.send_dto(HTTP_PUT, request)
    }

    /// Sends a Request DTO with a PATCH Request.
    pub fn patch<T: IReturn>(&self, request: &T) -> Result<T::Response> {
        self.send_dto(HTTP_PATCH, request)
    }

    /// Sends a Request DTO with a DELETE Request.
    pub fn delete<T: IReturn>(&self, request: &T) -> Result<T::Response> {
        self.send_dto(HTTP_DELETE, request)
    }

    /// Sends a Request DTO that doesn't return a Response Body.
    pub fn send_void<T: IReturnVoid>(&self, request: &T) -> Result<()> {
        let url = self.core.create_url_from_dto(T::VERB, request)?;
        let body = crate::client::request_body(T::VERB, request)?;
        self.send_request(T::VERB, &url, body, true)?;
        Ok(())
    }

    /// Sends a Request DTO, returning either its typed Response or the
    /// structured error of a failed Request.
    pub fn api<T: IReturn>(&self, request: &T) -> ApiResult<T::Response> {
        match self.send(request) {
            Ok(response) => ApiResult::ok(response),
            Err(err) => ApiResult::error(to_error_status(&err)),
        }
    }

    /// Sends multiple Request DTOs of the same Type in a single Request.
    pub fn send_all<T: IReturn>(&self, requests: &[T]) -> Result<Vec<T::Response>> {
        if requests.is_empty() {
            return Ok(Vec::new());
        }
        let url = self.core.batch_url::<T>();
        let body = Some(serde_json::to_string(requests)?);
        let response = self.send_request(HTTP_POST, &url, body, true)?;
        deserialize_response(&response)
    }

    /// Sends a Request DTO to a one-way endpoint, ignoring any Response.
    pub fn publish<T: IRequest>(&self, request: &T) -> Result<()> {
        let url = self.core.oneway_url::<T>();
        let body = Some(serde_json::to_string(request)?);
        self.send_request(HTTP_POST, &url, body, true)?;
        Ok(())
    }

    /// Signs in with UserName and Password credentials.
    pub fn authenticate(&self, user_name: &str, password: &str) -> Result<AuthenticateResponse> {
        let request = Authenticate {
            provider: Some("credentials".to_string()),
            user_name: Some(user_name.to_string()),
            password: Some(password.to_string()),
            ..Default::default()
        };
        let response = self.send(&request)?;
        if !response.bearer_token.is_empty() {
            self.core
                .set_bearer_token(Some(response.bearer_token.clone()));
        }
        if !response.refresh_token.is_empty() {
            self.core
                .set_refresh_token(Some(response.refresh_token.clone()));
        }
        Ok(response)
    }

    // ── URL API ──

    /// Sends a GET Request to a custom relative path or absolute URL.
    pub fn get_url<R: DeserializeOwned>(&self, path: &str) -> Result<R> {
        let response = self.send_url_request(HTTP_GET, path, None)?;
        deserialize_response(&response)
    }

    /// Sends a DELETE Request to a custom relative path or absolute URL.
    pub fn delete_url<R: DeserializeOwned>(&self, path: &str) -> Result<R> {
        let response = self.send_url_request(HTTP_DELETE, path, None)?;
        deserialize_response(&response)
    }

    /// Sends a POST Request to a custom relative path or absolute URL.
    pub fn post_url<R: DeserializeOwned, B: Serialize>(&self, path: &str, body: &B) -> Result<R> {
        self.send_url(HTTP_POST, path, Some(body))
    }

    /// Sends a PUT Request to a custom relative path or absolute URL.
    pub fn put_url<R: DeserializeOwned, B: Serialize>(&self, path: &str, body: &B) -> Result<R> {
        self.send_url(HTTP_PUT, path, Some(body))
    }

    /// Sends a PATCH Request to a custom relative path or absolute URL.
    pub fn patch_url<R: DeserializeOwned, B: Serialize>(&self, path: &str, body: &B) -> Result<R> {
        self.send_url(HTTP_PATCH, path, Some(body))
    }

    /// Sends a Request to a custom relative path or absolute URL.
    pub fn send_url<R: DeserializeOwned, B: Serialize>(
        &self,
        method: &str,
        path: &str,
        body: Option<&B>,
    ) -> Result<R> {
        let json = match body {
            Some(body) if has_request_body(method) => Some(serde_json::to_string(body)?),
            _ => None,
        };
        let response = self.send_url_request(method, path, json)?;
        deserialize_response(&response)
    }

    /// Sends a GET Request to a custom URL, returning its raw Response Body.
    pub fn get_url_string(&self, path: &str) -> Result<String> {
        self.send_url_request(HTTP_GET, path, None)
    }

    /// Sends a GET Request with the specified QueryString args.
    pub fn get_url_with<R: DeserializeOwned>(
        &self,
        path: &str,
        args: &[(&str, &str)],
    ) -> Result<R> {
        let url = append_query_string(path, args);
        self.get_url(&url)
    }

    // ── Internals ──

    fn send_dto<T: IReturn>(&self, method: &str, request: &T) -> Result<T::Response> {
        let url = self.core.create_url_from_dto(method, request)?;
        let body = crate::client::request_body(method, request)?;
        let response = self.send_request(method, &url, body, true)?;
        deserialize_response(&response)
    }

    fn send_url_request(&self, method: &str, path: &str, body: Option<String>) -> Result<String> {
        let url = self.core.to_absolute_url(path);
        self.send_request(method, &url, body, true)
    }

    fn send_request(
        &self,
        method: &str,
        url: &str,
        body: Option<String>,
        retry_on_auth_failure: bool,
    ) -> Result<String> {
        let url = self.core.to_absolute_url(url);
        let http_method = reqwest::Method::from_bytes(method.to_ascii_uppercase().as_bytes())
            .unwrap_or(reqwest::Method::POST);

        let mut req = self.http.request(http_method, &url);
        req = req.header(reqwest::header::ACCEPT, crate::MIME_TYPE_JSON);
        if let Some(json) = &body {
            req = req
                .header(reqwest::header::CONTENT_TYPE, crate::MIME_TYPE_JSON)
                .body(json.clone());
        }
        if let Some(auth) = self.core.auth_header() {
            req = req.header(reqwest::header::AUTHORIZATION, auth);
        }
        if let Some(user_agent) = &self.core.user_agent {
            req = req.header(reqwest::header::USER_AGENT, user_agent);
        }
        for (name, value) in &self.core.headers {
            req = req.header(name, value);
        }

        let res = req.send()?;
        let status = res.status();
        let response_body = res.text()?;

        if status.as_u16() == 401
            && retry_on_auth_failure
            && self.on_authentication_required().is_ok()
        {
            return self.send_request(method, &url, body, false);
        }

        if status.is_client_error() || status.is_server_error() {
            return Err(to_error(
                status.as_u16(),
                status.canonical_reason().unwrap_or_default(),
                &response_body,
            ));
        }

        Ok(response_body)
    }

    /// Re-authenticates the client after a Request returned 401 Unauthorized,
    /// using the Refresh Token when configured, otherwise the
    /// `on_authentication_required` callback.
    fn on_authentication_required(&self) -> Result<()> {
        if self.core.refresh_token().is_some() {
            return self.refresh_access_token();
        }

        match &self.on_authentication_required {
            Some(callback) => callback(self),
            None => Err(to_error(401, "Unauthorized", "")),
        }
    }

    fn refresh_access_token(&self) -> Result<()> {
        let refresh_token = self
            .core
            .refresh_token()
            .ok_or_else(|| to_error(401, "Unauthorized", ""))?;

        let url = self.core.access_token_url();
        let body = serde_json::to_string(&GetAccessToken {
            refresh_token,
            ..Default::default()
        })?;
        let response = self.send_request(HTTP_POST, &url, Some(body), false)?;
        let res: crate::types::GetAccessTokenResponse = deserialize_response(&response)?;
        if res.access_token.is_empty() {
            return Err(to_error(401, "Unauthorized", ""));
        }
        self.core.set_bearer_token(Some(res.access_token));
        Ok(())
    }
}
