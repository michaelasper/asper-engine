use crate::{CameraMatrices, Material, NodeId, SceneNodeKind};
use glam::Mat4;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct RenderItem {
    pub node: NodeId,
    pub kind: SceneNodeKind,
    pub world: Mat4,
    pub material: Material,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct RenderSnapshot {
    pub camera: CameraMatrices,
    pub items: Vec<RenderItem>,
    pub skybox: Option<Skybox>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Skybox {
    pub tint: [f32; 3],
    pub intensity: f32,
}
