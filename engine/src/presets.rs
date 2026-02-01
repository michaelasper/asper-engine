use glam::{Quat, Vec3};

use crate::{Collider, Config, Game, Material, NodeId, Transform};

/// Config tuned for a fast, Quake-like feel.
pub fn quake_fps_config() -> Config {
    Config {
        movement: crate::MovementConfig {
            max_speed: 14.5,
            acceleration: 320.0,
            air_acceleration: 180.0,
            friction: 6.0,
            gravity: 28.0,
            jump_speed: 10.5,
            crouch_speed: 7.0,
            coyote_time: 0.08,
            jump_buffer: 0.1,
        },
        camera: crate::CameraConfig {
            fov_y_radians: 100.0f32.to_radians(),
            height_offset: 1.6,
            near: 0.05,
            far: 1_000.0,
        },
        projectile: crate::ProjectileConfig {
            speed: 70.0,
            max_lifetime: 6.0,
            gravity_scale: 1.0,
            radius: 0.12,
            damage: 25.0,
        },
        collision: crate::CollisionConfig {
            player_radius: 0.5,
            static_hit_radius: 0.5,
            player_half_height: 0.9,
        },
        damage: crate::DamageConfig::default(),
        fixed_dt: Config::default().fixed_dt,
    }
}

/// Block-out arena used by the demo; returns the nodes that were added.
pub fn build_quake_arena(game: &mut Game) -> Vec<NodeId> {
    let mut created = Vec::new();

    if let Some(ground) = game.state().static_nodes.first().copied() {
        let _ = game.scene_mut().set_local_transform(
            ground,
            Transform {
                translation: Vec3::new(0.0, -0.1, 0.0),
                rotation: Quat::IDENTITY,
                scale: Vec3::new(120.0, 0.2, 120.0),
            },
        );
        let _ = game.scene_mut().set_material(
            ground,
            Some(Material::Unlit {
                color: Vec3::new(0.16, 0.58, 0.28),
            }),
        );
    }

    let wall_color = Vec3::new(0.32, 0.35, 0.48);
    let walls = [
        (Vec3::new(0.0, 2.0, 60.0), Vec3::new(140.0, 4.0, 2.0)),
        (Vec3::new(0.0, 2.0, -60.0), Vec3::new(140.0, 4.0, 2.0)),
        (Vec3::new(70.0, 2.0, 0.0), Vec3::new(2.0, 4.0, 140.0)),
        (Vec3::new(-70.0, 2.0, 0.0), Vec3::new(2.0, 4.0, 140.0)),
    ];
    for (idx, (pos, scale)) in walls.iter().enumerate() {
        created.push(spawn_block(
            game,
            format!("wall-{idx}"),
            *pos,
            *scale,
            wall_color,
        ));
    }

    let cover_color = Vec3::new(0.62, 0.5, 0.36);
    let cover = [
        (Vec3::new(12.0, 1.0, -10.0), Vec3::new(4.0, 2.0, 4.0)),
        (Vec3::new(-8.0, 1.0, -4.0), Vec3::new(5.0, 2.0, 3.0)),
        (Vec3::new(6.0, 1.0, 8.0), Vec3::new(3.0, 2.0, 5.0)),
        (Vec3::new(-14.0, 1.0, 16.0), Vec3::new(4.0, 2.0, 4.0)),
    ];
    for (idx, (pos, scale)) in cover.iter().enumerate() {
        created.push(spawn_block(
            game,
            format!("cover-{idx}"),
            *pos,
            *scale,
            cover_color,
        ));
    }

    let pillar_color = Vec3::new(0.5, 0.46, 0.38);
    let pillars = [
        (Vec3::new(18.0, 1.5, 12.0), Vec3::new(3.0, 3.0, 3.0)),
        (Vec3::new(-22.0, 1.5, -10.0), Vec3::new(3.0, 3.0, 3.0)),
    ];
    for (idx, (pos, scale)) in pillars.iter().enumerate() {
        created.push(spawn_block(
            game,
            format!("pillar-{idx}"),
            *pos,
            *scale,
            pillar_color,
        ));
    }

    let ramp_scale = Vec3::new(6.0, 1.0, 10.0);
    created.push(spawn_block(
        game,
        "ramp".into(),
        Vec3::new(-2.0, 0.5, -18.0),
        ramp_scale,
        Vec3::new(0.42, 0.46, 0.6),
    ));

    let platform_scale = Vec3::new(12.0, 1.0, 12.0);
    created.push(spawn_block(
        game,
        "platform".into(),
        Vec3::new(-2.0, 3.0, -28.0),
        platform_scale,
        Vec3::new(0.3, 0.35, 0.52),
    ));

    created
}

fn spawn_block(game: &mut Game, name: String, pos: Vec3, scale: Vec3, color: Vec3) -> NodeId {
    let node = game.add_mesh(
        name,
        Transform {
            translation: pos,
            rotation: Quat::IDENTITY,
            scale,
        },
        Some(Material::Unlit { color }),
    );
    let _ = game.scene_mut().set_collider(
        node,
        Some(Collider::Aabb {
            half_extents: scale * 0.5,
        }),
    );
    node
}
