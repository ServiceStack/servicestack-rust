/* Options:
Date: 2026-08-07 02:41:40
Version: 10.09
Tip: To override a DTO option, remove "//" prefix before updating
BaseUrl: https://test.servicestack.net

//GlobalNamespace:
//MakePropertiesOptional: False
//AddServiceStackTypes: True
//AddResponseStatus: False
//AddImplicitVersion:
//AddDescriptionAsComments: True
//IncludeTypes:
//ExcludeTypes:
//DefaultImports: serde::{Deserialize, Serialize},serde_json::Value,std::collections::HashMap
*/

#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    clippy::upper_case_acronyms
)]

use serde::{Deserialize, Serialize};
use serde_json::Value;
use servicestack::*;
use std::collections::HashMap;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct Item {
    pub name: String,
    pub description: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct Poco {
    pub name: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct CustomType {
    pub id: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct SetterType {
    pub id: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct DeclarativeChildValidation {
    pub name: String,
    // Validate(Validator="MaximumLength(20)")
    pub value: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct FluentChildValidation {
    pub name: String,
    pub value: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct DeclarativeSingleValidation {
    pub name: String,
    // Validate(Validator="MaximumLength(20)")
    pub value: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct FluentSingleValidation {
    pub name: String,
    pub value: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct CancelRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<HashMap<String, String>>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct CancelRequestResponse {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    pub elapsed: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<HashMap<String, String>>,
    #[serde(rename = "responseStatus")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub response_status: Option<ResponseStatus>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct UpdateEventSubscriber {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(rename = "subscribeChannels")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subscribe_channels: Option<Vec<String>>,
    #[serde(rename = "unsubscribeChannels")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unsubscribe_channels: Option<Vec<String>>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct UpdateEventSubscriberResponse {
    #[serde(rename = "responseStatus")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub response_status: Option<ResponseStatus>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct AuthUserSession {
    #[serde(rename = "referrerUrl")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub referrer_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(rename = "userAuthId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_auth_id: Option<String>,
    #[serde(rename = "userAuthName")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_auth_name: Option<String>,
    #[serde(rename = "userName")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_name: Option<String>,
    #[serde(rename = "twitterUserId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub twitter_user_id: Option<String>,
    #[serde(rename = "twitterScreenName")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub twitter_screen_name: Option<String>,
    #[serde(rename = "facebookUserId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub facebook_user_id: Option<String>,
    #[serde(rename = "facebookUserName")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub facebook_user_name: Option<String>,
    #[serde(rename = "firstName")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    #[serde(rename = "lastName")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    #[serde(rename = "displayName")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub company: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(rename = "primaryEmail")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub primary_email: Option<String>,
    #[serde(rename = "phoneNumber")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    #[serde(rename = "birthDate")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub birth_date: Option<String>,
    #[serde(rename = "birthDateRaw")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub birth_date_raw: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address2: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub culture: Option<String>,
    #[serde(rename = "fullName")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub full_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gender: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(rename = "mailAddress")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mail_address: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nickname: Option<String>,
    #[serde(rename = "postalCode")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub postal_code: Option<String>,
    #[serde(rename = "timeZone")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_zone: Option<String>,
    #[serde(rename = "requestTokenSecret")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_token_secret: Option<String>,
    #[serde(rename = "createdAt")]
    pub created_at: String,
    #[serde(rename = "lastModified")]
    pub last_modified: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roles: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permissions: Option<Vec<String>>,
    #[serde(rename = "isAuthenticated")]
    pub is_authenticated: bool,
    #[serde(rename = "fromToken")]
    pub from_token: bool,
    #[serde(rename = "profileUrl")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sequence: Option<String>,
    pub tag: i64,
    #[serde(rename = "authProvider")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auth_provider: Option<String>,
    #[serde(rename = "providerOAuthAccess")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider_o_auth_access: Option<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<HashMap<String, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audiences: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scopes: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dns: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rsa: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sid: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hash: Option<String>,
    #[serde(rename = "homePhone")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub home_phone: Option<String>,
    #[serde(rename = "mobilePhone")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mobile_phone: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub webpage: Option<String>,
    #[serde(rename = "emailConfirmed")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email_confirmed: Option<bool>,
    #[serde(rename = "phoneNumberConfirmed")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone_number_confirmed: Option<bool>,
    #[serde(rename = "twoFactorEnabled")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub two_factor_enabled: Option<bool>,
    #[serde(rename = "securityStamp")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub security_stamp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    #[serde(rename = "recoveryToken")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recovery_token: Option<String>,
    #[serde(rename = "refId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ref_id: Option<i32>,
    #[serde(rename = "refIdStr")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ref_id_str: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct NestedClass {
    pub value: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum EnumType {
    #[default]
    #[serde(rename = "Value1")]
    Value1,
    #[serde(rename = "Value2")]
    Value2,
    #[serde(rename = "Value3")]
    Value3,
}

// Flags
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(i32)]
pub enum EnumTypeFlags {
    #[default]
    Value1 = 0,
    Value2 = 1,
    Value3 = 2,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum EnumWithValues {
    #[default]
    #[serde(rename = "None")]
    None,
    #[serde(rename = "Member 1")]
    Value1,
    #[serde(rename = "Value2")]
    Value2,
}

// Flags
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(i32)]
pub enum EnumFlags {
    #[default]
    Value0 = 0,
    Value1 = 1,
    Value2 = 2,
    Value3 = 4,
    Value123 = 7,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum EnumAsInt {
    #[default]
    #[serde(rename = "Value1")]
    Value1,
    #[serde(rename = "Value2")]
    Value2,
    #[serde(rename = "Value3")]
    Value3,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum EnumStyle {
    #[default]
    #[serde(rename = "lower")]
    lower,
    #[serde(rename = "UPPER")]
    UPPER,
    #[serde(rename = "PascalCase")]
    PascalCase,
    #[serde(rename = "camelCase")]
    camelCase,
    #[serde(rename = "camelUPPER")]
    camelUPPER,
    #[serde(rename = "PascalUPPER")]
    PascalUPPER,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum EnumStyleMembers {
    #[default]
    #[serde(rename = "lower")]
    Lower,
    #[serde(rename = "UPPER")]
    Upper,
    #[serde(rename = "PascalCase")]
    PascalCase,
    #[serde(rename = "camelCase")]
    CamelCase,
    #[serde(rename = "camelUPPER")]
    CamelUpper,
    #[serde(rename = "PascalUPPER")]
    PascalUpper,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct KeyValuePair<TKey, TValue> {
    pub key: TKey,
    pub value: TValue,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct SubType {
    pub id: i32,
    pub name: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct AllTypesBase {
    pub id: i32,
    #[serde(rename = "nullableId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nullable_id: Option<i32>,
    pub byte: u8,
    pub short: i16,
    pub int: i32,
    pub long: i64,
    #[serde(rename = "uShort")]
    pub u_short: u16,
    #[serde(rename = "uInt")]
    pub u_int: u32,
    #[serde(rename = "uLong")]
    pub u_long: u64,
    pub float: f32,
    pub double: f64,
    pub decimal: f64,
    pub string: String,
    #[serde(rename = "dateTime")]
    pub date_time: String,
    #[serde(rename = "timeSpan")]
    pub time_span: String,
    #[serde(rename = "dateTimeOffset")]
    pub date_time_offset: String,
    pub guid: String,
    pub char: char,
    #[serde(rename = "keyValuePair")]
    pub key_value_pair: KeyValuePair<String, String>,
    #[serde(rename = "nullableDateTime")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nullable_date_time: Option<String>,
    #[serde(rename = "nullableTimeSpan")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nullable_time_span: Option<String>,
    #[serde(rename = "stringList")]
    pub string_list: Vec<String>,
    #[serde(rename = "stringArray")]
    pub string_array: Vec<String>,
    #[serde(rename = "stringMap")]
    pub string_map: HashMap<String, String>,
    #[serde(rename = "intStringMap")]
    pub int_string_map: HashMap<i32, String>,
    #[serde(rename = "subType")]
    pub sub_type: SubType,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloBase {
    pub id: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloBase_1<T> {
    pub items: Vec<T>,
    pub counts: Vec<i32>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct EmptyClass {}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum DayOfWeek {
    #[default]
    #[serde(rename = "Sunday")]
    Sunday,
    #[serde(rename = "Monday")]
    Monday,
    #[serde(rename = "Tuesday")]
    Tuesday,
    #[serde(rename = "Wednesday")]
    Wednesday,
    #[serde(rename = "Thursday")]
    Thursday,
    #[serde(rename = "Friday")]
    Friday,
    #[serde(rename = "Saturday")]
    Saturday,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ScopeType {
    #[default]
    #[serde(rename = "Global")]
    Global,
    #[serde(rename = "Sale")]
    Sale,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct Channel {
    pub name: String,
    pub value: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct Device {
    pub id: i64,
    pub r#type: String,
    #[serde(rename = "timeStamp")]
    pub time_stamp: i64,
    pub channels: Vec<Channel>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct Logger {
    pub id: i64,
    pub devices: Vec<Device>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct Rockstar {
    pub id: i32,
    #[serde(rename = "firstName")]
    pub first_name: String,
    #[serde(rename = "lastName")]
    pub last_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub age: Option<i32>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct AiContent {
    /// The type of the content part.
    pub r#type: String,
}

/// The function that the model called.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct ToolFunction {
    /// The name of the function to call.
    pub name: String,
    /// The arguments to call the function with, as generated by the model in JSON format. Note that the model does not always generate valid JSON, and may hallucinate parameters not defined by your function schema. Validate the arguments in your code before calling your function.
    pub arguments: String,
}

/// The tool calls generated by the model, such as function calls.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct ToolCall {
    /// The ID of the tool call.
    pub id: String,
    /// The type of the tool. Currently, only `function` is supported.
    pub r#type: String,
    /// The function that the model called.
    pub function: ToolFunction,
}

/// A list of messages comprising the conversation so far.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct AiMessage {
    /// The contents of the message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<Vec<Value>>,
    /// The role of the author of this message. Valid values are `system`, `user`, `assistant` and `tool`.
    pub role: String,
    /// An optional name for the participant. Provides the model information to differentiate between participants of the same role.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The tool calls generated by the model, such as function calls.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Vec<ToolCall>>,
    /// Tool call that this message is responding to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
    /// The reasoning an assistant message was generated with, normalized per provider when replayed as history.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasoning: Option<String>,
    /// The reasoning an assistant message was generated with, as emitted by Gemini and most OpenAI-compatible providers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasoning_content: Option<String>,
    /// Unix timestamp (in milliseconds) the message was generated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<i64>,
    /// Images attached to the message. Folded into `content` parts before sending to a provider.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub images: Option<Vec<Value>>,
}

/// Parameters for audio output. Required when audio output is requested with modalities: [audio]
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct AiChatAudio {
    /// Specifies the output audio format. Must be one of wav, mp3, flac, opus, or pcm16.
    pub format: String,
    /// The voice the model uses to respond. Supported voices are alloy, ash, ballad, coral, echo, fable, nova, onyx, sage, and shimmer.
    pub voice: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ResponseFormat {
    #[default]
    #[serde(rename = "text")]
    Text,
    #[serde(rename = "json_object")]
    JsonObject,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct AiResponseFormat {
    /// An object specifying the format that the model must output. Compatible with GPT-4 Turbo and all GPT-3.5 Turbo models newer than gpt-3.5-turbo-1106.
    pub r#type: ResponseFormat,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ToolType {
    #[default]
    #[serde(rename = "function")]
    Function,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct AiToolFunction {
    /// The name of the function to be called. Must be a-z, A-Z, 0-9, or contain underscores and dashes, with a maximum length of 64.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// A description of what the function does, used by the model to choose when and how to call the function.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The parameters the functions accepts, described as a JSON Schema object. See the guide for examples, and the JSON Schema reference for documentation about the format.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parameters: Option<HashMap<String, Value>>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct Tool {
    /// The type of the tool. Currently, only function is supported.
    pub r#type: ToolType,
    /// The function definition the model may call.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub function: Option<AiToolFunction>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum RoomType {
    #[default]
    #[serde(rename = "Single")]
    Single,
    #[serde(rename = "Double")]
    Double,
    #[serde(rename = "Queen")]
    Queen,
    #[serde(rename = "Twin")]
    Twin,
    #[serde(rename = "Suite")]
    Suite,
}

/// Discount Coupons
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct Coupon {
    pub id: String,
    pub description: String,
    pub discount: i32,
    #[serde(rename = "expiryDate")]
    pub expiry_date: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct Address {
    pub id: i64,
    #[serde(rename = "addressText")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address_text: Option<String>,
}

/// Booking Details
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct Booking {
    #[serde(flatten)]
    pub audit_base: AuditBase,
    pub id: i32,
    pub name: String,
    #[serde(rename = "roomType")]
    pub room_type: RoomType,
    #[serde(rename = "roomNumber")]
    pub room_number: i32,
    #[serde(rename = "bookingStartDate")]
    pub booking_start_date: String,
    #[serde(rename = "bookingEndDate")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub booking_end_date: Option<String>,
    pub cost: f64,
    // References(typeof(Coupon))
    #[serde(rename = "couponId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coupon_id: Option<String>,
    pub discount: Coupon,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cancelled: Option<bool>,
    // References(typeof(Address))
    #[serde(rename = "permanentAddressId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permanent_address_id: Option<i64>,
    #[serde(rename = "permanentAddress")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permanent_address: Option<Address>,
    // References(typeof(Address))
    #[serde(rename = "postalAddressId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub postal_address_id: Option<i64>,
    #[serde(rename = "postalAddress")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub postal_address: Option<Address>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct QueryDbTenant {
    #[serde(flatten)]
    pub query_db: QueryDb,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum LivingStatus {
    #[default]
    #[serde(rename = "Alive")]
    Alive,
    #[serde(rename = "Dead")]
    Dead,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct RockstarAuditTenant {
    #[serde(flatten)]
    pub audit_base: AuditBase,
    #[serde(rename = "tenantId")]
    pub tenant_id: i32,
    pub id: i32,
    #[serde(rename = "firstName")]
    pub first_name: String,
    #[serde(rename = "lastName")]
    pub last_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub age: Option<i32>,
    #[serde(rename = "dateOfBirth")]
    pub date_of_birth: String,
    #[serde(rename = "dateDied")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date_died: Option<String>,
    #[serde(rename = "livingStatus")]
    pub living_status: LivingStatus,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct RockstarBase {
    #[serde(rename = "firstName")]
    pub first_name: String,
    #[serde(rename = "lastName")]
    pub last_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub age: Option<i32>,
    #[serde(rename = "dateOfBirth")]
    pub date_of_birth: String,
    #[serde(rename = "dateDied")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date_died: Option<String>,
    #[serde(rename = "livingStatus")]
    pub living_status: LivingStatus,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct RockstarAuto {
    #[serde(flatten)]
    pub rockstar_base: RockstarBase,
    pub id: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct OnlyDefinedInGenericType {
    pub id: i32,
    pub name: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct OnlyDefinedInGenericTypeFrom {
    pub id: i32,
    pub name: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct OnlyDefinedInGenericTypeInto {
    pub id: i32,
    pub name: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct RockstarAudit {
    #[serde(flatten)]
    pub rockstar_base: RockstarBase,
    pub id: i32,
    #[serde(rename = "createdDate")]
    pub created_date: String,
    #[serde(rename = "createdBy")]
    pub created_by: String,
    #[serde(rename = "createdInfo")]
    pub created_info: String,
    #[serde(rename = "modifiedDate")]
    pub modified_date: String,
    #[serde(rename = "modifiedBy")]
    pub modified_by: String,
    #[serde(rename = "modifiedInfo")]
    pub modified_info: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct CreateAuditBase {}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct CreateAuditTenantBase {
    #[serde(flatten)]
    pub create_audit_base: CreateAuditBase,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct UpdateAuditBase {}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct UpdateAuditTenantBase {
    #[serde(flatten)]
    pub update_audit_base: UpdateAuditBase,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct PatchAuditBase {}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct PatchAuditTenantBase {
    #[serde(flatten)]
    pub patch_audit_base: PatchAuditBase,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct SoftDeleteAuditBase {}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct SoftDeleteAuditTenantBase {
    #[serde(flatten)]
    pub soft_delete_audit_base: SoftDeleteAuditBase,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct RockstarVersion {
    #[serde(flatten)]
    pub rockstar_base: RockstarBase,
    pub id: i32,
    #[serde(rename = "rowVersion")]
    pub row_version: u64,
}

// Route("/messages/crud/{Id}", "PUT")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct MessageCrud {
    pub id: i32,
    pub name: String,
}

impl IRequest for MessageCrud {
    const NAME: &'static str = "MessageCrud";
    const VERB: &'static str = "PUT";
}
impl IReturnVoid for MessageCrud {}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct QueryResponseAlt<T> {
    pub offset: i32,
    pub total: i32,
    pub results: Vec<T>,
    pub meta: HashMap<String, String>,
    #[serde(rename = "responseStatus")]
    pub response_status: ResponseStatus,
}

/// Output object for generated text
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct TextOutput {
    /// The generated text
    // ApiMember(Description="The generated text")
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct UploadInfo {
    pub name: String,
    #[serde(rename = "fileName")]
    pub file_name: String,
    #[serde(rename = "contentLength")]
    pub content_length: i64,
    #[serde(rename = "contentType")]
    pub content_type: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct MetadataTestNestedChild {
    pub name: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct MetadataTestChild {
    pub name: String,
    pub results: Vec<MetadataTestNestedChild>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct MenuItemExampleItem {
    // ApiMember
    pub name1: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct MenuItemExample {
    // ApiMember
    pub name1: String,
    #[serde(rename = "menuItemExampleItem")]
    pub menu_item_example_item: MenuItemExampleItem,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct MenuExample {
    // ApiMember
    #[serde(rename = "menuItemExample1")]
    pub menu_item_example1: MenuItemExample,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct ListResult {
    pub result: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct ArrayResult {
    pub result: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloResponseBase {
    #[serde(rename = "refId")]
    pub ref_id: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloWithReturnResponse {
    pub result: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloType {
    pub result: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct InnerType {
    pub id: i64,
    pub name: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum InnerEnum {
    #[default]
    #[serde(rename = "Foo")]
    Foo,
    #[serde(rename = "Bar")]
    Bar,
    #[serde(rename = "Baz")]
    Baz,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct ReturnedDto {
    pub id: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct CustomUserSession {
    #[serde(flatten)]
    pub auth_user_session: AuthUserSession,
    #[serde(rename = "customName")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_name: Option<String>,
    #[serde(rename = "customInfo")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_info: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct UnAuthInfo {
    #[serde(rename = "customInfo")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_info: Option<String>,
}

/// Annotations for the message, when applicable, as when using the web search tool.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct UrlCitation {
    /// The index of the last character of the URL citation in the message.
    pub end_index: i32,
    /// The index of the first character of the URL citation in the message.
    pub start_index: i32,
    /// The title of the web resource.
    pub title: String,
    /// The URL of the web resource.
    pub url: String,
}

/// Annotations for the message, when applicable, as when using the web search tool.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct ChoiceAnnotation {
    /// The type of the URL citation. Always url_citation.
    pub r#type: String,
    /// A URL citation when using web search.
    pub url_citation: UrlCitation,
}

/// If the audio output modality is requested, this object contains data about the audio response from the model.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct ChoiceAudio {
    /// Base64 encoded audio bytes generated by the model, in the format specified in the request.
    pub data: String,
    /// The Unix timestamp (in seconds) for when this audio response will no longer be accessible on the server for use in multi-turn conversations.
    pub expires_at: i64,
    /// Unique identifier for this audio response.
    pub id: String,
    /// Transcript of the audio generated by the model.
    pub transcript: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct ChoiceMessage {
    /// The contents of the message.
    pub content: String,
    /// The refusal message generated by the model.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refusal: Option<String>,
    /// The reasoning process used by the model.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasoning: Option<String>,
    /// The reasoning process used by the model, as emitted by Gemini and most OpenAI-compatible providers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasoning_content: Option<String>,
    /// The reasoning process used by the model, as emitted by Anthropic.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thinking: Option<String>,
    /// The role of the author of this message.
    pub role: String,
    /// Unix timestamp (in milliseconds) the message was generated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<i64>,
    /// The tool call this message is responding to, set on `tool` role messages in tool_history.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
    /// Images generated by the model or produced by a tool call.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub images: Option<Vec<Value>>,
    /// Audio generated by the model or produced by a tool call.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audios: Option<Vec<Value>>,
    /// Files produced by a tool call.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub files: Option<Vec<Value>>,
    /// Annotations for the message, when applicable, as when using the web search tool.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub annotations: Option<Vec<ChoiceAnnotation>>,
    /// If the audio output modality is requested, this object contains data about the audio response from the model.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio: Option<ChoiceAudio>,
    /// The tool calls generated by the model, such as function calls.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Vec<ToolCall>>,
}

/// A list of message content tokens with log probability information.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct LogprobItem {
    /// The token.
    pub token: String,
    /// The log probability of this token, if it is within the top 20 most likely tokens. Otherwise, the value `-9999`.0 is used to signify that the token is very unlikely.
    pub logprob: f64,
    /// A list of integers representing the UTF-8 bytes representation of the token. Useful in instances where characters are represented by multiple tokens and their byte representations must be combined to generate the correct text representation. Can be `null` if there is no bytes representation for the token.
    pub bytes: Vec<u8>,
    /// List of the most likely tokens and their log probability, at this token position. In rare cases, there may be fewer than the number of requested `top_logprobs` returned.
    pub top_logprobs: Vec<LogprobItem>,
}

/// Log probability information for the choice.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct Logprobs {
    /// A list of message content tokens with log probability information.
    pub content: Vec<LogprobItem>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct Choice {
    /// The reason the model stopped generating tokens. This will be stop if the model hit a natural stop point or a provided stop sequence, length if the maximum number of tokens specified in the request was reached, content_filter if content was omitted due to a flag from our content filters, tool_calls if the model called a tool
    pub finish_reason: String,
    /// The index of the choice in the list of choices.
    pub index: i32,
    /// A chat completion message generated by the model.
    pub message: ChoiceMessage,
    /// Log probability information for the choice.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub logprobs: Option<Logprobs>,
}

/// Usage statistics for the completion request.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct AiCompletionUsage {
    /// When using Predicted Outputs, the number of tokens in the prediction that appeared in the completion.
    pub accepted_prediction_tokens: i64,
    /// Audio input tokens generated by the model.
    pub audio_tokens: i64,
    /// Tokens generated by the model for reasoning.
    pub reasoning_tokens: i64,
    /// When using Predicted Outputs, the number of tokens in the prediction that did not appear in the completion.
    pub rejected_prediction_tokens: i64,
}

/// Breakdown of tokens used in the prompt.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct AiPromptUsage {
    /// When using Predicted Outputs, the number of tokens in the prediction that appeared in the completion.
    pub accepted_prediction_tokens: i64,
    /// Audio input tokens present in the prompt.
    pub audio_tokens: i64,
    /// Cached tokens present in the prompt.
    pub cached_tokens: i64,
}

/// Usage statistics for the completion request.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct AiUsage {
    /// Number of tokens in the generated completion.
    pub completion_tokens: i64,
    /// Number of tokens in the prompt.
    pub prompt_tokens: i64,
    /// Total number of tokens used in the request (prompt + completion).
    pub total_tokens: i64,
    /// Breakdown of tokens used in a completion.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub completion_tokens_details: Option<AiCompletionUsage>,
    /// Breakdown of tokens used in the prompt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompt_tokens_details: Option<AiPromptUsage>,
    /// Seconds spent servicing the completion, including every request in the tool loop.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<i64>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct TypesGroup {}

/// Text content part
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct AiTextContent {
    #[serde(flatten)]
    pub ai_content: AiContent,
    /// The text content.
    pub text: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct AiImageUrl {
    /// Either a URL of the image or the base64 encoded image data.
    pub url: String,
}

/// Image content part
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct AiImageContent {
    #[serde(flatten)]
    pub ai_content: AiContent,
    /// The image for this content.
    pub image_url: AiImageUrl,
}

/// Audio content part
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct AiInputAudio {
    /// URL or Base64 encoded audio data.
    pub data: String,
    /// The format of the encoded audio data. Currently supports 'wav' and 'mp3'.
    pub format: String,
}

/// Audio content part
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct AiAudioContent {
    #[serde(flatten)]
    pub ai_content: AiContent,
    /// The audio input for this content.
    pub input_audio: AiInputAudio,
}

/// File content part
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct AiFile {
    /// The URL or base64 encoded file data, used when passing the file to the model as a string.
    pub file_data: String,
    /// The name of the file, used when passing the file to the model as a string.
    pub filename: String,
    /// The ID of an uploaded file to use as input.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_id: Option<String>,
}

/// File content part
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct AiFileContent {
    #[serde(flatten)]
    pub ai_content: AiContent,
    /// The file input for this content.
    pub file: AiFile,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct AiAudioUrl {
    /// Either a URL of the audio or the base64 encoded audio data.
    pub url: String,
}

/// Generated audio content part, referenced by URL (emitted by tool calls and audio models)
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct AiAudioUrlContent {
    #[serde(flatten)]
    pub ai_content: AiContent,
    /// The audio for this content.
    pub audio_url: AiAudioUrl,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct ChatMessage {
    pub id: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub channel: Option<String>,
    #[serde(rename = "fromUserId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_user_id: Option<String>,
    #[serde(rename = "fromName")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_name: Option<String>,
    #[serde(rename = "displayName")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(rename = "userAuthId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_auth_id: Option<String>,
    pub private: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct GetChatHistoryResponse {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub results: Option<Vec<ChatMessage>>,
    #[serde(rename = "responseStatus")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub response_status: Option<ResponseStatus>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct GetUserDetailsResponse {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    #[serde(rename = "userId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    #[serde(rename = "userName")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_name: Option<String>,
    #[serde(rename = "fullName")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub full_name: Option<String>,
    #[serde(rename = "displayName")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    #[serde(rename = "firstName")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    #[serde(rename = "lastName")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub company: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(rename = "phoneNumber")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    #[serde(rename = "birthDate")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub birth_date: Option<String>,
    #[serde(rename = "birthDateRaw")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub birth_date_raw: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address2: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub culture: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gender: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(rename = "mailAddress")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mail_address: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nickname: Option<String>,
    #[serde(rename = "postalCode")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub postal_code: Option<String>,
    #[serde(rename = "timeZone")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_zone: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct CustomHttpErrorResponse {
    pub custom: String,
    #[serde(rename = "responseStatus")]
    pub response_status: ResponseStatus,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct Items {
    pub results: Vec<Item>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct ReturnCustom400Response {
    #[serde(rename = "responseStatus")]
    pub response_status: ResponseStatus,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct ThrowTypeResponse {
    #[serde(rename = "responseStatus")]
    pub response_status: ResponseStatus,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct ThrowValidationResponse {
    pub age: i32,
    pub required: String,
    pub email: String,
    #[serde(rename = "responseStatus")]
    pub response_status: ResponseStatus,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct ThrowBusinessErrorResponse {
    #[serde(rename = "responseStatus")]
    pub response_status: ResponseStatus,
}

/// Response object for text generation requests
// Api(Description="Response object for text generation requests")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct TextGenerationResponse {
    /// List of generated text outputs
    // ApiMember(Description="List of generated text outputs")
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub results: Option<Vec<TextOutput>>,
    /// Detailed response status information
    // ApiMember(Description="Detailed response status information")
    #[serde(rename = "responseStatus")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub response_status: Option<ResponseStatus>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct TestFileUploadsResponse {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<i32>,
    #[serde(rename = "refId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ref_id: Option<String>,
    pub files: Vec<UploadInfo>,
    #[serde(rename = "responseStatus")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub response_status: Option<ResponseStatus>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct TestUploadWithDto {
    pub int: i32,
    #[serde(rename = "nullableId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nullable_id: Option<i32>,
    pub long: i64,
    pub double: f64,
    pub string: String,
    #[serde(rename = "dateTime")]
    pub date_time: String,
    #[serde(rename = "intArray")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub int_array: Option<Vec<i32>>,
    #[serde(rename = "intList")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub int_list: Option<Vec<i32>>,
    #[serde(rename = "stringArray")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub string_array: Option<Vec<String>>,
    #[serde(rename = "stringList")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub string_list: Option<Vec<String>>,
    #[serde(rename = "pocoArray")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poco_array: Option<Vec<Poco>>,
    #[serde(rename = "pocoList")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poco_list: Option<Vec<Poco>>,
    #[serde(rename = "nullableByteArray")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nullable_byte_array: Option<Vec<Option<u8>>>,
    #[serde(rename = "nullableByteList")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nullable_byte_list: Option<Vec<Option<u8>>>,
    #[serde(rename = "nullableDateTimeArray")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nullable_date_time_array: Option<Vec<Option<String>>>,
    #[serde(rename = "nullableDateTimeList")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nullable_date_time_list: Option<Vec<Option<String>>>,
    #[serde(rename = "pocoLookup")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poco_lookup: Option<HashMap<String, Vec<Poco>>>,
    #[serde(rename = "pocoLookupMap")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poco_lookup_map: Option<HashMap<String, Vec<HashMap<String, Poco>>>>,
    #[serde(rename = "mapList")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub map_list: Option<HashMap<String, Vec<String>>>,
}

impl IRequest for TestUploadWithDto {
    const NAME: &'static str = "TestUploadWithDto";
    const VERB: &'static str = "POST";
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct Account {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct Project {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct SecuredResponse {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    #[serde(rename = "responseStatus")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub response_status: Option<ResponseStatus>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct CreateJwtResponse {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    #[serde(rename = "responseStatus")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub response_status: Option<ResponseStatus>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct CreateRefreshJwtResponse {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    #[serde(rename = "responseStatus")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub response_status: Option<ResponseStatus>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct MetadataTestResponse {
    pub id: i32,
    pub results: Vec<MetadataTestChild>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct GetExampleResponse {
    #[serde(rename = "responseStatus")]
    pub response_status: ResponseStatus,
    // ApiMember
    #[serde(rename = "menuExample1")]
    pub menu_example1: MenuExample,
}

// Route("/messages/{Id}", "PUT")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct Message {
    pub id: i32,
    pub name: String,
}

impl IRequest for Message {
    const NAME: &'static str = "Message";
    const VERB: &'static str = "PUT";
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct GetRandomIdsResponse {
    pub results: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloResponse {
    pub result: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct AllTypes {
    pub id: i32,
    #[serde(rename = "nullableId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nullable_id: Option<i32>,
    pub byte: u8,
    pub short: i16,
    pub int: i32,
    pub long: i64,
    #[serde(rename = "uShort")]
    pub u_short: u16,
    #[serde(rename = "uInt")]
    pub u_int: u32,
    #[serde(rename = "uLong")]
    pub u_long: u64,
    pub float: f32,
    pub double: f64,
    pub decimal: f64,
    pub string: String,
    #[serde(rename = "dateTime")]
    pub date_time: String,
    #[serde(rename = "timeSpan")]
    pub time_span: String,
    #[serde(rename = "dateTimeOffset")]
    pub date_time_offset: String,
    pub guid: String,
    pub char: char,
    #[serde(rename = "keyValuePair")]
    pub key_value_pair: KeyValuePair<String, String>,
    #[serde(rename = "nullableDateTime")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nullable_date_time: Option<String>,
    #[serde(rename = "nullableTimeSpan")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nullable_time_span: Option<String>,
    #[serde(rename = "stringList")]
    pub string_list: Vec<String>,
    #[serde(rename = "stringArray")]
    pub string_array: Vec<String>,
    #[serde(rename = "stringMap")]
    pub string_map: HashMap<String, String>,
    #[serde(rename = "intStringMap")]
    pub int_string_map: HashMap<i32, String>,
    #[serde(rename = "subType")]
    pub sub_type: SubType,
}

impl IRequest for AllTypes {
    const NAME: &'static str = "AllTypes";
    const VERB: &'static str = "POST";
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct AllCollectionTypes {
    #[serde(rename = "intArray")]
    pub int_array: Vec<i32>,
    #[serde(rename = "intList")]
    pub int_list: Vec<i32>,
    #[serde(rename = "stringArray")]
    pub string_array: Vec<String>,
    #[serde(rename = "stringList")]
    pub string_list: Vec<String>,
    #[serde(rename = "floatArray")]
    pub float_array: Vec<f32>,
    #[serde(rename = "doubleList")]
    pub double_list: Vec<f64>,
    #[serde(rename = "byteArray")]
    pub byte_array: Vec<u8>,
    #[serde(rename = "charArray")]
    pub char_array: Vec<char>,
    #[serde(rename = "decimalList")]
    pub decimal_list: Vec<f64>,
    #[serde(rename = "pocoArray")]
    pub poco_array: Vec<Poco>,
    #[serde(rename = "pocoList")]
    pub poco_list: Vec<Poco>,
    #[serde(rename = "pocoLookup")]
    pub poco_lookup: HashMap<String, Vec<Poco>>,
    #[serde(rename = "pocoLookupMap")]
    pub poco_lookup_map: HashMap<String, Vec<HashMap<String, Poco>>>,
}

impl IRequest for AllCollectionTypes {
    const NAME: &'static str = "AllCollectionTypes";
    const VERB: &'static str = "POST";
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloAllTypesResponse {
    pub result: String,
    #[serde(rename = "allTypes")]
    pub all_types: AllTypes,
    #[serde(rename = "allCollectionTypes")]
    pub all_collection_types: AllCollectionTypes,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct SubAllTypes {
    #[serde(flatten)]
    pub all_types_base: AllTypesBase,
    pub hierarchy: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloDateTime {
    #[serde(rename = "dateTime")]
    pub date_time: String,
}

impl IRequest for HelloDateTime {
    const NAME: &'static str = "HelloDateTime";
    const VERB: &'static str = "POST";
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloWithDataContractResponse {
    pub result: String,
}

/// Description on HelloWithDescriptionResponse type
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloWithDescriptionResponse {
    pub result: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloWithInheritanceResponse {
    #[serde(flatten)]
    pub hello_response_base: HelloResponseBase,
    pub result: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloWithAlternateReturnResponse {
    #[serde(flatten)]
    pub hello_with_return_response: HelloWithReturnResponse,
    #[serde(rename = "altResult")]
    pub alt_result: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloWithRouteResponse {
    pub result: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloWithTypeResponse {
    pub result: HelloType,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloInnerTypesResponse {
    #[serde(rename = "innerType")]
    pub inner_type: InnerType,
    #[serde(rename = "innerEnum")]
    pub inner_enum: InnerEnum,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloVerbResponse {
    pub result: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct EnumResponse {
    pub operator: ScopeType,
}

// Route("/hellotypes/{Name}")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloTypes {
    pub string: String,
    pub bool: bool,
    pub int: i32,
}

impl IRequest for HelloTypes {
    const NAME: &'static str = "HelloTypes";
    const VERB: &'static str = "POST";
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloZipResponse {
    pub result: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct PingResponse {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub responses: Option<HashMap<String, ResponseStatus>>,
    #[serde(rename = "responseStatus")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub response_status: Option<ResponseStatus>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct RequiresRoleResponse {
    pub result: String,
    #[serde(rename = "responseStatus")]
    pub response_status: ResponseStatus,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct SendVerbResponse {
    pub id: i32,
    #[serde(rename = "pathInfo")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path_info: Option<String>,
    #[serde(rename = "requestMethod")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_method: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct GetSessionResponse {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<CustomUserSession>,
    #[serde(rename = "unAuthInfo")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub un_auth_info: Option<UnAuthInfo>,
    #[serde(rename = "responseStatus")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub response_status: Option<ResponseStatus>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct GetStuffResponse {
    #[serde(rename = "summaryDate")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary_date: Option<String>,
    #[serde(rename = "summaryEndDate")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary_end_date: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub symbol: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(rename = "isEnabled")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_enabled: Option<bool>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct StoreLogsResponse {
    #[serde(rename = "existingLogs")]
    pub existing_logs: Vec<Logger>,
    #[serde(rename = "responseStatus")]
    pub response_status: ResponseStatus,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct TestAuthResponse {
    #[serde(rename = "userId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    #[serde(rename = "sessionId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    #[serde(rename = "userName")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_name: Option<String>,
    #[serde(rename = "displayName")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    #[serde(rename = "responseStatus")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub response_status: Option<ResponseStatus>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct RequiresAdmin {
    pub id: i32,
}

impl IRequest for RequiresAdmin {
    const NAME: &'static str = "RequiresAdmin";
    const VERB: &'static str = "POST";
}

// Route("/custom")
// Route("/custom/{Data}")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct CustomRoute {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<String>,
}

impl IRequest for CustomRoute {
    const NAME: &'static str = "CustomRoute";
    const VERB: &'static str = "POST";
}

// Route("/wait/{ForMs}")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct Wait {
    #[serde(rename = "forMs")]
    pub for_ms: i32,
}

impl IRequest for Wait {
    const NAME: &'static str = "Wait";
    const VERB: &'static str = "POST";
}

// Route("/echo/types")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct EchoTypes {
    pub byte: u8,
    pub short: i16,
    pub int: i32,
    pub long: i64,
    #[serde(rename = "uShort")]
    pub u_short: u16,
    #[serde(rename = "uInt")]
    pub u_int: u32,
    #[serde(rename = "uLong")]
    pub u_long: u64,
    pub float: f32,
    pub double: f64,
    pub decimal: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub string: Option<String>,
    #[serde(rename = "dateTime")]
    pub date_time: String,
    #[serde(rename = "timeSpan")]
    pub time_span: String,
    #[serde(rename = "dateTimeOffset")]
    pub date_time_offset: String,
    pub guid: String,
    pub char: char,
}

impl IRequest for EchoTypes {
    const NAME: &'static str = "EchoTypes";
    const VERB: &'static str = "POST";
}

// Route("/echo/collections")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct EchoCollections {
    #[serde(rename = "stringList")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub string_list: Option<Vec<String>>,
    #[serde(rename = "stringArray")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub string_array: Option<Vec<String>>,
    #[serde(rename = "stringMap")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub string_map: Option<HashMap<String, String>>,
    #[serde(rename = "intStringMap")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub int_string_map: Option<HashMap<i32, String>>,
}

impl IRequest for EchoCollections {
    const NAME: &'static str = "EchoCollections";
    const VERB: &'static str = "POST";
}

// Route("/echo/complex")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct EchoComplexTypes {
    #[serde(rename = "subType")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sub_type: Option<SubType>,
    #[serde(rename = "subTypes")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sub_types: Option<Vec<SubType>>,
    #[serde(rename = "subTypeMap")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sub_type_map: Option<HashMap<String, SubType>>,
    #[serde(rename = "stringMap")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub string_map: Option<HashMap<String, String>>,
    #[serde(rename = "intStringMap")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub int_string_map: Option<HashMap<i32, String>>,
}

impl IRequest for EchoComplexTypes {
    const NAME: &'static str = "EchoComplexTypes";
    const VERB: &'static str = "POST";
}

// Route("/rockstars", "POST")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct StoreRockstars(pub Vec<Rockstar>);

impl IRequest for StoreRockstars {
    const NAME: &'static str = "StoreRockstars";
    const VERB: &'static str = "POST";
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct ChatResponse {
    /// A unique identifier for the chat completion.
    pub id: String,
    /// A list of chat completion choices. Can be more than one if n is greater than 1.
    pub choices: Vec<Choice>,
    /// The Unix timestamp (in seconds) of when the chat completion was created.
    pub created: i64,
    /// The model used for the chat completion.
    pub model: String,
    /// This fingerprint represents the backend configuration that the model runs with.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub system_fingerprint: Option<String>,
    /// The object type, which is always chat.completion.
    pub object: String,
    /// Specifies the processing type used for serving the request.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub service_tier: Option<String>,
    /// Usage statistics for the completion request.
    pub usage: AiUsage,
    /// The provider used for the chat completion.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    /// Total cost of the completion in USD, accumulated across every request in the tool loop.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost: Option<f64>,
    /// The assistant and tool messages exchanged during the tool-execution loop, in order.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_history: Option<Vec<ChoiceMessage>>,
    /// Set of 16 key-value pairs that can be attached to an object. This can be useful for storing additional information about the object in a structured format.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<HashMap<String, String>>,
    #[serde(rename = "responseStatus")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub response_status: Option<ResponseStatus>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct RockstarWithIdResponse {
    pub id: i32,
    #[serde(rename = "responseStatus")]
    pub response_status: ResponseStatus,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct RockstarWithIdAndResultResponse {
    pub id: i32,
    pub result: RockstarAuto,
    #[serde(rename = "responseStatus")]
    pub response_status: ResponseStatus,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct RockstarWithIdAndCountResponse {
    pub id: i32,
    pub count: i32,
    #[serde(rename = "responseStatus")]
    pub response_status: ResponseStatus,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct RockstarWithIdAndRowVersionResponse {
    pub id: i32,
    #[serde(rename = "rowVersion")]
    pub row_version: u32,
    #[serde(rename = "responseStatus")]
    pub response_status: ResponseStatus,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct QueryItems {
    #[serde(flatten)]
    pub query_db: QueryDb,
}

impl IRequest for QueryItems {
    const NAME: &'static str = "QueryItems";
    const VERB: &'static str = "GET";
}
impl IReturn for QueryItems {
    type Response = QueryResponse<Poco>;
}

// Route("/channels/{Channel}/raw")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct PostRawToChannel {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    #[serde(rename = "toUserId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_user_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub channel: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
}

impl IRequest for PostRawToChannel {
    const NAME: &'static str = "PostRawToChannel";
    const VERB: &'static str = "POST";
}
impl IReturnVoid for PostRawToChannel {}

// Route("/channels/{Channel}/chat")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct PostChatToChannel {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    #[serde(rename = "toUserId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_user_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub channel: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
}

impl IRequest for PostChatToChannel {
    const NAME: &'static str = "PostChatToChannel";
    const VERB: &'static str = "POST";
}
impl IReturn for PostChatToChannel {
    type Response = ChatMessage;
}

// Route("/chathistory")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct GetChatHistory {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub channels: Option<Vec<String>>,
    #[serde(rename = "afterId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub take: Option<i32>,
}

impl IRequest for GetChatHistory {
    const NAME: &'static str = "GetChatHistory";
    const VERB: &'static str = "POST";
}
impl IReturn for GetChatHistory {
    type Response = GetChatHistoryResponse;
}

// Route("/reset")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct ClearChatHistory {}

impl IRequest for ClearChatHistory {
    const NAME: &'static str = "ClearChatHistory";
    const VERB: &'static str = "POST";
}
impl IReturnVoid for ClearChatHistory {}

// Route("/reset-serverevents")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct ResetServerEvents {}

impl IRequest for ResetServerEvents {
    const NAME: &'static str = "ResetServerEvents";
    const VERB: &'static str = "POST";
}
impl IReturnVoid for ResetServerEvents {}

// Route("/channels/{Channel}/object")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct PostObjectToChannel {
    #[serde(rename = "toUserId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_user_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub channel: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    #[serde(rename = "customType")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_type: Option<CustomType>,
    #[serde(rename = "setterType")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub setter_type: Option<SetterType>,
}

impl IRequest for PostObjectToChannel {
    const NAME: &'static str = "PostObjectToChannel";
    const VERB: &'static str = "POST";
}
impl IReturnVoid for PostObjectToChannel {}

// Route("/account")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct GetUserDetails {}

impl IRequest for GetUserDetails {
    const NAME: &'static str = "GetUserDetails";
    const VERB: &'static str = "GET";
}
impl IReturn for GetUserDetails {
    type Response = GetUserDetailsResponse;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct CustomHttpError {
    #[serde(rename = "statusCode")]
    pub status_code: i32,
    #[serde(rename = "statusDescription")]
    pub status_description: String,
}

impl IRequest for CustomHttpError {
    const NAME: &'static str = "CustomHttpError";
    const VERB: &'static str = "POST";
}
impl IReturn for CustomHttpError {
    type Response = CustomHttpErrorResponse;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct AltQueryItems {
    pub name: String,
}

impl IRequest for AltQueryItems {
    const NAME: &'static str = "AltQueryItems";
    const VERB: &'static str = "POST";
}
impl IReturn for AltQueryItems {
    type Response = QueryResponseAlt<Item>;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct GetItems {}

impl IRequest for GetItems {
    const NAME: &'static str = "GetItems";
    const VERB: &'static str = "GET";
}
impl IReturn for GetItems {
    type Response = Items;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct GetNakedItems {}

impl IRequest for GetNakedItems {
    const NAME: &'static str = "GetNakedItems";
    const VERB: &'static str = "GET";
}
impl IReturn for GetNakedItems {
    type Response = Vec<Item>;
}

// ValidateRequest(Validator="IsAuthenticated")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct DeclarativeValidationAuth {
    pub name: String,
}

impl IRequest for DeclarativeValidationAuth {
    const NAME: &'static str = "DeclarativeValidationAuth";
    const VERB: &'static str = "POST";
}
impl IReturnVoid for DeclarativeValidationAuth {}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct DeclarativeCollectiveValidationTest {
    // Validate(Validator="NotEmpty")
    // Validate(Validator="MaximumLength(20)")
    pub site: String,
    #[serde(rename = "declarativeValidations")]
    pub declarative_validations: Vec<DeclarativeChildValidation>,
    #[serde(rename = "fluentValidations")]
    pub fluent_validations: Vec<FluentChildValidation>,
}

impl IRequest for DeclarativeCollectiveValidationTest {
    const NAME: &'static str = "DeclarativeCollectiveValidationTest";
    const VERB: &'static str = "POST";
}
impl IReturn for DeclarativeCollectiveValidationTest {
    type Response = EmptyResponse;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct DeclarativeSingleValidationTest {
    // Validate(Validator="NotEmpty")
    // Validate(Validator="MaximumLength(20)")
    pub site: String,
    #[serde(rename = "declarativeSingleValidation")]
    pub declarative_single_validation: DeclarativeSingleValidation,
    #[serde(rename = "fluentSingleValidation")]
    pub fluent_single_validation: FluentSingleValidation,
}

impl IRequest for DeclarativeSingleValidationTest {
    const NAME: &'static str = "DeclarativeSingleValidationTest";
    const VERB: &'static str = "POST";
}
impl IReturn for DeclarativeSingleValidationTest {
    type Response = EmptyResponse;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct DummyTypes {
    #[serde(rename = "helloResponses")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hello_responses: Option<Vec<HelloResponse>>,
    #[serde(rename = "listResult")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub list_result: Option<Vec<ListResult>>,
    #[serde(rename = "arrayResult")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub array_result: Option<Vec<ArrayResult>>,
    #[serde(rename = "cancelRequest")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cancel_request: Option<CancelRequest>,
    #[serde(rename = "cancelRequestResponse")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cancel_request_response: Option<CancelRequestResponse>,
    #[serde(rename = "updateEventSubscriber")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub update_event_subscriber: Option<UpdateEventSubscriber>,
    #[serde(rename = "updateEventSubscriberResponse")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub update_event_subscriber_response: Option<UpdateEventSubscriberResponse>,
    #[serde(rename = "getApiKeys")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub get_api_keys: Option<GetApiKeys>,
    #[serde(rename = "getApiKeysResponse")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub get_api_keys_response: Option<GetApiKeysResponse>,
    #[serde(rename = "regenerateApiKeys")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub regenerate_api_keys: Option<RegenerateApiKeys>,
    #[serde(rename = "regenerateApiKeysResponse")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub regenerate_api_keys_response: Option<RegenerateApiKeysResponse>,
    #[serde(rename = "userApiKey")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_api_key: Option<UserApiKey>,
    #[serde(rename = "convertSessionToToken")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub convert_session_to_token: Option<ConvertSessionToToken>,
    #[serde(rename = "convertSessionToTokenResponse")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub convert_session_to_token_response: Option<ConvertSessionToTokenResponse>,
    #[serde(rename = "getAccessToken")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub get_access_token: Option<GetAccessToken>,
    #[serde(rename = "getAccessTokenResponse")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub get_access_token_response: Option<GetAccessTokenResponse>,
    #[serde(rename = "navItem")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nav_item: Option<NavItem>,
    #[serde(rename = "getNavItems")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub get_nav_items: Option<GetNavItems>,
    #[serde(rename = "getNavItemsResponse")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub get_nav_items_response: Option<GetNavItemsResponse>,
    #[serde(rename = "emptyResponse")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub empty_response: Option<EmptyResponse>,
    #[serde(rename = "idResponse")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id_response: Option<IdResponse>,
    #[serde(rename = "stringResponse")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub string_response: Option<StringResponse>,
    #[serde(rename = "stringsResponse")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strings_response: Option<StringsResponse>,
    #[serde(rename = "auditBase")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audit_base: Option<AuditBase>,
}

impl IRequest for DummyTypes {
    const NAME: &'static str = "DummyTypes";
    const VERB: &'static str = "POST";
}
impl IReturnVoid for DummyTypes {}

// Route("/throwhttperror/{Status}")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct ThrowHttpError {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<i32>,
    pub message: String,
}

impl IRequest for ThrowHttpError {
    const NAME: &'static str = "ThrowHttpError";
    const VERB: &'static str = "POST";
}
impl IReturnVoid for ThrowHttpError {}

// Route("/throw404")
// Route("/throw404/{Message}")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct Throw404 {
    pub message: String,
}

impl IRequest for Throw404 {
    const NAME: &'static str = "Throw404";
    const VERB: &'static str = "POST";
}
impl IReturnVoid for Throw404 {}

// Route("/throwcustom400")
// Route("/throwcustom400/{Message}")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct ThrowCustom400 {
    pub message: String,
}

impl IRequest for ThrowCustom400 {
    const NAME: &'static str = "ThrowCustom400";
    const VERB: &'static str = "POST";
}
impl IReturnVoid for ThrowCustom400 {}

// Route("/returncustom400")
// Route("/returncustom400/{Message}")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct ReturnCustom400 {
    pub message: String,
}

impl IRequest for ReturnCustom400 {
    const NAME: &'static str = "ReturnCustom400";
    const VERB: &'static str = "POST";
}
impl IReturn for ReturnCustom400 {
    type Response = ReturnCustom400Response;
}

// Route("/throw/{Type}")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct ThrowType {
    pub r#type: String,
    pub message: String,
}

impl IRequest for ThrowType {
    const NAME: &'static str = "ThrowType";
    const VERB: &'static str = "POST";
}
impl IReturn for ThrowType {
    type Response = ThrowTypeResponse;
}

// Route("/throwvalidation")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct ThrowValidation {
    pub age: i32,
    pub required: String,
    pub email: String,
}

impl IRequest for ThrowValidation {
    const NAME: &'static str = "ThrowValidation";
    const VERB: &'static str = "POST";
}
impl IReturn for ThrowValidation {
    type Response = ThrowValidationResponse;
}

// Route("/throwbusinesserror")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct ThrowBusinessError {}

impl IRequest for ThrowBusinessError {
    const NAME: &'static str = "ThrowBusinessError";
    const VERB: &'static str = "POST";
}
impl IReturn for ThrowBusinessError {
    type Response = ThrowBusinessErrorResponse;
}

/// Convert speech to text
// Api(Description="Convert speech to text")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct SpeechToText {
    /// The audio stream containing the speech to be transcribed
    // ApiMember(Description="The audio stream containing the speech to be transcribed")
    // Required
    pub audio: String,
    /// Optional client-provided identifier for the request
    // ApiMember(Description="Optional client-provided identifier for the request")
    #[serde(rename = "refId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ref_id: Option<String>,
    /// Tag to identify the request
    // ApiMember(Description="Tag to identify the request")
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
}

impl IRequest for SpeechToText {
    const NAME: &'static str = "SpeechToText";
    const VERB: &'static str = "POST";
}
impl IReturn for SpeechToText {
    type Response = TextGenerationResponse;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct TestFileUploads {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<i32>,
    #[serde(rename = "refId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ref_id: Option<String>,
}

impl IRequest for TestFileUploads {
    const NAME: &'static str = "TestFileUploads";
    const VERB: &'static str = "POST";
}
impl IReturn for TestFileUploads {
    type Response = TestFileUploadsResponse;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct RootPathRoutes {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
}

impl IRequest for RootPathRoutes {
    const NAME: &'static str = "RootPathRoutes";
    const VERB: &'static str = "POST";
}
impl IReturnVoid for RootPathRoutes {}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct GetAccount {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
}

impl IRequest for GetAccount {
    const NAME: &'static str = "GetAccount";
    const VERB: &'static str = "POST";
}
impl IReturn for GetAccount {
    type Response = Account;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct GetProject {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
}

impl IRequest for GetProject {
    const NAME: &'static str = "GetProject";
    const VERB: &'static str = "POST";
}
impl IReturn for GetProject {
    type Response = Project;
}

// Route("/image-stream")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct ImageAsStream {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
}

impl IRequest for ImageAsStream {
    const NAME: &'static str = "ImageAsStream";
    const VERB: &'static str = "POST";
}
impl IReturn for ImageAsStream {
    type Response = Vec<u8>;
}

// Route("/image-bytes")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct ImageAsBytes {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
}

impl IRequest for ImageAsBytes {
    const NAME: &'static str = "ImageAsBytes";
    const VERB: &'static str = "POST";
}
impl IReturn for ImageAsBytes {
    type Response = Vec<u8>;
}

// Route("/image-custom")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct ImageAsCustomResult {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
}

impl IRequest for ImageAsCustomResult {
    const NAME: &'static str = "ImageAsCustomResult";
    const VERB: &'static str = "POST";
}
impl IReturn for ImageAsCustomResult {
    type Response = Vec<u8>;
}

// Route("/image-response")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct ImageWriteToResponse {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
}

impl IRequest for ImageWriteToResponse {
    const NAME: &'static str = "ImageWriteToResponse";
    const VERB: &'static str = "POST";
}
impl IReturn for ImageWriteToResponse {
    type Response = Vec<u8>;
}

// Route("/image-file")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct ImageAsFile {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
}

impl IRequest for ImageAsFile {
    const NAME: &'static str = "ImageAsFile";
    const VERB: &'static str = "POST";
}
impl IReturn for ImageAsFile {
    type Response = Vec<u8>;
}

// Route("/image-redirect")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct ImageAsRedirect {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
}

impl IRequest for ImageAsRedirect {
    const NAME: &'static str = "ImageAsRedirect";
    const VERB: &'static str = "POST";
}
impl IReturnVoid for ImageAsRedirect {}

// Route("/hello-image/{Name}")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloImage {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<i32>,
    #[serde(rename = "fontSize")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub font_size: Option<i32>,
    #[serde(rename = "fontFamily")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub font_family: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foreground: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background: Option<String>,
}

impl IRequest for HelloImage {
    const NAME: &'static str = "HelloImage";
    const VERB: &'static str = "GET";
}
impl IReturn for HelloImage {
    type Response = Vec<u8>;
}

// Route("/secured")
// ValidateRequest(Validator="IsAuthenticated")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct Secured {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl IRequest for Secured {
    const NAME: &'static str = "Secured";
    const VERB: &'static str = "POST";
}
impl IReturn for Secured {
    type Response = SecuredResponse;
}

// Route("/jwt")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct CreateJwt {
    #[serde(flatten)]
    pub auth_user_session: AuthUserSession,
    #[serde(rename = "jwtExpiry")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub jwt_expiry: Option<String>,
}

impl IRequest for CreateJwt {
    const NAME: &'static str = "CreateJwt";
    const VERB: &'static str = "POST";
}
impl IReturn for CreateJwt {
    type Response = CreateJwtResponse;
}

// Route("/jwt-refresh")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct CreateRefreshJwt {
    #[serde(rename = "userAuthId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_auth_id: Option<String>,
    #[serde(rename = "jwtExpiry")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub jwt_expiry: Option<String>,
}

impl IRequest for CreateRefreshJwt {
    const NAME: &'static str = "CreateRefreshJwt";
    const VERB: &'static str = "POST";
}
impl IReturn for CreateRefreshJwt {
    type Response = CreateRefreshJwtResponse;
}

// Route("/jwt-invalidate")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct InvalidateLastAccessToken {}

impl IRequest for InvalidateLastAccessToken {
    const NAME: &'static str = "InvalidateLastAccessToken";
    const VERB: &'static str = "POST";
}
impl IReturn for InvalidateLastAccessToken {
    type Response = EmptyResponse;
}

// Route("/logs")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct ViewLogs {
    pub clear: bool,
}

impl IRequest for ViewLogs {
    const NAME: &'static str = "ViewLogs";
    const VERB: &'static str = "POST";
}
impl IReturn for ViewLogs {
    type Response = String;
}

// Route("/metadatatest")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct MetadataTest {
    pub id: i32,
}

impl IRequest for MetadataTest {
    const NAME: &'static str = "MetadataTest";
    const VERB: &'static str = "POST";
}
impl IReturn for MetadataTest {
    type Response = MetadataTestResponse;
}

// Route("/metadatatest-array")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct MetadataTestArray {
    pub id: i32,
}

impl IRequest for MetadataTestArray {
    const NAME: &'static str = "MetadataTestArray";
    const VERB: &'static str = "POST";
}
impl IReturn for MetadataTestArray {
    type Response = Vec<MetadataTestChild>;
}

// Route("/example", "GET")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct GetExample {}

impl IRequest for GetExample {
    const NAME: &'static str = "GetExample";
    const VERB: &'static str = "GET";
}
impl IReturn for GetExample {
    type Response = GetExampleResponse;
}

// Route("/messages/{Id}", "GET")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct RequestMessage {
    pub id: i32,
}

impl IRequest for RequestMessage {
    const NAME: &'static str = "RequestMessage";
    const VERB: &'static str = "GET";
}
impl IReturn for RequestMessage {
    type Response = Message;
}

// Route("/randomids")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct GetRandomIds {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub take: Option<i32>,
}

impl IRequest for GetRandomIds {
    const NAME: &'static str = "GetRandomIds";
    const VERB: &'static str = "POST";
}
impl IReturn for GetRandomIds {
    type Response = GetRandomIdsResponse;
}

// Route("/textfile-test")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct TextFileTest {
    #[serde(rename = "asAttachment")]
    pub as_attachment: bool,
}

impl IRequest for TextFileTest {
    const NAME: &'static str = "TextFileTest";
    const VERB: &'static str = "POST";
}
impl IReturnVoid for TextFileTest {}

// Route("/return/text")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct ReturnText {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

impl IRequest for ReturnText {
    const NAME: &'static str = "ReturnText";
    const VERB: &'static str = "POST";
}
impl IReturnVoid for ReturnText {}

// Route("/return/html")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct ReturnHtml {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

impl IRequest for ReturnHtml {
    const NAME: &'static str = "ReturnHtml";
    const VERB: &'static str = "POST";
}
impl IReturnVoid for ReturnHtml {}

// Route("/hello")
// Route("/hello/{Name}")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct Hello {
    // Required
    pub name: String,
    pub title: String,
}

impl IRequest for Hello {
    const NAME: &'static str = "Hello";
    const VERB: &'static str = "POST";
}
impl IReturn for Hello {
    type Response = HelloResponse;
}

// Route("/hello-secure/{Name}")
// ValidateRequest(Validator="IsAuthenticated")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloSecure {
    pub name: String,
}

impl IRequest for HelloSecure {
    const NAME: &'static str = "HelloSecure";
    const VERB: &'static str = "POST";
}
impl IReturn for HelloSecure {
    type Response = HelloResponse;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloWithNestedClass {
    pub name: String,
    #[serde(rename = "nestedClassProp")]
    pub nested_class_prop: NestedClass,
}

impl IRequest for HelloWithNestedClass {
    const NAME: &'static str = "HelloWithNestedClass";
    const VERB: &'static str = "GET";
}
impl IReturn for HelloWithNestedClass {
    type Response = HelloResponse;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloList {
    pub names: Vec<String>,
}

impl IRequest for HelloList {
    const NAME: &'static str = "HelloList";
    const VERB: &'static str = "POST";
}
impl IReturn for HelloList {
    type Response = Vec<ListResult>;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloArray {
    pub names: Vec<String>,
}

impl IRequest for HelloArray {
    const NAME: &'static str = "HelloArray";
    const VERB: &'static str = "POST";
}
impl IReturn for HelloArray {
    type Response = Vec<ArrayResult>;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloMap {
    pub names: Vec<String>,
}

impl IRequest for HelloMap {
    const NAME: &'static str = "HelloMap";
    const VERB: &'static str = "POST";
}
impl IReturn for HelloMap {
    type Response = HashMap<String, ArrayResult>;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloQueryResponse {
    pub names: Vec<String>,
}

impl IRequest for HelloQueryResponse {
    const NAME: &'static str = "HelloQueryResponse";
    const VERB: &'static str = "POST";
}
impl IReturn for HelloQueryResponse {
    type Response = QueryResponse<String>;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloWithEnum {
    #[serde(rename = "enumProp")]
    pub enum_prop: EnumType,
    #[serde(rename = "enumTypeFlags")]
    pub enum_type_flags: EnumTypeFlags,
    #[serde(rename = "enumWithValues")]
    pub enum_with_values: EnumWithValues,
    #[serde(rename = "nullableEnumProp")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nullable_enum_prop: Option<EnumType>,
    #[serde(rename = "enumFlags")]
    pub enum_flags: EnumFlags,
    #[serde(rename = "enumAsInt")]
    pub enum_as_int: EnumAsInt,
    #[serde(rename = "enumStyle")]
    pub enum_style: EnumStyle,
    #[serde(rename = "enumStyleMembers")]
    pub enum_style_members: EnumStyleMembers,
}

impl IRequest for HelloWithEnum {
    const NAME: &'static str = "HelloWithEnum";
    const VERB: &'static str = "POST";
}
impl IReturnVoid for HelloWithEnum {}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloWithEnumList {
    #[serde(rename = "enumProp")]
    pub enum_prop: Vec<EnumType>,
    #[serde(rename = "enumWithValues")]
    pub enum_with_values: Vec<EnumWithValues>,
    #[serde(rename = "nullableEnumProp")]
    pub nullable_enum_prop: Vec<Option<EnumType>>,
    #[serde(rename = "enumFlags")]
    pub enum_flags: Vec<EnumFlags>,
    #[serde(rename = "enumStyle")]
    pub enum_style: Vec<EnumStyle>,
}

impl IRequest for HelloWithEnumList {
    const NAME: &'static str = "HelloWithEnumList";
    const VERB: &'static str = "POST";
}
impl IReturnVoid for HelloWithEnumList {}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloWithEnumMap {
    #[serde(rename = "enumProp")]
    pub enum_prop: HashMap<EnumType, EnumType>,
    #[serde(rename = "enumWithValues")]
    pub enum_with_values: HashMap<EnumWithValues, EnumWithValues>,
    #[serde(rename = "nullableEnumProp")]
    pub nullable_enum_prop: HashMap<Option<EnumType>, Option<EnumType>>,
    #[serde(rename = "enumFlags")]
    pub enum_flags: HashMap<EnumFlags, EnumFlags>,
    #[serde(rename = "enumStyle")]
    pub enum_style: HashMap<EnumStyle, EnumStyle>,
}

impl IRequest for HelloWithEnumMap {
    const NAME: &'static str = "HelloWithEnumMap";
    const VERB: &'static str = "POST";
}
impl IReturnVoid for HelloWithEnumMap {}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloExternal {
    pub name: String,
}

impl IRequest for HelloExternal {
    const NAME: &'static str = "HelloExternal";
    const VERB: &'static str = "POST";
}
impl IReturnVoid for HelloExternal {}

/// AllowedAttributes Description
// Route("/allowed-attributes", "GET")
// Api(Description="AllowedAttributes Description")
// ApiResponse(Description="Your request was not understood", StatusCode=400)
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct AllowedAttributes {
    /// Range Description
    // ApiMember(DataType="double", Description="Range Description", IsRequired=true, ParameterType="path")
    #[serde(rename = "aliased")]
    pub range: f64,
}

impl IRequest for AllowedAttributes {
    const NAME: &'static str = "AllowedAttributes";
    const VERB: &'static str = "GET";
}
impl IReturnVoid for AllowedAttributes {}

// Route("/all-types")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloAllTypes {
    pub name: String,
    #[serde(rename = "allTypes")]
    pub all_types: AllTypes,
    #[serde(rename = "allCollectionTypes")]
    pub all_collection_types: AllCollectionTypes,
}

impl IRequest for HelloAllTypes {
    const NAME: &'static str = "HelloAllTypes";
    const VERB: &'static str = "POST";
}
impl IReturn for HelloAllTypes {
    type Response = HelloAllTypesResponse;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloSubAllTypes {
    #[serde(flatten)]
    pub all_types_base: AllTypesBase,
    pub hierarchy: i32,
}

impl IRequest for HelloSubAllTypes {
    const NAME: &'static str = "HelloSubAllTypes";
    const VERB: &'static str = "POST";
}
impl IReturn for HelloSubAllTypes {
    type Response = SubAllTypes;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloString {
    pub name: String,
}

impl IRequest for HelloString {
    const NAME: &'static str = "HelloString";
    const VERB: &'static str = "POST";
}
impl IReturn for HelloString {
    type Response = String;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloVoid {
    pub name: String,
}

impl IRequest for HelloVoid {
    const NAME: &'static str = "HelloVoid";
    const VERB: &'static str = "POST";
}
impl IReturnVoid for HelloVoid {}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloWithDataContract {
    pub name: String,
    pub id: i32,
}

impl IRequest for HelloWithDataContract {
    const NAME: &'static str = "HelloWithDataContract";
    const VERB: &'static str = "POST";
}
impl IReturn for HelloWithDataContract {
    type Response = HelloWithDataContractResponse;
}

/// Description on HelloWithDescription type
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloWithDescription {
    pub name: String,
}

impl IRequest for HelloWithDescription {
    const NAME: &'static str = "HelloWithDescription";
    const VERB: &'static str = "POST";
}
impl IReturn for HelloWithDescription {
    type Response = HelloWithDescriptionResponse;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloWithInheritance {
    #[serde(flatten)]
    pub hello_base: HelloBase,
    pub name: String,
}

impl IRequest for HelloWithInheritance {
    const NAME: &'static str = "HelloWithInheritance";
    const VERB: &'static str = "POST";
}
impl IReturn for HelloWithInheritance {
    type Response = HelloWithInheritanceResponse;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloWithGenericInheritance {
    #[serde(flatten)]
    pub hello_base: HelloBase_1<Poco>,
    pub result: String,
}

impl IRequest for HelloWithGenericInheritance {
    const NAME: &'static str = "HelloWithGenericInheritance";
    const VERB: &'static str = "POST";
}
impl IReturnVoid for HelloWithGenericInheritance {}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloWithGenericInheritance2 {
    #[serde(flatten)]
    pub hello_base: HelloBase_1<Hello>,
    pub result: String,
}

impl IRequest for HelloWithGenericInheritance2 {
    const NAME: &'static str = "HelloWithGenericInheritance2";
    const VERB: &'static str = "POST";
}
impl IReturnVoid for HelloWithGenericInheritance2 {}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloWithReturn {
    pub name: String,
}

impl IRequest for HelloWithReturn {
    const NAME: &'static str = "HelloWithReturn";
    const VERB: &'static str = "POST";
}
impl IReturn for HelloWithReturn {
    type Response = HelloWithAlternateReturnResponse;
}

// Route("/helloroute")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloWithRoute {
    pub name: String,
}

impl IRequest for HelloWithRoute {
    const NAME: &'static str = "HelloWithRoute";
    const VERB: &'static str = "POST";
}
impl IReturn for HelloWithRoute {
    type Response = HelloWithRouteResponse;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloWithType {
    pub name: String,
}

impl IRequest for HelloWithType {
    const NAME: &'static str = "HelloWithType";
    const VERB: &'static str = "POST";
}
impl IReturn for HelloWithType {
    type Response = HelloWithTypeResponse;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloInterface {
    pub poco: Value,
    #[serde(rename = "emptyInterface")]
    pub empty_interface: Value,
    #[serde(rename = "emptyClass")]
    pub empty_class: EmptyClass,
}

impl IRequest for HelloInterface {
    const NAME: &'static str = "HelloInterface";
    const VERB: &'static str = "POST";
}
impl IReturnVoid for HelloInterface {}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloInnerTypes {}

impl IRequest for HelloInnerTypes {
    const NAME: &'static str = "HelloInnerTypes";
    const VERB: &'static str = "POST";
}
impl IReturn for HelloInnerTypes {
    type Response = HelloInnerTypesResponse;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloBuiltin {
    #[serde(rename = "dayOfWeek")]
    pub day_of_week: DayOfWeek,
}

impl IRequest for HelloBuiltin {
    const NAME: &'static str = "HelloBuiltin";
    const VERB: &'static str = "POST";
}
impl IReturnVoid for HelloBuiltin {}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloGet {
    pub id: i32,
}

impl IRequest for HelloGet {
    const NAME: &'static str = "HelloGet";
    const VERB: &'static str = "GET";
}
impl IReturn for HelloGet {
    type Response = HelloVerbResponse;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloPost {
    #[serde(flatten)]
    pub hello_base: HelloBase,
}

impl IRequest for HelloPost {
    const NAME: &'static str = "HelloPost";
    const VERB: &'static str = "POST";
}
impl IReturn for HelloPost {
    type Response = HelloVerbResponse;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloPut {
    pub id: i32,
}

impl IRequest for HelloPut {
    const NAME: &'static str = "HelloPut";
    const VERB: &'static str = "PUT";
}
impl IReturn for HelloPut {
    type Response = HelloVerbResponse;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloDelete {
    pub id: i32,
}

impl IRequest for HelloDelete {
    const NAME: &'static str = "HelloDelete";
    const VERB: &'static str = "DELETE";
}
impl IReturn for HelloDelete {
    type Response = HelloVerbResponse;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloPatch {
    pub id: i32,
}

impl IRequest for HelloPatch {
    const NAME: &'static str = "HelloPatch";
    const VERB: &'static str = "PATCH";
}
impl IReturn for HelloPatch {
    type Response = HelloVerbResponse;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloReturnVoid {
    pub id: i32,
}

impl IRequest for HelloReturnVoid {
    const NAME: &'static str = "HelloReturnVoid";
    const VERB: &'static str = "POST";
}
impl IReturnVoid for HelloReturnVoid {}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct EnumRequest {
    pub operator: ScopeType,
}

impl IRequest for EnumRequest {
    const NAME: &'static str = "EnumRequest";
    const VERB: &'static str = "PUT";
}
impl IReturn for EnumRequest {
    type Response = EnumResponse;
}

// Route("/hellozip")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloZip {
    pub name: String,
    pub test: Vec<String>,
}

impl IRequest for HelloZip {
    const NAME: &'static str = "HelloZip";
    const VERB: &'static str = "POST";
}
impl IReturn for HelloZip {
    type Response = HelloZipResponse;
}

// Route("/ping")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct Ping {}

impl IRequest for Ping {
    const NAME: &'static str = "Ping";
    const VERB: &'static str = "POST";
}
impl IReturn for Ping {
    type Response = PingResponse;
}

// Route("/reset-connections")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct ResetConnections {}

impl IRequest for ResetConnections {
    const NAME: &'static str = "ResetConnections";
    const VERB: &'static str = "POST";
}
impl IReturnVoid for ResetConnections {}

// Route("/requires-role")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct RequiresRole {}

impl IRequest for RequiresRole {
    const NAME: &'static str = "RequiresRole";
    const VERB: &'static str = "POST";
}
impl IReturn for RequiresRole {
    type Response = RequiresRoleResponse;
}

// Route("/return/string")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct ReturnString {
    pub data: String,
}

impl IRequest for ReturnString {
    const NAME: &'static str = "ReturnString";
    const VERB: &'static str = "POST";
}
impl IReturn for ReturnString {
    type Response = String;
}

// Route("/return/bytes")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct ReturnBytes {
    pub data: Vec<u8>,
}

impl IRequest for ReturnBytes {
    const NAME: &'static str = "ReturnBytes";
    const VERB: &'static str = "POST";
}
impl IReturn for ReturnBytes {
    type Response = Vec<u8>;
}

// Route("/return/stream")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct ReturnStream {
    pub data: Vec<u8>,
}

impl IRequest for ReturnStream {
    const NAME: &'static str = "ReturnStream";
    const VERB: &'static str = "POST";
}
impl IReturn for ReturnStream {
    type Response = Vec<u8>;
}

// Route("/return/json")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct ReturnJson {}

impl IRequest for ReturnJson {
    const NAME: &'static str = "ReturnJson";
    const VERB: &'static str = "POST";
}
impl IReturnVoid for ReturnJson {}

// Route("/return/json/header")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct ReturnJsonHeader {}

impl IRequest for ReturnJsonHeader {
    const NAME: &'static str = "ReturnJsonHeader";
    const VERB: &'static str = "POST";
}
impl IReturnVoid for ReturnJsonHeader {}

// Route("/write/json")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct WriteJson {}

impl IRequest for WriteJson {
    const NAME: &'static str = "WriteJson";
    const VERB: &'static str = "POST";
}
impl IReturnVoid for WriteJson {}

// Route("/Request1", "GET")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct GetRequest1 {}

impl IRequest for GetRequest1 {
    const NAME: &'static str = "GetRequest1";
    const VERB: &'static str = "GET";
}
impl IReturn for GetRequest1 {
    type Response = Vec<ReturnedDto>;
}

// Route("/Request2", "GET")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct GetRequest2 {}

impl IRequest for GetRequest2 {
    const NAME: &'static str = "GetRequest2";
    const VERB: &'static str = "GET";
}
impl IReturn for GetRequest2 {
    type Response = Vec<ReturnedDto>;
}

// Route("/sendjson")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct SendJson {
    pub id: i32,
    pub name: String,
    #[serde(rename = "requestStream")]
    pub request_stream: Vec<u8>,
}

impl IRequest for SendJson {
    const NAME: &'static str = "SendJson";
    const VERB: &'static str = "POST";
}
impl IReturn for SendJson {
    type Response = String;
}

// Route("/sendtext")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct SendText {
    pub id: i32,
    pub name: String,
    #[serde(rename = "contentType")]
    pub content_type: String,
    #[serde(rename = "requestStream")]
    pub request_stream: Vec<u8>,
}

impl IRequest for SendText {
    const NAME: &'static str = "SendText";
    const VERB: &'static str = "POST";
}
impl IReturn for SendText {
    type Response = String;
}

// Route("/sendraw")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct SendRaw {
    pub id: i32,
    pub name: String,
    #[serde(rename = "contentType")]
    pub content_type: String,
    #[serde(rename = "requestStream")]
    pub request_stream: Vec<u8>,
}

impl IRequest for SendRaw {
    const NAME: &'static str = "SendRaw";
    const VERB: &'static str = "POST";
}
impl IReturn for SendRaw {
    type Response = Vec<u8>;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct SendDefault {
    pub id: i32,
}

impl IRequest for SendDefault {
    const NAME: &'static str = "SendDefault";
    const VERB: &'static str = "POST";
}
impl IReturn for SendDefault {
    type Response = SendVerbResponse;
}

// Route("/sendrestget/{Id}", "GET")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct SendRestGet {
    pub id: i32,
}

impl IRequest for SendRestGet {
    const NAME: &'static str = "SendRestGet";
    const VERB: &'static str = "GET";
}
impl IReturn for SendRestGet {
    type Response = SendVerbResponse;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct SendGet {
    pub id: i32,
}

impl IRequest for SendGet {
    const NAME: &'static str = "SendGet";
    const VERB: &'static str = "GET";
}
impl IReturn for SendGet {
    type Response = SendVerbResponse;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct SendPost {
    pub id: i32,
}

impl IRequest for SendPost {
    const NAME: &'static str = "SendPost";
    const VERB: &'static str = "POST";
}
impl IReturn for SendPost {
    type Response = SendVerbResponse;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct SendPut {
    pub id: i32,
}

impl IRequest for SendPut {
    const NAME: &'static str = "SendPut";
    const VERB: &'static str = "PUT";
}
impl IReturn for SendPut {
    type Response = SendVerbResponse;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct SendReturnVoid {
    pub id: i32,
}

impl IRequest for SendReturnVoid {
    const NAME: &'static str = "SendReturnVoid";
    const VERB: &'static str = "POST";
}
impl IReturnVoid for SendReturnVoid {}

// Route("/session")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct GetSession {}

impl IRequest for GetSession {
    const NAME: &'static str = "GetSession";
    const VERB: &'static str = "POST";
}
impl IReturn for GetSession {
    type Response = GetSessionResponse;
}

// Route("/session/edit/{CustomName}")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct UpdateSession {
    #[serde(rename = "customName")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_name: Option<String>,
}

impl IRequest for UpdateSession {
    const NAME: &'static str = "UpdateSession";
    const VERB: &'static str = "POST";
}
impl IReturn for UpdateSession {
    type Response = GetSessionResponse;
}

// Route("/Stuff")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct GetStuff {
    // ApiMember(DataType="DateTime", Name="Summary Date")
    #[serde(rename = "summaryDate")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary_date: Option<String>,
    // ApiMember(DataType="DateTime", Name="Summary End Date")
    #[serde(rename = "summaryEndDate")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary_end_date: Option<String>,
    // ApiMember(DataType="string", Name="Symbol")
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub symbol: Option<String>,
    // ApiMember(DataType="string", Name="Email")
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    // ApiMember(DataType="bool", Name="Is Enabled")
    #[serde(rename = "isEnabled")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_enabled: Option<bool>,
}

impl IRequest for GetStuff {
    const NAME: &'static str = "GetStuff";
    const VERB: &'static str = "POST";
}
impl IReturn for GetStuff {
    type Response = GetStuffResponse;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct StoreLogs {
    pub loggers: Vec<Logger>,
}

impl IRequest for StoreLogs {
    const NAME: &'static str = "StoreLogs";
    const VERB: &'static str = "POST";
}
impl IReturn for StoreLogs {
    type Response = StoreLogsResponse;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct HelloAuth {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl IRequest for HelloAuth {
    const NAME: &'static str = "HelloAuth";
    const VERB: &'static str = "POST";
}
impl IReturn for HelloAuth {
    type Response = HelloResponse;
}

// Route("/testauth")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct TestAuth {}

impl IRequest for TestAuth {
    const NAME: &'static str = "TestAuth";
    const VERB: &'static str = "POST";
}
impl IReturn for TestAuth {
    type Response = TestAuthResponse;
}

// Route("/testdata/AllTypes")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct TestDataAllTypes {}

impl IRequest for TestDataAllTypes {
    const NAME: &'static str = "TestDataAllTypes";
    const VERB: &'static str = "POST";
}
impl IReturn for TestDataAllTypes {
    type Response = AllTypes;
}

// Route("/testdata/AllCollectionTypes")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct TestDataAllCollectionTypes {}

impl IRequest for TestDataAllCollectionTypes {
    const NAME: &'static str = "TestDataAllCollectionTypes";
    const VERB: &'static str = "POST";
}
impl IReturn for TestDataAllCollectionTypes {
    type Response = AllCollectionTypes;
}

// Route("/void-response")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct TestVoidResponse {}

impl IRequest for TestVoidResponse {
    const NAME: &'static str = "TestVoidResponse";
    const VERB: &'static str = "POST";
}
impl IReturnVoid for TestVoidResponse {}

// Route("/null-response")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct TestNullResponse {}

impl IRequest for TestNullResponse {
    const NAME: &'static str = "TestNullResponse";
    const VERB: &'static str = "POST";
}
impl IReturnVoid for TestNullResponse {}

/// Chat Completions API (OpenAI-Compatible)
// Route("/v1/chat/completions", "POST")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct ChatCompletion {
    /// The messages to generate chat completions for.
    pub messages: Vec<AiMessage>,
    /// ID of the model to use. See the model endpoint compatibility table for details on which models work with the Chat API
    pub model: String,
    /// Parameters for audio output. Required when audio output is requested with modalities: [audio]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio: Option<AiChatAudio>,
    /// Modify the likelihood of specified tokens appearing in the completion.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub logit_bias: Option<HashMap<i32, i32>>,
    /// Set of 16 key-value pairs that can be attached to an object. This can be useful for storing additional information about the object in a structured format.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<HashMap<String, String>>,
    /// Constrains effort on reasoning for reasoning models. Currently supported values are minimal, low, medium, and high (none, default). Reducing reasoning effort can result in faster responses and fewer tokens used on reasoning in a response.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasoning_effort: Option<String>,
    /// An object specifying the format that the model must output. Compatible with GPT-4 Turbo and all GPT-3.5 Turbo models newer than `gpt-3.5-turbo-1106`. Setting Type to ResponseFormat.JsonObject enables JSON mode, which guarantees the message the model generates is valid JSON.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub response_format: Option<AiResponseFormat>,
    /// Specifies the processing type used for serving the request.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub service_tier: Option<String>,
    /// A stable identifier used to help detect users of your application that may be violating OpenAI's usage policies. The IDs should be a string that uniquely identifies each user.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub safety_identifier: Option<String>,
    /// Up to 4 sequences where the API will stop generating further tokens.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop: Option<Vec<String>>,
    /// Output types that you would like the model to generate. Most models are capable of generating text, which is the default:
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modalities: Option<Vec<String>>,
    /// Used by OpenAI to cache responses for similar requests to optimize your cache hit rates.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompt_cache_key: Option<String>,
    /// A list of tools the model may call. Currently, only functions are supported as a tool. Use this to provide a list of functions the model may generate JSON inputs for. A max of 128 functions are supported.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<Tool>>,
    /// Constrains the verbosity of the model's response. Lower values will result in more concise responses, while higher values will result in more verbose responses. Currently supported values are low, medium, and high.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verbosity: Option<String>,
    /// What sampling temperature to use, between 0 and 2. Higher values like 0.8 will make the output more random, while lower values like 0.2 will make it more focused and deterministic.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f64>,
    /// An upper bound for the number of tokens that can be generated for a completion, including visible output tokens and reasoning tokens.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_completion_tokens: Option<i32>,
    /// An integer between 0 and 20 specifying the number of most likely tokens to return at each token position, each with an associated log probability. logprobs must be set to true if this parameter is used.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub top_logprobs: Option<i32>,
    /// An alternative to sampling with temperature, called nucleus sampling, where the model considers the results of the tokens with top_p probability mass. So 0.1 means only the tokens comprising the top 10% probability mass are considered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub top_p: Option<f64>,
    /// Number between `-2.0` and `2.0`. Positive values penalize new tokens based on their existing frequency in the text so far, decreasing the model's likelihood to repeat the same line verbatim.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frequency_penalty: Option<f64>,
    /// Number between -2.0 and 2.0. Positive values penalize new tokens based on whether they appear in the text so far, increasing the model's likelihood to talk about new topics.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub presence_penalty: Option<f64>,
    /// This feature is in Beta. If specified, our system will make a best effort to sample deterministically, such that repeated requests with the same seed and parameters should return the same result. Determinism is not guaranteed, and you should refer to the system_fingerprint response parameter to monitor changes in the backend.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seed: Option<i32>,
    /// How many chat completion choices to generate for each input message. Note that you will be charged based on the number of generated tokens across all of the choices. Keep `n` as `1` to minimize costs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub n: Option<i32>,
    /// Whether or not to store the output of this chat completion request for use in our model distillation or evals products.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub store: Option<bool>,
    /// Whether to return log probabilities of the output tokens or not. If true, returns the log probabilities of each output token returned in the content of message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub logprobs: Option<bool>,
    /// Whether to enable parallel function calling during tool use.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parallel_tool_calls: Option<bool>,
    /// Whether to enable thinking mode for some Qwen models and providers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enable_thinking: Option<bool>,
    /// If set, partial message deltas will be sent, like in ChatGPT. Tokens will be sent as data-only server-sent events as they become available, with the stream terminated by a `data: [DONE]` message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stream: Option<bool>,
}

impl IRequest for ChatCompletion {
    const NAME: &'static str = "ChatCompletion";
    const VERB: &'static str = "POST";
}
impl IReturn for ChatCompletion {
    type Response = ChatResponse;
}

/// Find Bookings
// Route("/bookings", "GET")
// Route("/bookings/{Id}", "GET")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct QueryBookings {
    #[serde(flatten)]
    pub query_db: QueryDb,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<i32>,
}

impl IRequest for QueryBookings {
    const NAME: &'static str = "QueryBookings";
    const VERB: &'static str = "GET";
}
impl IReturn for QueryBookings {
    type Response = QueryResponse<Booking>;
}

/// Find Coupons
// Route("/coupons", "GET")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct QueryCoupons {
    #[serde(flatten)]
    pub query_db: QueryDb,
    pub id: String,
}

impl IRequest for QueryCoupons {
    const NAME: &'static str = "QueryCoupons";
    const VERB: &'static str = "GET";
}
impl IReturn for QueryCoupons {
    type Response = QueryResponse<Coupon>;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct QueryAddresses {
    #[serde(flatten)]
    pub query_db: QueryDb,
    pub ids: Vec<i64>,
}

impl IRequest for QueryAddresses {
    const NAME: &'static str = "QueryAddresses";
    const VERB: &'static str = "GET";
}
impl IReturn for QueryAddresses {
    type Response = QueryResponse<Address>;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct QueryRockstarAudit {
    #[serde(flatten)]
    pub query_db_tenant: QueryDbTenant,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<i32>,
}

impl IRequest for QueryRockstarAudit {
    const NAME: &'static str = "QueryRockstarAudit";
    const VERB: &'static str = "GET";
}
impl IReturn for QueryRockstarAudit {
    type Response = QueryResponse<RockstarAuto>;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct QueryRockstarAuditSubOr {
    #[serde(flatten)]
    pub query_db: QueryDb,
    #[serde(rename = "firstNameStartsWith")]
    pub first_name_starts_with: String,
    #[serde(rename = "ageOlderThan")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub age_older_than: Option<i32>,
}

impl IRequest for QueryRockstarAuditSubOr {
    const NAME: &'static str = "QueryRockstarAuditSubOr";
    const VERB: &'static str = "GET";
}
impl IReturn for QueryRockstarAuditSubOr {
    type Response = QueryResponse<RockstarAuto>;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct QueryPocoBase {
    #[serde(flatten)]
    pub query_db: QueryDb,
    pub id: i32,
}

impl IRequest for QueryPocoBase {
    const NAME: &'static str = "QueryPocoBase";
    const VERB: &'static str = "GET";
}
impl IReturn for QueryPocoBase {
    type Response = QueryResponse<OnlyDefinedInGenericType>;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct QueryPocoIntoBase {
    #[serde(flatten)]
    pub query_db: QueryDb,
    pub id: i32,
}

impl IRequest for QueryPocoIntoBase {
    const NAME: &'static str = "QueryPocoIntoBase";
    const VERB: &'static str = "GET";
}
impl IReturn for QueryPocoIntoBase {
    type Response = QueryResponse<OnlyDefinedInGenericTypeInto>;
}

// Route("/message/query/{Id}", "GET")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct MessageQuery {
    #[serde(flatten)]
    pub query_db: QueryDb,
    pub id: i32,
}

impl IRequest for MessageQuery {
    const NAME: &'static str = "MessageQuery";
    const VERB: &'static str = "GET";
}
impl IReturn for MessageQuery {
    type Response = QueryResponse<MessageQuery>;
}

// Route("/rockstars", "GET")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct QueryRockstars {
    #[serde(flatten)]
    pub query_db: QueryDb,
}

impl IRequest for QueryRockstars {
    const NAME: &'static str = "QueryRockstars";
    const VERB: &'static str = "GET";
}
impl IReturn for QueryRockstars {
    type Response = QueryResponse<Rockstar>;
}

/// Create a new Booking
// Route("/bookings", "POST")
// ValidateRequest(Validator="HasRole(`Employee`)")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct CreateBooking {
    /// Name this Booking is for
    // Validate(Validator="NotEmpty")
    pub name: String,
    #[serde(rename = "roomType")]
    pub room_type: RoomType,
    // Validate(Validator="GreaterThan(0)")
    #[serde(rename = "roomNumber")]
    pub room_number: i32,
    // Validate(Validator="GreaterThan(0)")
    pub cost: f64,
    // Required
    #[serde(rename = "bookingStartDate")]
    pub booking_start_date: String,
    #[serde(rename = "bookingEndDate")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub booking_end_date: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(rename = "couponId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coupon_id: Option<String>,
    #[serde(rename = "permanentAddressId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permanent_address_id: Option<i64>,
    #[serde(rename = "postalAddressId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub postal_address_id: Option<i64>,
}

impl IRequest for CreateBooking {
    const NAME: &'static str = "CreateBooking";
    const VERB: &'static str = "POST";
}
impl IReturn for CreateBooking {
    type Response = IdResponse;
}

/// Update an existing Booking
// Route("/booking/{Id}", "PATCH")
// ValidateRequest(Validator="HasRole(`Employee`)")
// ValidateRequest(Validator="HasRole(`Manager`)")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct UpdateBooking {
    pub id: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(rename = "roomType")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub room_type: Option<RoomType>,
    // Validate(Validator="GreaterThan(0)")
    #[serde(rename = "roomNumber")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub room_number: Option<i32>,
    // Validate(Validator="GreaterThan(0)")
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost: Option<f64>,
    #[serde(rename = "bookingStartDate")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub booking_start_date: Option<String>,
    #[serde(rename = "bookingEndDate")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub booking_end_date: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(rename = "couponId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coupon_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cancelled: Option<bool>,
    #[serde(rename = "permanentAddressId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permanent_address_id: Option<i64>,
    #[serde(rename = "postalAddressId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub postal_address_id: Option<i64>,
}

impl IRequest for UpdateBooking {
    const NAME: &'static str = "UpdateBooking";
    const VERB: &'static str = "PATCH";
}
impl IReturn for UpdateBooking {
    type Response = IdResponse;
}

/// Delete a Booking
// Route("/booking/{Id}", "DELETE")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct DeleteBooking {
    pub id: i32,
}

impl IRequest for DeleteBooking {
    const NAME: &'static str = "DeleteBooking";
    const VERB: &'static str = "DELETE";
}
impl IReturnVoid for DeleteBooking {}

// Route("/coupons", "POST")
// ValidateRequest(Validator="HasRole(`Employee`)")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct CreateCoupon {
    // Validate(Validator="NotEmpty")
    pub id: String,
    // Validate(Validator="NotEmpty")
    pub description: String,
    // Validate(Validator="GreaterThan(0)")
    pub discount: i32,
    // Validate(Validator="NotNull")
    #[serde(rename = "expiryDate")]
    pub expiry_date: String,
}

impl IRequest for CreateCoupon {
    const NAME: &'static str = "CreateCoupon";
    const VERB: &'static str = "POST";
}
impl IReturn for CreateCoupon {
    type Response = IdResponse;
}

// Route("/coupons/{Id}", "PATCH")
// ValidateRequest(Validator="HasRole(`Employee`)")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct UpdateCoupon {
    pub id: String,
    // Validate(Validator="NotEmpty")
    pub description: String,
    // Validate(Validator="NotNull")
    // Validate(Validator="GreaterThan(0)")
    pub discount: Option<i32>,
    // Validate(Validator="NotNull")
    #[serde(rename = "expiryDate")]
    pub expiry_date: Option<String>,
}

impl IRequest for UpdateCoupon {
    const NAME: &'static str = "UpdateCoupon";
    const VERB: &'static str = "PATCH";
}
impl IReturn for UpdateCoupon {
    type Response = IdResponse;
}

/// Delete a Coupon
// Route("/coupons/{Id}", "DELETE")
// ValidateRequest(Validator="HasRole(`Manager`)")
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct DeleteCoupon {
    pub id: String,
}

impl IRequest for DeleteCoupon {
    const NAME: &'static str = "DeleteCoupon";
    const VERB: &'static str = "DELETE";
}
impl IReturnVoid for DeleteCoupon {}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct CreateAddress {
    #[serde(rename = "addressText")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address_text: Option<String>,
}

impl IRequest for CreateAddress {
    const NAME: &'static str = "CreateAddress";
    const VERB: &'static str = "POST";
}
impl IReturn for CreateAddress {
    type Response = IdResponse;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct UpdateAddress {
    pub id: i32,
    #[serde(rename = "addressText")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address_text: Option<String>,
}

impl IRequest for UpdateAddress {
    const NAME: &'static str = "UpdateAddress";
    const VERB: &'static str = "PATCH";
}
impl IReturn for UpdateAddress {
    type Response = IdResponse;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct CreateRockstarAudit {
    #[serde(flatten)]
    pub rockstar_base: RockstarBase,
}

impl IRequest for CreateRockstarAudit {
    const NAME: &'static str = "CreateRockstarAudit";
    const VERB: &'static str = "POST";
}
impl IReturn for CreateRockstarAudit {
    type Response = RockstarWithIdResponse;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct CreateRockstarAuditTenant {
    #[serde(flatten)]
    pub create_audit_tenant_base: CreateAuditTenantBase,
    #[serde(rename = "sessionId")]
    pub session_id: String,
    #[serde(rename = "firstName")]
    pub first_name: String,
    #[serde(rename = "lastName")]
    pub last_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub age: Option<i32>,
    #[serde(rename = "dateOfBirth")]
    pub date_of_birth: String,
    #[serde(rename = "dateDied")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date_died: Option<String>,
    #[serde(rename = "livingStatus")]
    pub living_status: LivingStatus,
}

impl IRequest for CreateRockstarAuditTenant {
    const NAME: &'static str = "CreateRockstarAuditTenant";
    const VERB: &'static str = "POST";
}
impl IReturn for CreateRockstarAuditTenant {
    type Response = RockstarWithIdAndResultResponse;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct UpdateRockstarAuditTenant {
    #[serde(flatten)]
    pub update_audit_tenant_base: UpdateAuditTenantBase,
    #[serde(rename = "sessionId")]
    pub session_id: String,
    pub id: i32,
    #[serde(rename = "firstName")]
    pub first_name: String,
    #[serde(rename = "livingStatus")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub living_status: Option<LivingStatus>,
}

impl IRequest for UpdateRockstarAuditTenant {
    const NAME: &'static str = "UpdateRockstarAuditTenant";
    const VERB: &'static str = "PUT";
}
impl IReturn for UpdateRockstarAuditTenant {
    type Response = RockstarWithIdAndResultResponse;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct PatchRockstarAuditTenant {
    #[serde(flatten)]
    pub patch_audit_tenant_base: PatchAuditTenantBase,
    #[serde(rename = "sessionId")]
    pub session_id: String,
    pub id: i32,
    #[serde(rename = "firstName")]
    pub first_name: String,
    #[serde(rename = "livingStatus")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub living_status: Option<LivingStatus>,
}

impl IRequest for PatchRockstarAuditTenant {
    const NAME: &'static str = "PatchRockstarAuditTenant";
    const VERB: &'static str = "PATCH";
}
impl IReturn for PatchRockstarAuditTenant {
    type Response = RockstarWithIdAndResultResponse;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct SoftDeleteAuditTenant {
    #[serde(flatten)]
    pub soft_delete_audit_tenant_base: SoftDeleteAuditTenantBase,
    pub id: i32,
}

impl IRequest for SoftDeleteAuditTenant {
    const NAME: &'static str = "SoftDeleteAuditTenant";
    const VERB: &'static str = "PUT";
}
impl IReturn for SoftDeleteAuditTenant {
    type Response = RockstarWithIdAndResultResponse;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct CreateRockstarAuditMqToken {
    #[serde(flatten)]
    pub rockstar_base: RockstarBase,
    #[serde(rename = "bearerToken")]
    pub bearer_token: String,
}

impl IRequest for CreateRockstarAuditMqToken {
    const NAME: &'static str = "CreateRockstarAuditMqToken";
    const VERB: &'static str = "POST";
}
impl IReturn for CreateRockstarAuditMqToken {
    type Response = RockstarWithIdResponse;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct RealDeleteAuditTenant {
    #[serde(rename = "sessionId")]
    pub session_id: String,
    pub id: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub age: Option<i32>,
}

impl IRequest for RealDeleteAuditTenant {
    const NAME: &'static str = "RealDeleteAuditTenant";
    const VERB: &'static str = "DELETE";
}
impl IReturn for RealDeleteAuditTenant {
    type Response = RockstarWithIdAndCountResponse;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct CreateRockstarVersion {
    #[serde(flatten)]
    pub rockstar_base: RockstarBase,
}

impl IRequest for CreateRockstarVersion {
    const NAME: &'static str = "CreateRockstarVersion";
    const VERB: &'static str = "POST";
}
impl IReturn for CreateRockstarVersion {
    type Response = RockstarWithIdAndRowVersionResponse;
}
