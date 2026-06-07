use serde::{Serialize, Deserialize};

pub const DEFAULT_BROADCAST_ADDR: &str = "255.255.255.255:5684";

pub mod client;
pub mod service;

#[derive(Debug, Serialize, Deserialize)]
pub struct Infos {
    pub requested_service: String,
    pub adress: String,
    pub message: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Response {
    pub is_available: bool,
    pub adress: String,
    pub message: String,
}