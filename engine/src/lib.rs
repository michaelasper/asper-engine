use glam::{EulerRot, Mat4, Quat, Vec2, Vec3};
use serde::{Deserialize, Serialize};
use std::fmt;

pub use scene::{
    Collider, Material, NodeId, Scene, SceneError, SceneGraph, SceneNodeFlags, SceneNodeKind,
    SceneNodeView, SceneTransformBuffer, SceneTransformEntry, Transform,
};

pub mod scene;

pub type Scalar = f32;
pub type Seconds = f32;
pub type Tick = u64;
pub type ProjectileId = u32;
pub type PlayerId = u32;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Config {
    pub fixed_dt: Seconds,
    pub movement: MovementConfig,
    pub camera: CameraConfig,
    pub projectile: ProjectileConfig,
    pub collision: CollisionConfig,
    pub damage: DamageConfig,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            fixed_dt: 1.0 / 120.0,
            movement: MovementConfig::default(),
            camera: CameraConfig::default(),
            projectile: ProjectileConfig::default(),
            collision: CollisionConfig::default(),
            damage: DamageConfig::default(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct MovementConfig {
    pub max_speed: Scalar,
    pub acceleration: Scalar,
    pub air_acceleration: Scalar,
    pub friction: Scalar,
    pub gravity: Scalar,
    pub jump_speed: Scalar,
    pub crouch_speed: Scalar,
    pub coyote_time: Seconds,
    pub jump_buffer: Seconds,
}

impl Default for MovementConfig {
    fn default() -> Self {
        Self {
            max_speed: 7.5,
            acceleration: 80.0,
            air_acceleration: 20.0,
            friction: 14.0,
            gravity: 30.0,
            jump_speed: 10.5,
            crouch_speed: 4.0,
            coyote_time: 0.08,
            jump_buffer: 0.08,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct CameraConfig {
    pub fov_y_radians: Scalar,
    pub near: Scalar,
    pub far: Scalar,
    pub height_offset: Scalar,
}

impl Default for CameraConfig {
    fn default() -> Self {
        Self {
            fov_y_radians: 80.0f32.to_radians(),
            near: 0.05,
            far: 1_000.0,
            height_offset: 0.8,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ProjectileConfig {
    pub speed: Scalar,
    pub max_lifetime: Seconds,
    pub gravity_scale: Scalar,
    pub radius: Scalar,
    pub damage: Scalar,
}

impl Default for ProjectileConfig {
    fn default() -> Self {
        Self {
            speed: 40.0,
            max_lifetime: 6.0,
            gravity_scale: 1.0,
            radius: 0.1,
            damage: 25.0,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct CollisionConfig {
    pub player_radius: Scalar,
    pub static_hit_radius: Scalar,
}

impl Default for CollisionConfig {
    fn default() -> Self {
        Self {
            player_radius: 0.5,
            static_hit_radius: 0.5,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct DamageConfig {
    pub default_damage: Scalar,
}

impl Default for DamageConfig {
    fn default() -> Self {
        Self {
            default_damage: 10.0,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Stance {
    Standing,
    Crouching,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct PlayerState {
    pub position: Vec3,
    pub velocity: Vec3,
    pub yaw: Scalar,
    pub pitch: Scalar,
    pub on_ground: bool,
    pub stance: Stance,
    pub coyote_timer: Seconds,
    pub jump_buffer_timer: Seconds,
    pub id: PlayerId,
    pub health: Scalar,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Projectile {
    pub id: ProjectileId,
    pub position: Vec3,
    pub previous_position: Vec3,
    pub velocity: Vec3,
    pub lifetime: Seconds,
    pub active: bool,
}

impl Projectile {
    pub fn new(
        id: ProjectileId,
        position: Vec3,
        velocity: Vec3,
        config: &ProjectileConfig,
    ) -> Self {
        Self {
            id,
            position,
            previous_position: position,
            velocity,
            lifetime: config.max_lifetime,
            active: true,
        }
    }
}

impl Default for PlayerState {
    fn default() -> Self {
        Self {
            position: Vec3::ZERO,
            velocity: Vec3::ZERO,
            yaw: 0.0,
            pitch: 0.0,
            on_ground: true,
            stance: Stance::Standing,
            coyote_timer: 0.0,
            jump_buffer_timer: 0.0,
            id: 1,
            health: 100.0,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct WorldState {
    pub player: PlayerState,
    pub gravity: Vec3,
    pub scene: Scene,
    pub world_root: NodeId,
    pub player_node: NodeId,
    pub camera_node: NodeId,
    pub static_nodes: Vec<NodeId>,
    pub projectiles: Vec<Projectile>,
    pub next_projectile_id: ProjectileId,
    pub pending_damage: Vec<DamageEvent>,
    pub meshes: Vec<MeshInstance>,
}

impl Default for WorldState {
    fn default() -> Self {
        let mut scene = Scene::new();
        let world_root = scene.spawn(Transform::identity(), "world", SceneNodeKind::Root);
        let player_node = scene.spawn_with_flags(
            Transform::identity(),
            "player",
            SceneNodeKind::Player,
            SceneNodeFlags::VISIBLE.union(SceneNodeFlags::DYNAMIC),
        );
        scene.set_parent(player_node, Some(world_root)).unwrap();

        // Seed a placeholder ground/static node so renderers have a hook for world geometry.
        let ground = scene.spawn_with_flags(
            Transform::identity(),
            "ground",
            SceneNodeKind::Static,
            SceneNodeFlags::VISIBLE.union(SceneNodeFlags::STATIC_GEOMETRY),
        );
        scene
            .set_collider(
                ground,
                Some(Collider::Aabb {
                    half_extents: Vec3::new(100.0, 0.1, 100.0),
                }),
            )
            .unwrap();
        scene.set_parent(ground, Some(world_root)).unwrap();

        let camera_node = scene.spawn_with_flags(
            Transform::identity(),
            "camera",
            SceneNodeKind::Camera,
            SceneNodeFlags::CAMERA,
        );
        scene.set_parent(camera_node, Some(world_root)).unwrap();

        Self {
            player: PlayerState::default(),
            gravity: Vec3::new(0.0, -30.0, 0.0),
            scene,
            world_root,
            player_node,
            camera_node,
            static_nodes: vec![ground],
            projectiles: Vec::new(),
            next_projectile_id: 1,
            pending_damage: Vec::new(),
            meshes: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct StateSnapshot {
    pub tick: Tick,
    pub world: WorldState,
}

#[derive(Debug)]
pub enum SnapshotError {
    Encode(bincode::Error),
    Decode(bincode::Error),
}

impl fmt::Display for SnapshotError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SnapshotError::Encode(err) => write!(f, "failed to encode snapshot: {}", err),
            SnapshotError::Decode(err) => write!(f, "failed to decode snapshot: {}", err),
        }
    }
}

impl std::error::Error for SnapshotError {}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct InputFrame {
    /// -1.0..1.0 forward/back
    pub forward: Scalar,
    /// -1.0..1.0 strafe left/right
    pub strafe: Scalar,
    pub look_delta: Vec2,
    pub jump: bool,
    pub sprint: bool,
    pub crouch: bool,
    pub fire: bool,
    pub use_action: bool,
}

impl Default for InputFrame {
    fn default() -> Self {
        Self {
            forward: 0.0,
            strafe: 0.0,
            look_delta: Vec2::ZERO,
            jump: false,
            sprint: false,
            crouch: false,
            fire: false,
            use_action: false,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct FrameOutcome {
    pub tick: Tick,
    pub position: Vec3,
    pub velocity: Vec3,
    pub on_ground: bool,
    pub forward: Vec3,
    pub speed: Scalar,
    pub stance: Stance,
    pub coyote_timer: Seconds,
    pub jump_buffer_timer: Seconds,
    pub player_world_transform: Mat4,
    pub camera_world_transform: Mat4,
    pub projectiles: Vec<ProjectileTelemetry>,
    pub hits: Vec<ProjectileHit>,
    pub damage_events: Vec<DamageEvent>,
    pub renderables: SceneTransformBuffer,
    pub health: Scalar,
    pub logs: Vec<LogEntry>,
    pub profiler: ProfilerCounters,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct LogEntry {
    pub tick: Tick,
    pub message: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
pub struct ProfilerCounters {
    pub step_time_ms: f32,
    pub projectiles_processed: usize,
    pub hits_emitted: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct CameraMatrices {
    pub eye: Vec3,
    pub forward: Vec3,
    pub view: Mat4,
    pub projection: Mat4,
    pub view_projection: Mat4,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ProjectileTelemetry {
    pub id: ProjectileId,
    pub position: Vec3,
    pub velocity: Vec3,
    pub active: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum ProjectileHitKind {
    Ground,
    Player(PlayerId),
    Static(NodeId),
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ProjectileHit {
    pub projectile_id: ProjectileId,
    pub position: Vec3,
    pub kind: ProjectileHitKind,
    pub tick: Tick,
    pub damage: Scalar,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct DamageEvent {
    pub target: DamageTarget,
    pub amount: Scalar,
    pub tick: Tick,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum DamageTarget {
    Player(PlayerId),
    Static(NodeId),
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct MeshInstance {
    pub node: NodeId,
    pub material: Material,
}

pub struct Game {
    config: Config,
    state: WorldState,
    tick: Tick,
    hits: Vec<ProjectileHit>,
    damage_events: Vec<DamageEvent>,
    hit_callback: Option<Box<dyn Fn(&ProjectileHit, &DamageEvent) + Send + Sync>>,
    default_material: Material,
    log_buffer: Vec<LogEntry>,
    profiler: ProfilerCounters,
}

impl Default for Game {
    fn default() -> Self {
        Self::new(Config::default())
    }
}

impl Game {
    pub fn new(config: Config) -> Self {
        let gravity = Vec3::new(0.0, -config.movement.gravity, 0.0);
        Self {
            config,
            state: WorldState {
                gravity,
                ..WorldState::default()
            },
            tick: 0,
            hits: Vec::new(),
            damage_events: Vec::new(),
            hit_callback: None,
            default_material: Material::Unlit {
                color: Vec3::splat(0.8),
            },
            log_buffer: Vec::new(),
            profiler: ProfilerCounters::default(),
        }
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    pub fn state(&self) -> &WorldState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut WorldState {
        &mut self.state
    }

    pub fn tick(&self) -> Tick {
        self.tick
    }

    pub fn scene(&self) -> &Scene {
        &self.state.scene
    }

    pub fn scene_mut(&mut self) -> &mut Scene {
        &mut self.state.scene
    }

    pub fn player_node(&self) -> NodeId {
        self.state.player_node
    }

    pub fn camera_node(&self) -> NodeId {
        self.state.camera_node
    }

    pub fn camera_world_transform(&mut self) -> Mat4 {
        self.sync_camera_node()
    }

    pub fn scene_world_snapshot(&mut self) -> Result<Vec<SceneNodeView>, SceneError> {
        self.state.scene.world_snapshot()
    }

    pub fn transform_buffer(
        &mut self,
        any_flags: SceneNodeFlags,
    ) -> Result<SceneTransformBuffer, SceneError> {
        self.state.scene.transform_buffer(any_flags)
    }

    pub fn set_hit_callback<F>(&mut self, callback: F)
    where
        F: Fn(&ProjectileHit, &DamageEvent) + Send + Sync + 'static,
    {
        self.hit_callback = Some(Box::new(callback));
    }

    pub fn spawn_projectile(&mut self, origin: Vec3, direction: Vec3) -> ProjectileId {
        let dir = if direction.length_squared() > 1e-6 {
            direction.normalize()
        } else {
            Vec3::Z
        };
        let speed = self.config.projectile.speed;
        let velocity = dir * speed;
        let id = self.state.next_projectile_id;
        self.state.next_projectile_id = self.state.next_projectile_id.wrapping_add(1);
        let projectile = Projectile::new(id, origin, velocity, &self.config.projectile);
        self.state.projectiles.push(projectile);
        id
    }

    pub fn add_static_node(&mut self, name: impl Into<String>, transform: Transform) -> NodeId {
        let id = self.state.scene.spawn_with_flags(
            transform,
            name,
            SceneNodeKind::Static,
            SceneNodeFlags::VISIBLE.union(SceneNodeFlags::STATIC_GEOMETRY),
        );
        self.state
            .scene
            .set_parent(id, Some(self.state.world_root))
            .expect("world root always valid");
        self.state.static_nodes.push(id);
        id
    }

    pub fn add_mesh(
        &mut self,
        name: impl Into<String>,
        transform: Transform,
        material: Option<Material>,
    ) -> NodeId {
        let id = self.state.scene.spawn_with_flags(
            transform,
            name,
            SceneNodeKind::Mesh,
            SceneNodeFlags::VISIBLE.union(SceneNodeFlags::STATIC_GEOMETRY),
        );
        self.state
            .scene
            .set_parent(id, Some(self.state.world_root))
            .expect("world root always valid");
        let mat = material.unwrap_or_else(|| self.default_material.clone());
        self.state.meshes.push(MeshInstance {
            node: id,
            material: mat.clone(),
        });
        self.state
            .scene
            .set_material(id, Some(mat))
            .expect("mesh node should exist");
        id
    }

    pub fn snapshot(&self) -> StateSnapshot {
        StateSnapshot {
            tick: self.tick,
            world: self.state.clone(),
        }
    }

    pub fn restore_snapshot(&mut self, snapshot: &StateSnapshot) {
        self.tick = snapshot.tick;
        self.state = snapshot.world.clone();
        self.hits.clear();
    }

    pub fn snapshot_to_bytes(&self) -> Result<Vec<u8>, SnapshotError> {
        bincode::serialize(&self.snapshot()).map_err(SnapshotError::Encode)
    }

    pub fn restore_snapshot_bytes(&mut self, bytes: &[u8]) -> Result<(), SnapshotError> {
        let snapshot: StateSnapshot = bincode::deserialize(bytes).map_err(SnapshotError::Decode)?;
        self.restore_snapshot(&snapshot);
        Ok(())
    }

    pub fn checksum(&self) -> u64 {
        checksum_world(&self.state, self.tick)
    }

    pub fn log(&mut self, message: impl Into<String>) {
        self.log_buffer.push(LogEntry {
            tick: self.tick,
            message: message.into(),
        });
    }

    pub fn clear_logs(&mut self) {
        self.log_buffer.clear();
    }

    pub fn step(&mut self, input: &InputFrame) -> FrameOutcome {
        let dt = self.config.fixed_dt;
        let movement = self.config.movement.clone();
        let gravity = self.state.gravity;
        {
            let player = &mut self.state.player;

            player.jump_buffer_timer = if input.jump {
                movement.jump_buffer
            } else {
                (player.jump_buffer_timer - dt).max(0.0)
            };

            Self::apply_look(player, input.look_delta);
            player.stance = if input.crouch {
                Stance::Crouching
            } else {
                Stance::Standing
            };

            let (forward, right) = Self::build_basis(player.yaw);
            let wish_dir = Self::wish_direction(forward, right, input.forward, input.strafe);
            let target_speed = Self::movement_speed(player.stance, &movement, input.sprint);

            if player.on_ground {
                Self::apply_ground_friction(player, dt, movement.friction);
                Self::apply_ground_accel(player, wish_dir, dt, movement.acceleration, target_speed);
                Self::try_jump(player, input, &movement);
            } else {
                Self::apply_air_accel(
                    player,
                    wish_dir,
                    dt,
                    movement.air_acceleration,
                    target_speed,
                );
                player.coyote_timer = (player.coyote_timer - dt).max(0.0);
            }

            player.velocity += gravity * dt;
            player.position += player.velocity * dt;

            Self::handle_ground_contact(player, movement.coyote_time);
            Self::resolve_stance(player, &movement, target_speed);
        }

        let (
            forward_full,
            position,
            velocity,
            on_ground,
            stance,
            coyote_timer,
            jump_buffer_timer,
            speed,
        ) = {
            let player = &self.state.player;
            let forward_full = Self::forward_with_pitch(player.yaw, player.pitch);
            (
                forward_full,
                player.position,
                player.velocity,
                player.on_ground,
                player.stance,
                player.coyote_timer,
                player.jump_buffer_timer,
                player.velocity.length(),
            )
        };

        let projectile_outcomes = self.step_projectiles(dt, gravity);
        let player_world_transform = self.sync_player_node();
        let camera_world_transform = self.sync_camera_node();
        let renderables = self
            .transform_buffer(SceneNodeFlags::VISIBLE)
            .unwrap_or_else(|_| SceneTransformBuffer {
                entries: Vec::new(),
            });
        self.profiler.projectiles_processed = projectile_outcomes.len();
        self.profiler.hits_emitted = self.hits.len();
        self.tick += 1;
        let tick = self.tick;
        let hits = std::mem::take(&mut self.hits);
        let damage_events = std::mem::take(&mut self.damage_events);
        let logs = std::mem::take(&mut self.log_buffer);
        let profiler = self.profiler.clone();

        FrameOutcome {
            tick,
            position,
            velocity,
            on_ground,
            forward: forward_full,
            speed,
            stance,
            coyote_timer,
            jump_buffer_timer,
            player_world_transform,
            camera_world_transform,
            projectiles: projectile_outcomes,
            hits,
            damage_events,
            renderables,
            health: self.state.player.health,
            logs,
            profiler,
        }
    }

    pub fn forward_vector(&self) -> Vec3 {
        let p = &self.state.player;
        Self::forward_with_pitch(p.yaw, p.pitch)
    }

    pub fn camera_matrices(&self, aspect: f32) -> CameraMatrices {
        let transform = Self::camera_transform(&self.state.player, &self.config.camera);
        let world = transform.local_matrix();
        let eye = world.transform_point3(Vec3::ZERO);
        let forward = world.transform_vector3(Vec3::Z);
        let view = world.inverse();
        let projection = Mat4::perspective_rh(
            self.config.camera.fov_y_radians,
            aspect.max(0.01),
            self.config.camera.near,
            self.config.camera.far,
        );
        let view_projection = projection * view;

        CameraMatrices {
            eye,
            forward,
            view,
            projection,
            view_projection,
        }
    }

    fn sync_player_node(&mut self) -> Mat4 {
        let transform = Self::player_transform(&self.state.player);
        self.state
            .scene
            .set_local_transform(self.state.player_node, transform)
            .expect("player node must exist");
        self.state
            .scene
            .world_transform(self.state.player_node)
            .expect("player node must exist")
    }

    fn player_transform(player: &PlayerState) -> Transform {
        let rotation = Quat::from_euler(EulerRot::YXZ, player.yaw, player.pitch, 0.0);
        Transform {
            translation: player.position,
            rotation,
            scale: Vec3::ONE,
        }
    }

    fn sync_camera_node(&mut self) -> Mat4 {
        let transform = Self::camera_transform(&self.state.player, &self.config.camera);
        self.state
            .scene
            .set_local_transform(self.state.camera_node, transform)
            .expect("camera node must exist");
        self.state
            .scene
            .world_transform(self.state.camera_node)
            .expect("camera node must exist")
    }

    fn camera_transform(player: &PlayerState, cam: &CameraConfig) -> Transform {
        let rotation = Quat::from_euler(EulerRot::YXZ, player.yaw, player.pitch, 0.0);
        Transform {
            translation: player.position + Vec3::Y * cam.height_offset,
            rotation,
            scale: Vec3::ONE,
        }
    }

    fn step_projectiles(&mut self, dt: Seconds, gravity: Vec3) -> Vec<ProjectileTelemetry> {
        let mut telemetry = Vec::with_capacity(self.state.projectiles.len());
        let static_colliders: Vec<(NodeId, Collider, Vec3)> = self
            .state
            .static_nodes
            .iter()
            .map(|node| {
                let world = self
                    .state
                    .scene
                    .world_transform(*node)
                    .expect("static node exists");
                let pos = world.transform_point3(Vec3::ZERO);
                let collider = self
                    .state
                    .scene
                    .collider(*node)
                    .expect("static node exists")
                    .cloned();
                (node, collider, pos)
            })
            .filter_map(|(node, collider, pos)| collider.map(|c| (*node, c, pos)))
            .collect();
        let player_state = self.state.player.clone();
        let mut hits_local: Vec<ProjectileHit> = Vec::new();
        let mut damage_local: Vec<DamageEvent> = Vec::new();
        for projectile in &mut self.state.projectiles {
            if !projectile.active {
                continue;
            }
            let start = projectile.position;
            projectile.previous_position = start;
            let applied_gravity = gravity * self.config.projectile.gravity_scale;
            projectile.velocity += applied_gravity * dt;
            let end = projectile.position + projectile.velocity * dt;
            projectile.lifetime -= dt;

            let mut best_hit: Option<(Scalar, ProjectileHit, Option<DamageEvent>)> = None;

            if let Some(t) = sweep_sphere_ground(start, end, self.config.projectile.radius, 0.0) {
                let pos = start.lerp(end, t);
                best_hit = Some((
                    t,
                    ProjectileHit {
                        projectile_id: projectile.id,
                        position: pos,
                        kind: ProjectileHitKind::Ground,
                        tick: self.tick,
                        damage: 0.0,
                    },
                    None,
                ));
            }

            if let Some(t) = sweep_sphere_sphere(
                start,
                end,
                player_state.position,
                self.config.collision.player_radius + self.config.projectile.radius,
            ) {
                let pos = start.lerp(end, t);
                let hit = ProjectileHit {
                    projectile_id: projectile.id,
                    position: pos,
                    kind: ProjectileHitKind::Player(player_state.id),
                    tick: self.tick,
                    damage: self.config.projectile.damage,
                };
                let dmg = DamageEvent {
                    target: DamageTarget::Player(player_state.id),
                    amount: self.config.projectile.damage,
                    tick: self.tick,
                };
                best_hit = pick_earlier(best_hit, t, hit, Some(dmg));
            }

            for (node, collider, center) in &static_colliders {
                let result = match collider {
                    Collider::Sphere { radius } => sweep_sphere_sphere(
                        start,
                        end,
                        *center,
                        radius + self.config.projectile.radius,
                    ),
                    Collider::Aabb { half_extents } => sweep_sphere_aabb(
                        start,
                        end,
                        *center,
                        *half_extents + Vec3::splat(self.config.projectile.radius),
                    ),
                };
                if let Some(t) = result {
                    let pos = start.lerp(end, t);
                    let hit = ProjectileHit {
                        projectile_id: projectile.id,
                        position: pos,
                        kind: ProjectileHitKind::Static(*node),
                        tick: self.tick,
                        damage: self.config.projectile.damage,
                    };
                    let dmg = DamageEvent {
                        target: DamageTarget::Static(*node),
                        amount: self.config.projectile.damage,
                        tick: self.tick,
                    };
                    best_hit = pick_earlier(best_hit, t, hit, Some(dmg));
                }
            }

            if let Some((t_hit, hit, dmg)) = best_hit {
                projectile.position = start.lerp(end, t_hit);
                projectile.active = false;
                hits_local.push(hit);
                if let Some(d) = dmg {
                    damage_local.push(d);
                }
            } else {
                projectile.position = end;
                if projectile.lifetime <= 0.0 {
                    projectile.active = false;
                }
            }
        }

        self.state.projectiles.retain(|p| p.active);

        for p in &self.state.projectiles {
            telemetry.push(ProjectileTelemetry {
                id: p.id,
                position: p.position,
                velocity: p.velocity,
                active: p.active,
            });
        }

        let new_damage_count = damage_local.len();
        let hits_added_start = self.hits.len();
        self.hits.extend(hits_local.iter().cloned());
        self.damage_events.extend(damage_local.iter().cloned());
        self.state.pending_damage = damage_local.clone();
        if let Some(callback) = &self.hit_callback {
            let hits_slice = &self.hits[hits_added_start..];
            let dmg_slice =
                &self.damage_events[self.damage_events.len().saturating_sub(new_damage_count)..];
            for (hit, dmg) in hits_slice.iter().zip(dmg_slice.iter()) {
                callback(hit, dmg);
            }
        } else {
            self.apply_damage_events(&damage_local);
        }
        telemetry
    }

    fn apply_damage_events(&mut self, events: &[DamageEvent]) {
        for evt in events {
            match evt.target {
                DamageTarget::Player(id) if id == self.state.player.id => {
                    self.state.player.health = (self.state.player.health - evt.amount).max(0.0);
                }
                _ => {}
            }
        }
    }

    fn apply_look(player: &mut PlayerState, look_delta: Vec2) {
        player.yaw = wrap_angle(player.yaw + look_delta.x);
        player.pitch = (player.pitch + look_delta.y).clamp(-1.55, 1.55);
    }

    fn build_basis(yaw: Scalar) -> (Vec3, Vec3) {
        let (sin_yaw, cos_yaw) = yaw.sin_cos();
        let forward = Vec3::new(sin_yaw, 0.0, cos_yaw);
        let right = Vec3::new(cos_yaw, 0.0, -sin_yaw);
        (forward, right)
    }

    fn wish_direction(forward: Vec3, right: Vec3, forward_in: Scalar, strafe_in: Scalar) -> Vec3 {
        let mut wish_dir = forward * forward_in + right * strafe_in;
        if wish_dir.length_squared() > 1e-6 {
            wish_dir = wish_dir.normalize();
        }
        wish_dir
    }

    fn apply_ground_friction(player: &mut PlayerState, dt: Seconds, friction: Scalar) {
        let drop = friction * dt;
        let scale = (1.0 - drop).max(0.0);
        player.velocity.x *= scale;
        player.velocity.z *= scale;
    }

    fn apply_ground_accel(
        player: &mut PlayerState,
        wish_dir: Vec3,
        dt: Seconds,
        accel: Scalar,
        max_speed: Scalar,
    ) {
        if wish_dir == Vec3::ZERO {
            return;
        }
        let current_vel = Vec3::new(player.velocity.x, 0.0, player.velocity.z);
        let projected = current_vel.dot(wish_dir);
        let add_speed = accel * dt;
        let capped = (projected + add_speed).min(max_speed);
        let delta = capped - projected;
        player.velocity.x += wish_dir.x * delta;
        player.velocity.z += wish_dir.z * delta;
    }

    fn apply_air_accel(
        player: &mut PlayerState,
        wish_dir: Vec3,
        dt: Seconds,
        accel: Scalar,
        max_speed: Scalar,
    ) {
        if wish_dir == Vec3::ZERO {
            return;
        }
        let current_vel = Vec3::new(player.velocity.x, 0.0, player.velocity.z);
        let projected = current_vel.dot(wish_dir);
        let add_speed = (accel * dt).min(max_speed - projected);
        if add_speed <= 0.0 {
            return;
        }
        player.velocity.x += wish_dir.x * add_speed;
        player.velocity.z += wish_dir.z * add_speed;
    }

    fn try_jump(player: &mut PlayerState, input: &InputFrame, movement: &MovementConfig) {
        let wants_jump = input.jump || player.jump_buffer_timer > 0.0;
        if wants_jump && (player.on_ground || player.coyote_timer > 0.0) {
            player.velocity.y = movement.jump_speed;
            player.on_ground = false;
            player.coyote_timer = 0.0;
            player.jump_buffer_timer = 0.0;
        }
    }

    fn handle_ground_contact(player: &mut PlayerState, coyote_time: Seconds) {
        if player.position.y <= 0.0 {
            player.position.y = 0.0;
            if player.velocity.y < 0.0 {
                player.velocity.y = 0.0;
            }
            if !player.on_ground {
                player.coyote_timer = coyote_time;
            }
            player.on_ground = true;
        } else {
            player.on_ground = false;
        }
    }

    fn resolve_stance(player: &mut PlayerState, movement: &MovementConfig, max_speed: Scalar) {
        if player.stance == Stance::Crouching {
            let horizontal = Vec3::new(player.velocity.x, 0.0, player.velocity.z);
            if horizontal.length() > movement.crouch_speed {
                let dir = horizontal.normalize();
                let clamped = dir * movement.crouch_speed;
                player.velocity.x = clamped.x;
                player.velocity.z = clamped.z;
            }
        } else {
            let horizontal = Vec3::new(player.velocity.x, 0.0, player.velocity.z);
            if horizontal.length() > max_speed {
                let dir = horizontal.normalize();
                let clamped = dir * max_speed;
                player.velocity.x = clamped.x;
                player.velocity.z = clamped.z;
            }
        }
    }

    fn movement_speed(stance: Stance, movement: &MovementConfig, sprint: bool) -> Scalar {
        let base = match stance {
            Stance::Standing => movement.max_speed,
            Stance::Crouching => movement.crouch_speed,
        };
        if sprint && stance == Stance::Standing {
            base * 1.2
        } else {
            base
        }
    }

    fn forward_with_pitch(yaw: Scalar, pitch: Scalar) -> Vec3 {
        let (sin_yaw, cos_yaw) = yaw.sin_cos();
        let (sin_pitch, cos_pitch) = pitch.sin_cos();
        Vec3::new(cos_pitch * sin_yaw, sin_pitch, cos_pitch * cos_yaw)
    }
}

impl InputFrame {
    pub fn idle() -> Self {
        Self::default()
    }

    pub fn with_movement(forward: Scalar, strafe: Scalar) -> Self {
        Self {
            forward,
            strafe,
            ..Self::default()
        }
    }
}

fn mix(seed: u64, val: u64) -> u64 {
    let rotated = seed.rotate_left(5) ^ seed.rotate_right(7);
    rotated.wrapping_add(0x9E37_79B9_7F4A_7C15) ^ val.wrapping_mul(0x85EB_CA6B_6C8B_65D9)
}

fn mix_f32(seed: u64, val: f32) -> u64 {
    mix(seed, val.to_bits() as u64)
}

fn mix_vec3(seed: u64, vec: Vec3) -> u64 {
    let h = mix_f32(seed, vec.x);
    let h = mix_f32(h, vec.y);
    mix_f32(h, vec.z)
}

fn mix_quat(seed: u64, quat: Quat) -> u64 {
    let h = mix_f32(seed, quat.x);
    let h = mix_f32(h, quat.y);
    let h = mix_f32(h, quat.z);
    mix_f32(h, quat.w)
}

fn mix_transform(seed: u64, transform: &Transform) -> u64 {
    let h = mix_vec3(seed, transform.translation);
    let h = mix_quat(h, transform.rotation);
    mix_vec3(h, transform.scale)
}

fn sweep_sphere_ground(start: Vec3, end: Vec3, radius: Scalar, plane_y: Scalar) -> Option<Scalar> {
    let start_offset = start.y - radius - plane_y;
    let end_offset = end.y - radius - plane_y;
    if start_offset <= 0.0 {
        return Some(0.0);
    }
    if (start_offset > 0.0 && end_offset > 0.0) || (start_offset - end_offset).abs() < 1e-6 {
        return None;
    }
    let t = start_offset / (start_offset - end_offset);
    if t >= 0.0 && t <= 1.0 {
        Some(t)
    } else {
        None
    }
}

fn sweep_sphere_sphere(start: Vec3, end: Vec3, center: Vec3, radius_sum: Scalar) -> Option<Scalar> {
    let d = end - start;
    let m = start - center;
    let a = d.length_squared();
    if a < 1e-9 {
        if m.length_squared() <= radius_sum * radius_sum {
            return Some(0.0);
        }
        return None;
    }
    let b = m.dot(d);
    let c = m.length_squared() - radius_sum * radius_sum;
    if c <= 0.0 {
        return Some(0.0);
    }
    if b > 0.0 {
        return None;
    }
    let disc = b * b - a * c;
    if disc < 0.0 {
        return None;
    }
    let t = (-b - disc.sqrt()) / a;
    if t >= 0.0 && t <= 1.0 {
        Some(t)
    } else {
        None
    }
}

fn sweep_sphere_aabb(start: Vec3, end: Vec3, center: Vec3, half_extents: Vec3) -> Option<Scalar> {
    let dir = end - start;
    let mut t_min: Scalar = 0.0;
    let mut t_max: Scalar = 1.0;
    let p0 = start - center;

    for i in 0..3 {
        let p0_component = p0[i];
        let dir_component = dir[i];
        let min = -half_extents[i];
        let max = half_extents[i];

        if dir_component.abs() < 1e-8 {
            if p0_component < min || p0_component > max {
                return None;
            }
        } else {
            let inv = 1.0 / dir_component;
            let mut t1 = (min - p0_component) * inv;
            let mut t2 = (max - p0_component) * inv;
            if t1 > t2 {
                std::mem::swap(&mut t1, &mut t2);
            }
            t_min = t_min.max(t1);
            t_max = t_max.min(t2);
            if t_min > t_max {
                return None;
            }
        }
    }

    if t_min >= 0.0 && t_min <= 1.0 {
        Some(t_min)
    } else {
        None
    }
}

fn pick_earlier(
    current: Option<(Scalar, ProjectileHit, Option<DamageEvent>)>,
    new_t: Scalar,
    hit: ProjectileHit,
    dmg: Option<DamageEvent>,
) -> Option<(Scalar, ProjectileHit, Option<DamageEvent>)> {
    match current {
        Some((t_old, old_hit, old_dmg)) if t_old <= new_t => Some((t_old, old_hit, old_dmg)),
        _ => Some((new_t, hit, dmg)),
    }
}

fn mix_bool(seed: u64, val: bool) -> u64 {
    mix(seed, if val { 1 } else { 0 })
}

fn mix_stance(seed: u64, stance: Stance) -> u64 {
    let tag = match stance {
        Stance::Standing => 0,
        Stance::Crouching => 1,
    };
    mix(seed, tag)
}

fn mix_scene_kind(seed: u64, kind: SceneNodeKind) -> u64 {
    let tag = match kind {
        SceneNodeKind::Root => 11,
        SceneNodeKind::Player => 17,
        SceneNodeKind::Static => 23,
        SceneNodeKind::Camera => 31,
        SceneNodeKind::Mesh => 37,
    };
    mix(seed, tag)
}

fn mix_flags(seed: u64, flags: SceneNodeFlags) -> u64 {
    mix(seed, flags.bits() as u64)
}

fn mix_str(seed: u64, value: &str) -> u64 {
    value.bytes().fold(seed, |acc, byte| {
        mix(acc, byte as u64 ^ 0xA076_1D64_89C1_647D)
    })
}

fn checksum_world(state: &WorldState, tick: Tick) -> u64 {
    let mut h = mix(0xA24B_AED4_963E_E407, tick);
    let player = &state.player;
    h = mix_vec3(h, state.gravity);
    h = mix_vec3(h, player.position);
    h = mix_vec3(h, player.velocity);
    h = mix_f32(h, player.health);
    h = mix_f32(h, player.yaw);
    h = mix_f32(h, player.pitch);
    h = mix_bool(h, player.on_ground);
    h = mix_stance(h, player.stance);
    h = mix_f32(h, player.coyote_timer);
    h = mix_f32(h, player.jump_buffer_timer);
    h = mix_f32(h, player.health);
    let scene = &state.scene;
    let scene_len = scene.graph().len();
    h = mix(h, scene_len as u64);
    for idx in 0..scene_len {
        let node_id = NodeId::new(idx as u32);
        let transform = scene
            .graph()
            .local_transform(node_id)
            .expect("scene invariant");
        let parent = scene.graph().parent(node_id).expect("scene invariant");
        let parent_val = parent.map(|p| p.index() as u64).unwrap_or(u64::MAX);
        h = mix_transform(h, &transform);
        h = mix(h, parent_val);

        if let Ok(meta) = scene.node_meta(node_id) {
            h = mix_str(h, &meta.name);
            h = mix_scene_kind(h, meta.kind.clone());
            h = mix_flags(h, meta.flags);
        }
    }
    for node in &state.static_nodes {
        h = mix(h, node.index() as u64);
    }

    h = mix(h, state.projectiles.len() as u64);
    h = mix(h, state.next_projectile_id as u64);
    for proj in &state.projectiles {
        h = mix(h, proj.id as u64);
        h = mix_vec3(h, proj.position);
        h = mix_vec3(h, proj.previous_position);
        h = mix_vec3(h, proj.velocity);
        h = mix_f32(h, proj.lifetime);
        h = mix_bool(h, proj.active);
    }
    h = mix(h, state.meshes.len() as u64);
    for mesh in &state.meshes {
        h = mix(h, mesh.node.index() as u64);
        h = match &mesh.material {
            Material::Unlit { color } => mix_vec3(h, *color),
            Material::Pbr {
                base_color,
                metallic,
                roughness,
            } => {
                let h = mix_vec3(h, *base_color);
                let h = mix_f32(h, *metallic);
                mix_f32(h, *roughness)
            }
        };
    }
    h = mix(h, state.pending_damage.len() as u64);
    for dmg in &state.pending_damage {
        h = mix(h, dmg.tick);
        h = mix_f32(h, dmg.amount);
        match dmg.target {
            DamageTarget::Player(id) => h = mix(h, id as u64),
            DamageTarget::Static(node) => h = mix(h, node.index() as u64 + 0xBEEF),
        }
    }

    h
}

fn wrap_angle(angle: Scalar) -> Scalar {
    let mut a = angle;
    while a > std::f32::consts::PI {
        a -= std::f32::consts::TAU;
    }
    while a < -std::f32::consts::PI {
        a += std::f32::consts::TAU;
    }
    a
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_forward_input() -> InputFrame {
        InputFrame {
            forward: 1.0,
            ..Default::default()
        }
    }

    #[test]
    fn moves_forward_on_ground() {
        let mut game = Game::default();
        let start_z = game.state.player.position.z;
        for _ in 0..10 {
            game.step(&with_forward_input());
        }
        assert!(game.state.player.position.z > start_z);
        assert!(game.state.player.velocity.z > 0.0);
    }

    #[test]
    fn jumps_when_grounded() {
        let mut game = Game::default();
        let input = InputFrame {
            jump: true,
            ..Default::default()
        };
        let result = game.step(&input);
        assert!(!result.on_ground);
        assert!(result.velocity.y > 0.0);
    }

    #[test]
    fn crouching_clamps_speed() {
        let mut game = Game::default();
        game.state.player.velocity.x = 100.0;
        let input = InputFrame {
            crouch: true,
            ..Default::default()
        };
        game.step(&input);
        let horizontal_speed = Vec3::new(
            game.state.player.velocity.x,
            0.0,
            game.state.player.velocity.z,
        )
        .length();
        assert!(horizontal_speed <= game.config.movement.crouch_speed + 0.01);
    }

    #[test]
    fn snapshot_restore_keeps_state_in_sync() {
        let mut game = Game::default();
        let input = InputFrame {
            forward: 1.0,
            jump: true,
            ..Default::default()
        };

        for _ in 0..5 {
            game.step(&input);
        }

        let snapshot = game.snapshot();

        let mut branched = Game::new(game.config().clone());
        branched.restore_snapshot(&snapshot);

        for _ in 0..3 {
            game.step(&input);
            branched.step(&input);
        }

        assert_eq!(game.state, branched.state);
        assert_eq!(game.tick(), branched.tick());
        assert_eq!(game.checksum(), branched.checksum());
    }

    #[test]
    fn projectile_advances_and_expires() {
        let mut game = Game::default();
        let id = game.spawn_projectile(Vec3::new(0.0, 1.0, 0.0), Vec3::Z);
        let mut last_pos = Vec3::ZERO;
        for _ in 0..5 {
            let frame = game.step(&InputFrame::default());
            let proj = frame
                .projectiles
                .iter()
                .find(|p| p.id == id)
                .expect("projectile present");
            assert!(proj.position != last_pos);
            last_pos = proj.position;
        }

        // Advance far enough to expire by lifetime.
        for _ in 0..1000 {
            game.step(&InputFrame::default());
        }
        let frame = game.step(&InputFrame::default());
        assert!(frame.projectiles.is_empty());
    }

    #[test]
    fn projectile_hits_ground_and_is_removed() {
        let mut game = Game::default();
        // Shoot slightly downward so it hits the ground quickly.
        let id = game.spawn_projectile(Vec3::new(0.0, 0.1, 0.0), Vec3::new(0.0, -1.0, 0.0));
        let mut hit_ground = false;
        for _ in 0..120 {
            let frame = game.step(&InputFrame::default());
            if frame
                .hits
                .iter()
                .any(|h| h.projectile_id == id && matches!(h.kind, ProjectileHitKind::Ground))
            {
                hit_ground = true;
                break;
            }
        }
        assert!(hit_ground, "projectile should be removed after ground hit");
    }

    #[test]
    fn projectile_hits_player_and_records_hit() {
        let mut game = Game::default();
        game.state.player.position = Vec3::new(0.0, 0.0, 0.0);
        let id = game.spawn_projectile(Vec3::new(0.0, 0.2, -0.3), Vec3::new(0.0, -0.05, 1.0));
        let mut hit_player = false;
        for _ in 0..30 {
            let frame = game.step(&InputFrame::default());
            if frame.hits.iter().any(|h| {
                h.projectile_id == id
                    && matches!(h.kind, ProjectileHitKind::Player(pid) if pid == game.state.player.id)
            }) {
                hit_player = true;
                break;
            }
        }
        assert!(hit_player, "projectile should report a player hit");
    }

    #[test]
    fn projectile_hits_static_node() {
        let mut game = Game::default();
        let static_node = game.add_static_node(
            "block",
            Transform::from_translation(Vec3::new(0.0, 1.0, 2.0)),
        );
        game.scene_mut()
            .set_collider(static_node, Some(Collider::Sphere { radius: 0.5 }))
            .unwrap();

        let id = game.spawn_projectile(Vec3::new(0.0, 1.0, 0.0), Vec3::Z);
        let mut hit_static = false;
        for _ in 0..60 {
            let frame = game.step(&InputFrame::default());
            if frame.hits.iter().any(|h| {
                h.projectile_id == id
                    && matches!(h.kind, ProjectileHitKind::Static(node) if node == static_node)
            }) {
                hit_static = true;
                break;
            }
        }
        assert!(hit_static, "projectile should hit static node");
    }

    #[test]
    fn projectile_sweep_hits_ground_with_large_dt() {
        let mut config = Config::default();
        config.fixed_dt = 0.5;
        let mut game = Game::new(config);
        let ground_node = game.state.static_nodes[0];
        let id = game.spawn_projectile(Vec3::new(5.0, 5.0, 0.0), Vec3::new(0.0, -100.0, 0.0));
        let mut hit = false;
        for _ in 0..3 {
            let frame = game.step(&InputFrame::default());
            if frame.hits.iter().any(|h| {
                h.projectile_id == id
                    && (matches!(h.kind, ProjectileHitKind::Ground)
                        || matches!(h.kind, ProjectileHitKind::Static(node) if node == ground_node))
            }) {
                hit = true;
                break;
            }
        }
        assert!(hit, "sweep should catch ground hit even with large dt");
    }

    #[test]
    fn projectile_sweep_hits_static_aabb() {
        let mut config = Config::default();
        config.projectile.speed = 400.0;
        config.fixed_dt = 0.2;
        config.projectile.gravity_scale = 0.0;
        let mut game = Game::new(config);
        game.state.player.position = Vec3::new(1000.0, 1000.0, 1000.0);
        let static_node = game.add_static_node(
            "wall",
            Transform::from_translation(Vec3::new(0.0, 0.0, 5.0)),
        );
        game.scene_mut()
            .set_collider(
                static_node,
                Some(Collider::Aabb {
                    half_extents: Vec3::new(1.0, 1.0, 1.0),
                }),
            )
            .unwrap();

        let id = game.spawn_projectile(Vec3::new(0.0, 0.5, -5.0), Vec3::new(0.0, 0.0, 1.0));
        let mut hit = false;
        for _ in 0..10 {
            let frame = game.step(&InputFrame::default());
            if frame.hits.iter().any(|h| {
                h.projectile_id == id
                    && matches!(h.kind, ProjectileHitKind::Static(node) if node == static_node)
            }) {
                hit = true;
                break;
            }
        }
        assert!(hit, "sweep should detect AABB hit with fast projectile");
    }

    #[test]
    fn damage_applies_to_player_without_callback() {
        let mut game = Game::default();
        let start_health = game.state.player.health;
        let id = game.spawn_projectile(Vec3::new(0.0, 0.2, -0.5), Vec3::new(0.0, 0.0, 10.0));
        for _ in 0..10 {
            let frame = game.step(&InputFrame::default());
            if frame
                .hits
                .iter()
                .any(|h| matches!(h.kind, ProjectileHitKind::Player(_)) && h.projectile_id == id)
            {
                break;
            }
        }
        assert!(
            game.state.player.health < start_health,
            "player health should reduce when hit"
        );
    }

    #[test]
    fn damage_not_auto_applied_when_callback_set() {
        let mut game = Game::default();
        let start_health = game.state.player.health;
        let hits_seen = std::sync::Arc::new(std::sync::Mutex::new(0u32));
        let hits_seen_clone = hits_seen.clone();
        game.set_hit_callback(move |_hit, _dmg| {
            let mut guard = hits_seen_clone.lock().unwrap();
            *guard += 1;
        });

        let id = game.spawn_projectile(Vec3::new(0.0, 0.2, -0.5), Vec3::new(0.0, 0.0, 10.0));
        for _ in 0..10 {
            let frame = game.step(&InputFrame::default());
            if frame
                .hits
                .iter()
                .any(|h| matches!(h.kind, ProjectileHitKind::Player(_)) && h.projectile_id == id)
            {
                break;
            }
        }

        let count = *hits_seen.lock().unwrap();
        assert!(count > 0, "callback should receive hit");
        assert_eq!(
            game.state.player.health, start_health,
            "health should not change when callback handles damage"
        );
    }

    #[test]
    fn player_scene_node_tracks_transform() {
        let mut game = Game::default();
        game.state.player.position = Vec3::new(3.0, 2.0, -1.0);
        game.state.player.yaw = 0.5;
        game.state.player.pitch = -0.1;

        let outcome = game.step(&InputFrame::default());
        let player_world = game
            .state
            .scene
            .world_transform(game.state.player_node)
            .unwrap();

        let pos_from_scene = player_world.transform_point3(Vec3::ZERO);
        let pos_from_outcome = outcome.player_world_transform.transform_point3(Vec3::ZERO);

        assert_eq!(pos_from_scene, game.state.player.position);
        assert_eq!(pos_from_scene, pos_from_outcome);
    }

    #[test]
    fn camera_node_tracks_transform() {
        let mut game = Game::default();
        game.state.player.position = Vec3::new(-2.0, 1.5, 4.0);
        game.state.player.yaw = -0.3;
        game.state.player.pitch = 0.2;

        let outcome = game.step(&InputFrame::default());
        let camera_world = game
            .state
            .scene
            .world_transform(game.state.camera_node)
            .unwrap();
        let cam_eye = camera_world.transform_point3(Vec3::ZERO);
        let cam_forward = camera_world.transform_vector3(Vec3::Z).normalize();

        let mats = game.camera_matrices(16.0 / 9.0);
        assert!((cam_eye - mats.eye).length() < 1e-4);
        assert!((cam_forward - mats.forward.normalize()).length() < 1e-5);
        assert_eq!(outcome.camera_world_transform, camera_world);
    }

    #[test]
    fn world_snapshot_includes_nodes() {
        let mut game = Game::default();
        game.add_static_node(
            "pillar",
            Transform::from_translation(Vec3::new(0.0, 0.5, 2.0)),
        );

        let snapshot = game.scene_world_snapshot().expect("snapshot scene");
        let ids: Vec<NodeId> = snapshot.iter().map(|n| n.id).collect();
        assert!(ids.contains(&game.state.world_root));
        assert!(ids.contains(&game.state.player_node));
        assert!(ids.contains(&game.state.camera_node));
        assert_eq!(snapshot.len(), game.state.scene.graph().len());
    }

    #[test]
    fn default_nodes_have_expected_flags() {
        let game = Game::default();
        let scene = &game.state.scene;

        let player_flags = scene.flags(game.state.player_node).unwrap();
        assert!(player_flags.contains(SceneNodeFlags::VISIBLE));
        assert!(player_flags.contains(SceneNodeFlags::DYNAMIC));

        let ground_flags = scene.flags(game.state.static_nodes[0]).unwrap();
        assert!(ground_flags.contains(SceneNodeFlags::VISIBLE));
        assert!(ground_flags.contains(SceneNodeFlags::STATIC_GEOMETRY));

        let camera_flags = scene.flags(game.state.camera_node).unwrap();
        assert!(camera_flags.contains(SceneNodeFlags::CAMERA));
    }

    #[test]
    fn transform_buffer_filters_by_flags() {
        let mut game = Game::default();
        let hidden = game.state.scene.spawn_with_flags(
            Transform::identity(),
            "hidden",
            SceneNodeKind::Static,
            SceneNodeFlags::NONE,
        );
        game.state
            .scene
            .set_parent(hidden, Some(game.state.world_root))
            .unwrap();

        let buffer = game
            .transform_buffer(SceneNodeFlags::VISIBLE)
            .expect("transform buffer");
        let ids: Vec<NodeId> = buffer.entries.iter().map(|e| e.id).collect();

        assert!(ids.contains(&game.state.player_node));
        assert!(ids.contains(&game.state.static_nodes[0]));
        assert!(!ids.contains(&hidden));
        assert!(buffer
            .entries
            .iter()
            .all(|entry| entry.flags.contains(SceneNodeFlags::VISIBLE)));
    }

    #[test]
    fn snapshot_bytes_round_trip() {
        let mut game = Game::default();
        let input = InputFrame {
            forward: 0.5,
            jump: true,
            ..Default::default()
        };

        for _ in 0..8 {
            game.step(&input);
        }

        let bytes = game.snapshot_to_bytes().expect("encode snapshot");
        let mut restored = Game::new(game.config().clone());
        restored
            .restore_snapshot_bytes(&bytes)
            .expect("decode snapshot");

        assert_eq!(game.state, restored.state);
        assert_eq!(game.checksum(), restored.checksum());
    }

    #[test]
    fn static_nodes_attach_to_world_root() {
        let mut game = Game::default();
        let wall = game.add_static_node(
            "wall",
            Transform::from_translation(Vec3::new(10.0, 0.0, 0.0)),
        );
        let parent = game
            .state
            .scene
            .graph()
            .parent(wall)
            .expect("node should exist");
        assert_eq!(parent, Some(game.state.world_root));
        assert!(game.state.static_nodes.contains(&wall));
    }
}
