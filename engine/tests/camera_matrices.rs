use engine::Game;
use glam::Vec4;

fn ndc_z_for_viewspace_point(vp: glam::Mat4, view_z: f32) -> f32 {
    // In view space (right-handed), points in front of the camera are at negative Z.
    let clip: Vec4 = vp * glam::Vec4::new(0.0, 0.0, view_z, 1.0);
    clip.z / clip.w
}

#[test]
fn camera_view_projection_conventions_are_explicit() {
    let game = Game::default();
    let m = game.camera_matrices(16.0 / 9.0);

    // A point straight in front of the camera in VIEW space.
    // glam's Mat4::perspective_rh uses OpenGL-style clip space (NDC z in [-1, 1]).
    let z_raw = ndc_z_for_viewspace_point(m.view_projection_raw, -1.0);
    assert!(
        (-1.0..=1.0).contains(&z_raw),
        "raw view_projection should yield OpenGL-style NDC z in [-1,1], got {z_raw}"
    );

    // The WGPU view-projection converts to WebGPU/D3D/Vulkan clip space (NDC z in [0, 1]).
    let z_wgpu = ndc_z_for_viewspace_point(m.view_projection_wgpu, -1.0);
    assert!(
        (0.0..=1.0).contains(&z_wgpu),
        "wgpu view_projection should yield NDC z in [0,1], got {z_wgpu}"
    );
}
