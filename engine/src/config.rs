use crate::{Scalar, Seconds};
use serde::{Deserialize, Serialize};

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
            max_speed: 12.0,
            acceleration: 150.0,
            air_acceleration: 55.0,
            friction: 8.0,
            gravity: 32.0,
            jump_speed: 11.5,
            crouch_speed: 6.0,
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
            fov_y_radians: 90.0f32.to_radians(),
            near: 0.05,
            far: 1_000.0,
            height_offset: 1.6,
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
    pub player_half_height: Scalar,
}

impl Default for CollisionConfig {
    fn default() -> Self {
        Self {
            player_radius: 0.5,
            static_hit_radius: 0.5,
            player_half_height: 0.9,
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
