//! Built-in ServiceStack DTOs referenced by generated DTOs.
//!
//! Their fields mirror the properties of ServiceStack's built-in DTOs.
#![allow(missing_docs)]

use crate::traits::{IRequest, IReturn};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// ServiceStack's structured error, returned in the `responseStatus` property
/// of failed API Responses.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct ResponseStatus {
    pub error_code: String,
    pub message: String,
    pub stack_trace: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub errors: Vec<ResponseError>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<HashMap<String, String>>,
}

impl ResponseStatus {
    /// The validation error message for `field_name`, matched case-insensitively.
    pub fn field_error(&self, field_name: &str) -> Option<&str> {
        self.get_field_error(field_name).map(|x| x.message.as_str())
    }

    /// The [`ResponseError`] for `field_name`, matched case-insensitively.
    pub fn get_field_error(&self, field_name: &str) -> Option<&ResponseError> {
        self.errors
            .iter()
            .find(|x| x.field_name.eq_ignore_ascii_case(field_name))
    }
}

/// A field validation error within a [`ResponseStatus`].
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct ResponseError {
    pub error_code: String,
    pub field_name: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<HashMap<String, String>>,
}

/// Returned by APIs with no Response Body.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct EmptyResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_status: Option<ResponseStatus>,
}

/// Returned by APIs that return the Id of the created or updated entity.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct IdResponse {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_status: Option<ResponseStatus>,
}

/// Returned by APIs that return a single string result.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct StringResponse {
    pub result: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<HashMap<String, String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_status: Option<ResponseStatus>,
}

/// Returned by APIs that return a list of string results.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct StringsResponse {
    pub results: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<HashMap<String, String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_status: Option<ResponseStatus>,
}

/// The audit fields of AutoQuery CRUD data models.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct AuditBase {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub modified_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub modified_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deleted_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deleted_by: Option<String>,
}

/// The query params supported by all AutoQuery Requests, flattened into
/// generated AutoQuery Request DTOs.
///
/// ```
/// # use servicestack::QueryDb;
/// let query = QueryDb { take: Some(5), order_by_desc: Some("id".into()), ..Default::default() };
/// ```
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct QueryBase {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skip: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub take: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_by_desc: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<HashMap<String, String>>,
}

/// The base of AutoQuery RDBMS Requests, an alias of [`QueryBase`].
pub type QueryDb = QueryBase;

/// The base of AutoQuery Data Requests, an alias of [`QueryBase`].
pub type QueryData = QueryBase;

/// The typed Response of AutoQuery Requests.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct QueryResponse<T> {
    pub offset: i32,
    pub total: i32,
    pub results: Vec<T>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<HashMap<String, String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_status: Option<ResponseStatus>,
}

/// Authenticate with a ServiceStack Service.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct Authenticate {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remember_me: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access_token: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access_token_secret: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub return_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_view: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<HashMap<String, String>>,
}

impl IRequest for Authenticate {
    const NAME: &'static str = "Authenticate";
    const VERB: &'static str = crate::HTTP_POST;
}
impl IReturn for Authenticate {
    type Response = AuthenticateResponse;
}

/// The Response of a successful [`Authenticate`] Request.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct AuthenticateResponse {
    pub user_id: String,
    pub session_id: String,
    pub user_name: String,
    pub display_name: String,
    pub referrer_url: String,
    pub bearer_token: String,
    pub refresh_token: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refresh_token_expiry: Option<String>,
    pub profile_url: String,
    pub roles: Vec<String>,
    pub permissions: Vec<String>,
    pub auth_provider: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_status: Option<ResponseStatus>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<HashMap<String, String>>,
}

/// Register a new User.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct Register {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confirm_password: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_login: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_view: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<HashMap<String, String>>,
}

impl IRequest for Register {
    const NAME: &'static str = "Register";
    const VERB: &'static str = crate::HTTP_POST;
}
impl IReturn for Register {
    type Response = RegisterResponse;
}

/// The Response of a successful [`Register`] Request.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct RegisterResponse {
    pub user_id: String,
    pub session_id: String,
    pub user_name: String,
    pub referrer_url: String,
    pub bearer_token: String,
    pub refresh_token: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refresh_token_expiry: Option<String>,
    pub roles: Vec<String>,
    pub permissions: Vec<String>,
    pub redirect_url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_status: Option<ResponseStatus>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<HashMap<String, String>>,
}

/// Assign Roles and Permissions to a User.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct AssignRoles {
    pub user_name: String,
    pub permissions: Vec<String>,
    pub roles: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<HashMap<String, String>>,
}

impl IRequest for AssignRoles {
    const NAME: &'static str = "AssignRoles";
    const VERB: &'static str = crate::HTTP_POST;
}
impl IReturn for AssignRoles {
    type Response = AssignRolesResponse;
}

/// The Response of a successful [`AssignRoles`] Request.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct AssignRolesResponse {
    pub all_roles: Vec<String>,
    pub all_permissions: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<HashMap<String, String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_status: Option<ResponseStatus>,
}

/// Remove Roles and Permissions from a User.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct UnAssignRoles {
    pub user_name: String,
    pub permissions: Vec<String>,
    pub roles: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<HashMap<String, String>>,
}

impl IRequest for UnAssignRoles {
    const NAME: &'static str = "UnAssignRoles";
    const VERB: &'static str = crate::HTTP_POST;
}
impl IReturn for UnAssignRoles {
    type Response = UnAssignRolesResponse;
}

/// The Response of a successful [`UnAssignRoles`] Request.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct UnAssignRolesResponse {
    pub all_roles: Vec<String>,
    pub all_permissions: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<HashMap<String, String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_status: Option<ResponseStatus>,
}

/// Convert an authenticated Session into a JWT Bearer Token.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct ConvertSessionToToken {
    pub preserve_session: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<HashMap<String, String>>,
}

impl IRequest for ConvertSessionToToken {
    const NAME: &'static str = "ConvertSessionToToken";
    const VERB: &'static str = crate::HTTP_POST;
}
impl IReturn for ConvertSessionToToken {
    type Response = ConvertSessionToTokenResponse;
}

/// The Response of [`ConvertSessionToToken`].
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct ConvertSessionToTokenResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<HashMap<String, String>>,
    pub access_token: String,
    pub refresh_token: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_status: Option<ResponseStatus>,
}

/// Exchange a Refresh Token for a new JWT Bearer Token.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct GetAccessToken {
    pub refresh_token: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<HashMap<String, String>>,
}

impl IRequest for GetAccessToken {
    const NAME: &'static str = "GetAccessToken";
    const VERB: &'static str = crate::HTTP_POST;
}
impl IReturn for GetAccessToken {
    type Response = GetAccessTokenResponse;
}

/// The Response of [`GetAccessToken`].
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct GetAccessTokenResponse {
    pub access_token: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<HashMap<String, String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_status: Option<ResponseStatus>,
}

/// An API Key assigned to a User.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct UserApiKey {
    pub key: String,
    pub key_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiry_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<HashMap<String, String>>,
}

/// Return the API Keys assigned to the authenticated User.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct GetApiKeys {
    pub environment: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<HashMap<String, String>>,
}

impl IRequest for GetApiKeys {
    const NAME: &'static str = "GetApiKeys";
    const VERB: &'static str = crate::HTTP_GET;
}
impl IReturn for GetApiKeys {
    type Response = GetApiKeysResponse;
}

/// The Response of [`GetApiKeys`].
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct GetApiKeysResponse {
    pub results: Vec<UserApiKey>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<HashMap<String, String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_status: Option<ResponseStatus>,
}

/// Regenerate the API Keys of the authenticated User.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct RegenerateApiKeys {
    pub environment: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<HashMap<String, String>>,
}

impl IRequest for RegenerateApiKeys {
    const NAME: &'static str = "RegenerateApiKeys";
    const VERB: &'static str = crate::HTTP_POST;
}
impl IReturn for RegenerateApiKeys {
    type Response = RegenerateApiKeysResponse;
}

/// The Response of [`RegenerateApiKeys`].
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct RegenerateApiKeysResponse {
    pub results: Vec<UserApiKey>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<HashMap<String, String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_status: Option<ResponseStatus>,
}

/// A navigation item returned by [`GetNavItems`].
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct NavItem {
    pub label: String,
    pub href: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exact: Option<bool>,
    pub id: String,
    pub class_name: String,
    pub icon_class: String,
    pub icon_src: String,
    pub show: String,
    pub hide: String,
    pub children: Vec<NavItem>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<HashMap<String, String>>,
}

/// Return the Site's navigation items.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct GetNavItems {
    pub name: String,
}

impl IRequest for GetNavItems {
    const NAME: &'static str = "GetNavItems";
    const VERB: &'static str = crate::HTTP_GET;
}
impl IReturn for GetNavItems {
    type Response = GetNavItemsResponse;
}

/// The Response of [`GetNavItems`].
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct GetNavItemsResponse {
    pub base_url: String,
    pub results: Vec<NavItem>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nav_items_map: Option<HashMap<String, Vec<NavItem>>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<HashMap<String, String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_status: Option<ResponseStatus>,
}
