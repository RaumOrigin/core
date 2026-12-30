use bevy_ecs::component::Component;
use serde::{Deserialize, Serialize};

#[derive(Component, Serialize, Deserialize, Debug, Clone, Copy)]
pub struct FrameId(pub u32);

#[derive(Component)]
pub struct Frame;
