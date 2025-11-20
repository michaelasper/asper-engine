use crate::{Collider, WorldState};
use glam::Vec3;

pub fn collect_static_colliders(state: &mut WorldState) -> Vec<(Collider, Vec3)> {
    state
        .static_nodes
        .iter()
        .filter_map(|node| {
            let collider = {
                let c = state.scene.collider(*node).ok().flatten()?.clone();
                c
            };
            let world = state.scene.world_transform(*node).ok()?;
            let pos = world.transform_point3(Vec3::ZERO);
            Some((collider, pos))
        })
        .collect()
}
