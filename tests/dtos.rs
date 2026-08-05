//! Test DTOs matching the shape of generated DTOs.
#![allow(dead_code)]

use serde::{Deserialize, Serialize};
use servicestack::{IRequest, IReturn, IReturnVoid, QueryDb, QueryResponse, ResponseStatus};

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct Hello {
    pub name: String,
}

impl IRequest for Hello {
    const NAME: &'static str = "Hello";
    const VERB: &'static str = servicestack::HTTP_GET;
}
impl IReturn for Hello {
    type Response = HelloResponse;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct HelloResponse {
    pub result: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_status: Option<ResponseStatus>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct CreateHello {
    pub name: String,
}

impl IRequest for CreateHello {
    const NAME: &'static str = "CreateHello";
    const VERB: &'static str = servicestack::HTTP_POST;
}
impl IReturn for CreateHello {
    type Response = HelloResponse;
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct DeleteHello {
    pub id: i32,
}

impl IRequest for DeleteHello {
    const NAME: &'static str = "DeleteHello";
    const VERB: &'static str = servicestack::HTTP_DELETE;
}
impl IReturnVoid for DeleteHello {}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct Booking {
    pub id: i32,
    pub name: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct QueryBookings {
    #[serde(flatten)]
    pub query_db: QueryDb,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i32>,
}

impl IRequest for QueryBookings {
    const NAME: &'static str = "QueryBookings";
    const VERB: &'static str = servicestack::HTTP_GET;
}
impl IReturn for QueryBookings {
    type Response = QueryResponse<Booking>;
}
