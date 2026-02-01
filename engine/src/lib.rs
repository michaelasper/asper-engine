//! Core engine crate.
//!
//! For coordinate spaces / clip-space conventions (raw OpenGL-style vs WebGPU-ready),
//! see [`coordinate_spaces`].

mod config;
pub mod coordinate_spaces;
mod game;
mod presets;
mod projectile;
mod renderer;
mod scene;
mod state;
mod static_colliders;
mod types;

pub use config::*;
pub use game::*;
pub use presets::*;
pub use projectile::*;
pub use renderer::*;
pub use scene::*;
pub use state::*;
pub use static_colliders::*;
pub use types::*;
