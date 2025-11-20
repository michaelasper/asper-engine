use crate::{DamageEvent, ProjectileHit, Scalar};
use glam::Vec3;

pub fn sweep_sphere_ground(
    start: Vec3,
    end: Vec3,
    radius: Scalar,
    plane_y: Scalar,
) -> Option<Scalar> {
    let start_offset = start.y - radius - plane_y;
    let end_offset = end.y - radius - plane_y;
    if start_offset <= 0.0 {
        return Some(0.0);
    }
    if (start_offset > 0.0 && end_offset > 0.0) || (start_offset - end_offset).abs() < 1e-6 {
        return None;
    }
    let t = start_offset / (start_offset - end_offset);
    if (0.0..=1.0).contains(&t) {
        Some(t)
    } else {
        None
    }
}

pub fn sweep_sphere_sphere(
    start: Vec3,
    end: Vec3,
    center: Vec3,
    radius_sum: Scalar,
) -> Option<Scalar> {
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
    if (0.0..=1.0).contains(&t) {
        Some(t)
    } else {
        None
    }
}

pub fn sweep_sphere_aabb(
    start: Vec3,
    end: Vec3,
    center: Vec3,
    half_extents: Vec3,
) -> Option<Scalar> {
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

    if (0.0..=1.0).contains(&t_min) {
        Some(t_min)
    } else {
        None
    }
}

pub fn pick_earlier(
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
