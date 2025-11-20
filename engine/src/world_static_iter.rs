use crate::{Collider, WorldState};
use glam::Vec3;

pub struct WorldStaticIter<'a> {
    world: &'a WorldState,
    index: usize,
}

impl<'a> WorldStaticIter<'a> {
    pub fn new(world: &'a WorldState) -> Self {
        Self { world, index: 0 }
    }
}

impl<'a> Iterator for WorldStaticIter<'a> {
    type Item = (Collider, Vec3);

    fn next(&mut self) -> Option<Self::Item> {
        if self.index >= self.world.static_nodes.len() {
            return None;
        }
        let node = self.world.static_nodes[self.index];
        self.index += 1;

        let collider = self.world.scene.collider(node).ok().flatten()?;
        let world = self.world.scene.world_transform(node).ok()?;
        let pos = world.transform_point3(Vec3::ZERO);
        Some((collider.clone(), pos))
    }
}
