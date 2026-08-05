//! Traits implemented by generated Request DTOs.

use serde::{de::DeserializeOwned, Serialize};

/// Implemented by all Request DTOs, providing the Request DTO Name used in
/// ServiceStack's pre-defined routes and the HTTP Method it should be sent with.
///
/// Generated DTOs implement it for you:
///
/// ```
/// use servicestack::{IRequest, IReturn};
/// use serde::{Serialize, Deserialize};
///
/// #[derive(Serialize, Default)]
/// pub struct Hello { pub name: String }
///
/// #[derive(Deserialize, Default)]
/// pub struct HelloResponse { pub result: String }
///
/// impl IRequest for Hello {
///     const NAME: &'static str = "Hello";
///     const VERB: &'static str = "GET";
/// }
/// impl IReturn for Hello { type Response = HelloResponse; }
/// ```
pub trait IRequest: Serialize {
    /// Request DTO Name, e.g. the `Hello` in /api/Hello
    const NAME: &'static str;

    /// HTTP Method this Request DTO should be sent with
    const VERB: &'static str = crate::HTTP_POST;
}

/// Implemented by Request DTOs that return a typed Response, letting the client
/// infer the Response Type from the Request DTO.
pub trait IReturn: IRequest {
    /// The Response Type returned by this Request DTO
    type Response: DeserializeOwned;
}

/// Implemented by Request DTOs that don't return a Response Body.
pub trait IReturnVoid: IRequest {}
