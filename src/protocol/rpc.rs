use serde::{Deserialize, Serialize};

use crate::rpc::{method::RpcMethod, result::RpcResult};

#[derive(Debug, Serialize, Deserialize, Clone, Copy, Hash, PartialEq, Eq)]
pub struct RequestId(pub u32);

#[derive(Debug, Serialize, Deserialize)]
pub enum RpcMessage {
    Request {
        request_id: RequestId,
        method: RpcMethod,
    },
    Response {
        request_id: RequestId,
        result: RpcResult,
    },
}
