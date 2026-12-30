use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub enum ServerMethod {
    Join,
}

#[derive(Debug, Serialize, Deserialize)]
pub enum ClientMethod {}

#[derive(Debug, Serialize, Deserialize)]
pub enum RpcMethod {
    Server(ServerMethod),
    Client(ClientMethod),
}
