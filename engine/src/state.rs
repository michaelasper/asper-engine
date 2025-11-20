use crate::{Material, PlayerId, ProjectileId, Scalar, Seconds, Tick};
use glam::Vec3;
use serde::{Deserialize, Serialize};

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
pub struct Projectile {
    pub id: ProjectileId,
    pub position: Vec3,
    pub previous_position: Vec3,
    pub velocity: Vec3,
    pub lifetime: Seconds,
    pub active: bool,
}

impl Projectile {
    pub fn new(id: ProjectileId, position: Vec3, velocity: Vec3, max_lifetime: Seconds) -> Self {
        Self {
            id,
            position,
            previous_position: position,
            velocity,
            lifetime: max_lifetime,
            active: true,
        }
    }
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
    Static(crate::NodeId),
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
    Static(crate::NodeId),
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct MeshInstance {
    pub node: crate::NodeId,
    pub material: Material,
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
