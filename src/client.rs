//! Async client for consuming ServiceStack APIs.

use crate::common::{deserialize_response, to_error, to_error_status, ClientCore};
#[cfg(feature = "multipart")]
use crate::error::Error;
use crate::error::Result;
use crate::traits::{IRequest, IReturn, IReturnVoid};
use crate::types::{AuthenticateResponse, GetAccessToken};
use crate::url::{append_query_string, has_request_body};
use crate::{ApiResult, Authenticate, HTTP_DELETE, HTTP_GET, HTTP_PATCH, HTTP_POST, HTTP_PUT};
use serde::de::DeserializeOwned;
use serde::Serialize;
use std::time::Duration;

#[cfg(feature = "multipart")]
use crate::MIME_TYPE_JSON;

/// A file uploaded in a `multipart/form-data` Request.
#[cfg(feature = "multipart")]
#[cfg_attr(docsrs, doc(cfg(feature = "multipart")))]
#[derive(Debug, Clone)]
pub struct UploadFile {
    /// Field name of the file in the multipart Request, defaults to "file"
    pub field_name: String,
    /// File name of the uploaded file
    pub file_name: String,
    /// Content-Type of the uploaded file, detected by the Server when empty
    pub content_type: Option<String>,
    /// Contents of the uploaded file
    pub data: Vec<u8>,
}

/// The future returned by an [`OnAuthenticationRequired`] callback.
pub type AuthFuture = std::pin::Pin<Box<dyn std::future::Future<Output = Result<()>> + Send>>;

/// Callback invoked when a Request returns 401 Unauthorized, letting the client
/// re-authenticate before the Request is retried once.
pub type OnAuthenticationRequired =
    std::sync::Arc<dyn Fn(JsonServiceClient) -> AuthFuture + Send + Sync>;

/// Async client for consuming ServiceStack APIs.
///
/// The client is cheap to clone and safe to share between tasks — clones share
/// the same connection pool, cookie jar and auth tokens.
#[derive(Clone)]
pub struct JsonServiceClient {
    core: ClientCore,
    http: reqwest::Client,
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
    /// Creates a client that sends Requests to ServiceStack's pre-defined /api
    /// route, e.g. `https://example.org/api/{RequestDto}`
    pub fn new(base_url: &str) -> Self {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(60))
            .cookie_store(true)
            .build()
            .expect("failed to build reqwest client");
        Self::with_client(base_url, http)
    }

    /// Creates a client that sends Requests to ServiceStack's pre-defined
    /// /json/reply route, for older ServiceStack instances that don't have the
    /// /api route enabled.
    pub fn new_json_service_client(base_url: &str) -> Self {
        let mut client = Self::new(base_url);
        client.set_base_path("");
        client
    }

    /// Creates a client using a pre-configured [`reqwest::Client`], for
    /// customizing timeouts, proxies, TLS or redirect policies.
    pub fn with_client(base_url: &str, http: reqwest::Client) -> Self {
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
    /// Use an empty `base_path` for the /json/reply pre-defined routes.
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

    /// Sets the Refresh Token used to fetch a new Bearer Token when a Request
    /// returns 401 Unauthorized.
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

    /// Sets the URL used to fetch a new Access Token from the Refresh Token,
    /// defaults to this client's GetAccessToken API.
    pub fn set_refresh_token_uri(&mut self, uri: &str) -> &mut Self {
        self.core.refresh_token_uri = Some(uri.to_string());
        self
    }

    /// Sets the callback invoked when a Request returns 401 Unauthorized, letting
    /// the client re-authenticate before the Request is retried once, e.g:
    ///
    /// ```no_run
    /// # use servicestack::JsonServiceClient;
    /// # let mut client = JsonServiceClient::new("https://example.org");
    /// client.set_on_authentication_required(|client| {
    ///     Box::pin(async move {
    ///         client.authenticate("username", "password").await?;
    ///         Ok(())
    ///     })
    /// });
    /// ```
    ///
    /// A configured Refresh Token takes precedence, the callback is only used
    /// when no Refresh Token is set or refreshing it failed.
    pub fn set_on_authentication_required<F>(&mut self, callback: F) -> &mut Self
    where
        F: Fn(JsonServiceClient) -> AuthFuture + Send + Sync + 'static,
    {
        self.on_authentication_required = Some(std::sync::Arc::new(callback));
        self
    }

    // ── Typed API ──

    /// Sends a Request DTO with the HTTP Method it's annotated with, returning
    /// its typed Response.
    pub async fn send<T: IReturn>(&self, request: &T) -> Result<T::Response> {
        self.send_dto(T::VERB, request).await
    }

    /// Sends a Request DTO with a GET Request.
    pub async fn get<T: IReturn>(&self, request: &T) -> Result<T::Response> {
        self.send_dto(HTTP_GET, request).await
    }

    /// Sends a Request DTO with a POST Request.
    pub async fn post<T: IReturn>(&self, request: &T) -> Result<T::Response> {
        self.send_dto(HTTP_POST, request).await
    }

    /// Sends a Request DTO with a PUT Request.
    pub async fn put<T: IReturn>(&self, request: &T) -> Result<T::Response> {
        self.send_dto(HTTP_PUT, request).await
    }

    /// Sends a Request DTO with a PATCH Request.
    pub async fn patch<T: IReturn>(&self, request: &T) -> Result<T::Response> {
        self.send_dto(HTTP_PATCH, request).await
    }

    /// Sends a Request DTO with a DELETE Request.
    pub async fn delete<T: IReturn>(&self, request: &T) -> Result<T::Response> {
        self.send_dto(HTTP_DELETE, request).await
    }

    /// Sends a Request DTO that doesn't return a Response Body.
    pub async fn send_void<T: IReturnVoid>(&self, request: &T) -> Result<()> {
        let url = self.core.create_url_from_dto(T::VERB, request)?;
        let body = request_body(T::VERB, request)?;
        self.send_request(T::VERB, &url, body, true).await?;
        Ok(())
    }

    /// Sends a Request DTO, returning either its typed Response or the
    /// structured error of a failed Request.
    pub async fn api<T: IReturn>(&self, request: &T) -> ApiResult<T::Response> {
        match self.send(request).await {
            Ok(response) => ApiResult::ok(response),
            Err(err) => ApiResult::error(to_error_status(&err)),
        }
    }

    /// Sends multiple Request DTOs of the same Type in a single Request.
    pub async fn send_all<T: IReturn>(&self, requests: &[T]) -> Result<Vec<T::Response>> {
        if requests.is_empty() {
            return Ok(Vec::new());
        }
        let url = self.core.batch_url::<T>();
        let body = Some(serde_json::to_string(requests)?);
        let response = self.send_request(HTTP_POST, &url, body, true).await?;
        deserialize_response(&response)
    }

    /// Sends a Request DTO to a one-way endpoint, ignoring any Response.
    pub async fn publish<T: IRequest>(&self, request: &T) -> Result<()> {
        let url = self.core.oneway_url::<T>();
        let body = Some(serde_json::to_string(request)?);
        self.send_request(HTTP_POST, &url, body, true).await?;
        Ok(())
    }

    /// Signs in with UserName and Password credentials, using the Bearer and
    /// Refresh Tokens returned for subsequent Requests.
    pub async fn authenticate(
        &self,
        user_name: &str,
        password: &str,
    ) -> Result<AuthenticateResponse> {
        let request = Authenticate {
            provider: Some("credentials".to_string()),
            user_name: Some(user_name.to_string()),
            password: Some(password.to_string()),
            ..Default::default()
        };
        let response = self.send(&request).await?;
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
    pub async fn get_url<R: DeserializeOwned>(&self, path: &str) -> Result<R> {
        let response = self.send_url_request(HTTP_GET, path, None).await?;
        deserialize_response(&response)
    }

    /// Sends a DELETE Request to a custom relative path or absolute URL.
    pub async fn delete_url<R: DeserializeOwned>(&self, path: &str) -> Result<R> {
        let response = self.send_url_request(HTTP_DELETE, path, None).await?;
        deserialize_response(&response)
    }

    /// Sends a POST Request to a custom relative path or absolute URL.
    pub async fn post_url<R: DeserializeOwned, B: Serialize>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<R> {
        self.send_url(HTTP_POST, path, Some(body)).await
    }

    /// Sends a PUT Request to a custom relative path or absolute URL.
    pub async fn put_url<R: DeserializeOwned, B: Serialize>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<R> {
        self.send_url(HTTP_PUT, path, Some(body)).await
    }

    /// Sends a PATCH Request to a custom relative path or absolute URL.
    pub async fn patch_url<R: DeserializeOwned, B: Serialize>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<R> {
        self.send_url(HTTP_PATCH, path, Some(body)).await
    }

    /// Sends a Request to a custom relative path or absolute URL.
    pub async fn send_url<R: DeserializeOwned, B: Serialize>(
        &self,
        method: &str,
        path: &str,
        body: Option<&B>,
    ) -> Result<R> {
        let json = match body {
            Some(body) if has_request_body(method) => Some(serde_json::to_string(body)?),
            _ => None,
        };
        let response = self.send_url_request(method, path, json).await?;
        deserialize_response(&response)
    }

    /// Sends a GET Request to a custom URL, returning its raw Response Body.
    pub async fn get_url_string(&self, path: &str) -> Result<String> {
        self.send_url_request(HTTP_GET, path, None).await
    }

    /// Sends a GET Request with the specified QueryString args.
    pub async fn get_url_with<R: DeserializeOwned>(
        &self,
        path: &str,
        args: &[(&str, &str)],
    ) -> Result<R> {
        let url = append_query_string(path, args);
        self.get_url(&url).await
    }

    // ── File Uploads ──

    /// Uploads files with a Request DTO as a `multipart/form-data` Request.
    #[cfg(feature = "multipart")]
    #[cfg_attr(docsrs, doc(cfg(feature = "multipart")))]
    pub async fn post_files_with_request<T: IReturn>(
        &self,
        request: &T,
        files: Vec<UploadFile>,
    ) -> Result<T::Response> {
        let url = self
            .core
            .to_absolute_url(&self.core.create_url_from_dto(HTTP_POST, request)?);

        let mut form = reqwest::multipart::Form::new();
        if let serde_json::Value::Object(map) = serde_json::to_value(request)? {
            for (name, value) in map {
                if value.is_null() {
                    continue;
                }
                form = form.text(name, crate::url::qs_value(&value));
            }
        }
        for file in files {
            let field_name = if file.field_name.is_empty() {
                "file".to_string()
            } else {
                file.field_name.clone()
            };
            let mut part = reqwest::multipart::Part::bytes(file.data).file_name(
                if file.file_name.is_empty() {
                    "file".to_string()
                } else {
                    file.file_name.clone()
                },
            );
            if let Some(content_type) = &file.content_type {
                part = part.mime_str(content_type).map_err(Error::from)?;
            }
            form = form.part(field_name, part);
        }

        let mut req = self.http.post(&url).multipart(form);
        req = req.header(reqwest::header::ACCEPT, MIME_TYPE_JSON);
        if let Some(auth) = self.core.auth_header() {
            req = req.header(reqwest::header::AUTHORIZATION, auth);
        }
        for (name, value) in &self.core.headers {
            req = req.header(name, value);
        }

        let res = req.send().await?;
        let status = res.status();
        let body = res.text().await?;
        if status.is_client_error() || status.is_server_error() {
            return Err(to_error(
                status.as_u16(),
                status.canonical_reason().unwrap_or_default(),
                &body,
            ));
        }
        deserialize_response(&body)
    }

    // ── Internals ──

    async fn send_dto<T: IReturn>(&self, method: &str, request: &T) -> Result<T::Response> {
        let url = self.core.create_url_from_dto(method, request)?;
        let body = request_body(method, request)?;
        let response = self.send_request(method, &url, body, true).await?;
        deserialize_response(&response)
    }

    async fn send_url_request(
        &self,
        method: &str,
        path: &str,
        body: Option<String>,
    ) -> Result<String> {
        let url = self.core.to_absolute_url(path);
        self.send_request(method, &url, body, true).await
    }

    /// Sends the HTTP Request, returning the Response Body or an [`Error`].
    fn send_request<'a>(
        &'a self,
        method: &'a str,
        url: &'a str,
        body: Option<String>,
        retry_on_auth_failure: bool,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<String>> + Send + 'a>> {
        Box::pin(async move {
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

            let res = req.send().await?;
            let status = res.status();
            let response_body = res.text().await?;

            if status.as_u16() == 401
                && retry_on_auth_failure
                && self.on_authentication_required().await.is_ok()
            {
                return self.send_request(method, &url, body, false).await;
            }

            if status.is_client_error() || status.is_server_error() {
                return Err(to_error(
                    status.as_u16(),
                    status.canonical_reason().unwrap_or_default(),
                    &response_body,
                ));
            }

            Ok(response_body)
        })
    }

    /// Re-authenticates the client after a Request returned 401 Unauthorized,
    /// using the Refresh Token when configured, otherwise the
    /// `on_authentication_required` callback.
    async fn on_authentication_required(&self) -> Result<()> {
        if self.core.refresh_token().is_some() {
            return self.refresh_access_token().await;
        }

        match &self.on_authentication_required {
            Some(callback) => callback(self.clone()).await,
            None => Err(to_error(401, "Unauthorized", "")),
        }
    }

    /// Exchanges the Refresh Token for a new Bearer Token.
    async fn refresh_access_token(&self) -> Result<()> {
        let refresh_token = self.core.refresh_token().ok_or_else(|| {
            to_error(401, "Unauthorized", "{\"responseStatus\":{\"errorCode\":\"Unauthorized\",\"message\":\"No Refresh Token\"}}")
        })?;

        let url = self.core.access_token_url();
        let body = serde_json::to_string(&GetAccessToken {
            refresh_token,
            ..Default::default()
        })?;
        let response = self
            .send_request(HTTP_POST, &url, Some(body), false)
            .await?;
        let res: crate::types::GetAccessTokenResponse = deserialize_response(&response)?;
        if res.access_token.is_empty() {
            return Err(to_error(401, "Unauthorized", ""));
        }
        self.core.set_bearer_token(Some(res.access_token));
        Ok(())
    }
}

/// Serializes a Request DTO into the Request Body for Methods that send one.
pub(crate) fn request_body<T: Serialize>(method: &str, request: &T) -> Result<Option<String>> {
    if has_request_body(method) {
        Ok(Some(serde_json::to_string(request)?))
    } else {
        Ok(None)
    }
}
