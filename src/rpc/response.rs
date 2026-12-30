use serde::{Deserialize, Serialize};

use crate::components::{frame::FrameId, network_id::NetworkId, player_id::PlayerId};

#[derive(Debug, Serialize, Deserialize)]
pub enum ServerResponse {
    JoinAccepted {
        player_id: PlayerId,
        entity_id: NetworkId,
        frame_id: FrameId,
    },
}

#[derive(Debug, Serialize, Deserialize)]
pub enum ClientResponse {}

#[derive(Debug, Serialize, Deserialize)]
pub enum RpcResponse {
    Server(ServerResponse),
    Client(ClientResponse),
}
