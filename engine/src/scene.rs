use glam::{Mat4, Quat, Vec3};
use serde::{Deserialize, Serialize};

/// Identifier for a node in the scene graph.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct NodeId(u32);

impl NodeId {
    pub const fn new(raw: u32) -> Self {
        Self(raw)
    }

    pub fn index(self) -> usize {
        self.0 as usize
    }
}

/// Bitflags describing how a scene node should be treated by systems (rendering, culling, etc).
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct SceneNodeFlags(u32);

impl SceneNodeFlags {
    pub const NONE: Self = Self(0);
    pub const VISIBLE: Self = Self(1 << 0);
    pub const STATIC_GEOMETRY: Self = Self(1 << 1);
    pub const DYNAMIC: Self = Self(1 << 2);
    pub const CAMERA: Self = Self(1 << 3);

    pub const fn bits(self) -> u32 {
        self.0
    }

    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    pub const fn contains(self, other: Self) -> bool {
        (self.0 & other.0) == other.0
    }

    pub const fn intersects(self, other: Self) -> bool {
        (self.0 & other.0) != 0
    }

    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}

impl std::ops::BitOr for SceneNodeFlags {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        Self(self.0 | rhs.0)
    }
}

impl std::ops::BitOrAssign for SceneNodeFlags {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

/// Transform with translation, rotation and scale.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub struct Transform {
    pub translation: Vec3,
    pub rotation: Quat,
    pub scale: Vec3,
}

impl Transform {
    pub fn identity() -> Self {
        Self {
            translation: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        }
    }

    pub fn from_translation(translation: Vec3) -> Self {
        Self {
            translation,
            ..Self::identity()
        }
    }

    pub fn local_matrix(&self) -> Mat4 {
        Mat4::from_scale_rotation_translation(self.scale, self.rotation, self.translation)
    }
}

/// Errors that can occur when manipulating the scene graph.
#[derive(Debug, PartialEq, Eq)]
pub enum SceneError {
    InvalidNode,
    CycleDetected,
}

/// Minimal scene graph with hierarchical transforms.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct SceneGraph {
    locals: Vec<Transform>,
    parents: Vec<Option<NodeId>>,
    children: Vec<Vec<NodeId>>,
    world_cache: Vec<Mat4>,
    dirty: Vec<bool>,
}

impl SceneGraph {
    pub fn new() -> Self {
        Self {
            locals: Vec::new(),
            parents: Vec::new(),
            children: Vec::new(),
            world_cache: Vec::new(),
            dirty: Vec::new(),
        }
    }

    pub fn len(&self) -> usize {
        self.locals.len()
    }

    pub fn parent(&self, node: NodeId) -> Result<Option<NodeId>, SceneError> {
        let idx = self.ensure(node)?;
        Ok(self.parents[idx])
    }

    pub fn children(&self, node: NodeId) -> Result<&[NodeId], SceneError> {
        let idx = self.ensure(node)?;
        Ok(&self.children[idx])
    }

    pub fn spawn(&mut self, local: Transform) -> NodeId {
        let id = NodeId(self.locals.len() as u32);
        self.locals.push(local);
        self.parents.push(None);
        self.children.push(Vec::new());
        self.world_cache.push(Mat4::IDENTITY);
        self.dirty.push(true);
        id
    }

    pub fn set_parent(
        &mut self,
        child: NodeId,
        new_parent: Option<NodeId>,
    ) -> Result<(), SceneError> {
        let child_idx = self.ensure(child)?;
        if Some(child) == new_parent {
            return Err(SceneError::CycleDetected);
        }

        if let Some(parent) = new_parent {
            self.ensure(parent)?;
            if self.is_descendant(child, parent)? {
                return Err(SceneError::CycleDetected);
            }
        }

        if let Some(old_parent) = self.parents[child_idx] {
            let siblings = &mut self.children[old_parent.index()];
            if let Some(pos) = siblings.iter().position(|&c| c == child) {
                siblings.swap_remove(pos);
            }
        }

        if let Some(parent) = new_parent {
            self.children[parent.index()].push(child);
        }

        self.parents[child_idx] = new_parent;
        self.mark_subtree_dirty(child_idx);
        Ok(())
    }

    pub fn local_transform(&self, node: NodeId) -> Result<Transform, SceneError> {
        let idx = self.ensure(node)?;
        Ok(self.locals[idx])
    }

    pub fn set_local_transform(
        &mut self,
        node: NodeId,
        transform: Transform,
    ) -> Result<(), SceneError> {
        let idx = self.ensure(node)?;
        self.locals[idx] = transform;
        self.mark_subtree_dirty(idx);
        Ok(())
    }

    pub fn set_translation(&mut self, node: NodeId, translation: Vec3) -> Result<(), SceneError> {
        let mut local = self.local_transform(node)?;
        local.translation = translation;
        self.set_local_transform(node, local)
    }

    pub fn world_transform(&mut self, node: NodeId) -> Result<Mat4, SceneError> {
        let idx = self.ensure(node)?;
        Ok(self.compute_world(idx))
    }

    fn ensure(&self, node: NodeId) -> Result<usize, SceneError> {
        let idx = node.index();
        if idx < self.locals.len() {
            Ok(idx)
        } else {
            Err(SceneError::InvalidNode)
        }
    }

    fn mark_subtree_dirty(&mut self, idx: usize) {
        if !self.dirty[idx] {
            self.dirty[idx] = true;
        }
        let children: Vec<NodeId> = self.children[idx].iter().copied().collect();
        for child in children {
            self.mark_subtree_dirty(child.index());
        }
    }

    fn compute_world(&mut self, idx: usize) -> Mat4 {
        if self.dirty[idx] {
            let local = self.locals[idx].local_matrix();
            let world = if let Some(parent) = self.parents[idx] {
                let parent_world = self.compute_world(parent.index());
                parent_world * local
            } else {
                local
            };
            self.world_cache[idx] = world;
            self.dirty[idx] = false;
        }
        self.world_cache[idx]
    }

    fn is_descendant(&self, root: NodeId, query: NodeId) -> Result<bool, SceneError> {
        let mut stack = vec![root];
        while let Some(current) = stack.pop() {
            let current_idx = self.ensure(current)?;
            if current == query {
                return Ok(true);
            }
            stack.extend(self.children[current_idx].iter().copied());
        }
        Ok(false)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum SceneNodeKind {
    Root,
    Player,
    Static,
    Camera,
    Mesh,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct SceneNodeMeta {
    pub name: String,
    pub kind: SceneNodeKind,
    pub flags: SceneNodeFlags,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct SceneNodeView {
    pub id: NodeId,
    pub parent: Option<NodeId>,
    pub meta: SceneNodeMeta,
    pub local: Transform,
    pub world: Mat4,
    pub collider: Option<Collider>,
    pub material: Option<Material>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct SceneTransformEntry {
    pub id: NodeId,
    pub world: Mat4,
    pub kind: SceneNodeKind,
    pub flags: SceneNodeFlags,
    pub material: Option<Material>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct SceneTransformBuffer {
    pub entries: Vec<SceneTransformEntry>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum Collider {
    Sphere { radius: f32 },
    Aabb { half_extents: Vec3 },
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum Material {
    Unlit {
        color: Vec3,
    },
    Pbr {
        base_color: Vec3,
        metallic: f32,
        roughness: f32,
    },
}

/// Higher-level scene wrapper that tracks node metadata alongside the graph.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Scene {
    graph: SceneGraph,
    nodes: Vec<SceneNodeMeta>,
    colliders: Vec<Option<Collider>>,
    materials: Vec<Option<Material>>,
}

impl Scene {
    pub fn new() -> Self {
        Self {
            graph: SceneGraph::new(),
            nodes: Vec::new(),
            colliders: Vec::new(),
            materials: Vec::new(),
        }
    }

    pub fn spawn(
        &mut self,
        transform: Transform,
        name: impl Into<String>,
        kind: SceneNodeKind,
    ) -> NodeId {
        self.spawn_with_flags(transform, name, kind, SceneNodeFlags::NONE)
    }

    pub fn spawn_with_flags(
        &mut self,
        transform: Transform,
        name: impl Into<String>,
        kind: SceneNodeKind,
        flags: SceneNodeFlags,
    ) -> NodeId {
        let id = self.graph.spawn(transform);
        self.nodes.push(SceneNodeMeta {
            name: name.into(),
            kind,
            flags,
        });
        self.colliders.push(None);
        self.materials.push(None);
        id
    }

    pub fn set_parent(&mut self, child: NodeId, parent: Option<NodeId>) -> Result<(), SceneError> {
        self.graph.set_parent(child, parent)
    }

    pub fn set_local_transform(
        &mut self,
        node: NodeId,
        transform: Transform,
    ) -> Result<(), SceneError> {
        self.graph.set_local_transform(node, transform)
    }

    pub fn set_translation(&mut self, node: NodeId, translation: Vec3) -> Result<(), SceneError> {
        self.graph.set_translation(node, translation)
    }

    pub fn world_transform(&mut self, node: NodeId) -> Result<Mat4, SceneError> {
        self.graph.world_transform(node)
    }

    pub fn graph(&self) -> &SceneGraph {
        &self.graph
    }

    pub fn graph_mut(&mut self) -> &mut SceneGraph {
        &mut self.graph
    }

    pub fn node_meta(&self, node: NodeId) -> Result<&SceneNodeMeta, SceneError> {
        let idx = node.index();
        if idx < self.nodes.len() {
            Ok(&self.nodes[idx])
        } else {
            Err(SceneError::InvalidNode)
        }
    }

    pub fn set_flags(&mut self, node: NodeId, flags: SceneNodeFlags) -> Result<(), SceneError> {
        let idx = node.index();
        if idx < self.nodes.len() {
            self.nodes[idx].flags = flags;
            Ok(())
        } else {
            Err(SceneError::InvalidNode)
        }
    }

    pub fn flags(&self, node: NodeId) -> Result<SceneNodeFlags, SceneError> {
        let idx = node.index();
        if idx < self.nodes.len() {
            Ok(self.nodes[idx].flags)
        } else {
            Err(SceneError::InvalidNode)
        }
    }

    pub fn set_collider(
        &mut self,
        node: NodeId,
        collider: Option<Collider>,
    ) -> Result<(), SceneError> {
        let idx = node.index();
        if idx < self.colliders.len() {
            self.colliders[idx] = collider;
            Ok(())
        } else {
            Err(SceneError::InvalidNode)
        }
    }

    pub fn collider(&self, node: NodeId) -> Result<Option<&Collider>, SceneError> {
        let idx = node.index();
        if idx < self.colliders.len() {
            Ok(self.colliders[idx].as_ref())
        } else {
            Err(SceneError::InvalidNode)
        }
    }

    pub fn set_material(
        &mut self,
        node: NodeId,
        material: Option<Material>,
    ) -> Result<(), SceneError> {
        let idx = node.index();
        if idx < self.materials.len() {
            self.materials[idx] = material;
            Ok(())
        } else {
            Err(SceneError::InvalidNode)
        }
    }

    pub fn material(&self, node: NodeId) -> Result<Option<&Material>, SceneError> {
        let idx = node.index();
        if idx < self.materials.len() {
            Ok(self.materials[idx].as_ref())
        } else {
            Err(SceneError::InvalidNode)
        }
    }

    pub fn world_snapshot(&mut self) -> Result<Vec<SceneNodeView>, SceneError> {
        let mut result = Vec::with_capacity(self.graph.len());
        for idx in 0..self.graph.len() {
            let id = NodeId::new(idx as u32);
            let meta = self.node_meta(id)?.clone();
            let local = self.graph.local_transform(id)?;
            let world = self.graph.world_transform(id)?;
            let parent = self.graph.parent(id)?;
            let collider = self.collider(id)?.cloned();
            let material = self.material(id)?.cloned();

            result.push(SceneNodeView {
                id,
                parent,
                meta,
                local,
                world,
                collider,
                material,
            });
        }
        Ok(result)
    }

    pub fn transform_buffer(
        &mut self,
        any_flags: SceneNodeFlags,
    ) -> Result<SceneTransformBuffer, SceneError> {
        let mut entries = Vec::new();
        for idx in 0..self.graph.len() {
            let id = NodeId::new(idx as u32);
            let meta = self.node_meta(id)?.clone();
            if !any_flags.is_empty() && !meta.flags.intersects(any_flags) {
                continue;
            }
            let world = self.graph.world_transform(id)?;
            let material = self.material(id)?.cloned();
            entries.push(SceneTransformEntry {
                id,
                world,
                kind: meta.kind,
                flags: meta.flags,
                material,
            });
        }
        Ok(SceneTransformBuffer { entries })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn world_transform_builds_from_parents() {
        let mut scene = SceneGraph::new();
        let root = scene.spawn(Transform::from_translation(Vec3::new(1.0, 0.0, 0.0)));
        let child = scene.spawn(Transform::from_translation(Vec3::new(0.0, 2.0, 0.0)));
        scene.set_parent(child, Some(root)).unwrap();

        let world = scene.world_transform(child).unwrap();
        let pos = world.transform_point3(Vec3::ZERO);

        assert_eq!(pos, Vec3::new(1.0, 2.0, 0.0));
    }

    #[test]
    fn reparenting_updates_world_space() {
        let mut scene = SceneGraph::new();
        let a = scene.spawn(Transform::from_translation(Vec3::new(5.0, 0.0, 0.0)));
        let b = scene.spawn(Transform::from_translation(Vec3::new(-1.0, 0.0, 0.0)));
        let child = scene.spawn(Transform::from_translation(Vec3::new(0.0, 1.0, 0.0)));

        scene.set_parent(child, Some(a)).unwrap();
        let pos_a = scene
            .world_transform(child)
            .unwrap()
            .transform_point3(Vec3::ZERO);
        assert_eq!(pos_a, Vec3::new(5.0, 1.0, 0.0));

        scene.set_parent(child, Some(b)).unwrap();
        let pos_b = scene
            .world_transform(child)
            .unwrap()
            .transform_point3(Vec3::ZERO);
        assert_eq!(pos_b, Vec3::new(-1.0, 1.0, 0.0));
    }

    #[test]
    fn prevents_cycles() {
        let mut scene = SceneGraph::new();
        let root = scene.spawn(Transform::identity());
        let child = scene.spawn(Transform::identity());
        scene.set_parent(child, Some(root)).unwrap();
        assert_eq!(
            scene.set_parent(root, Some(child)),
            Err(SceneError::CycleDetected)
        );
    }
}
