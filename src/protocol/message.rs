use serde::{Deserialize, Serialize};

use crate::protocol::{event::EventMessage, rpc::RpcMessage};

#[derive(Debug, Serialize, Deserialize)]
pub enum Message {
    // server <-> client
    Rpc(RpcMessage),
    // server -> client
    Event(EventMessage),
}
