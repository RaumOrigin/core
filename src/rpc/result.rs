use serde::{Deserialize, Serialize};

use crate::rpc::{error::RpcError, response::RpcResponse};

#[derive(Debug, Serialize, Deserialize)]
pub enum RpcResult {
    Ok(RpcResponse),
    Err(RpcError),
}
