//! Coordinate spaces, clip-space conventions, and conversions.
//!
//! This engine uses the standard transform pipeline:
//!
//! ```text
//! local/object -> world -> view -> clip -> NDC -> screen
//! ```
//!
//! The subtle part is the **NDC Z range** convention used by the projection matrix.
//! Different graphics APIs disagree:
//!
//! ## OpenGL-style ("raw")
//! - NDC X/Y: `[-1, 1]`
//! - NDC Z: `[-1, 1]`
//!
//! In this codebase, [`glam::Mat4::perspective_rh`] produces an OpenGL-style
//! projection. We call the resulting view-projection matrix **raw**.
//!
//! ## WebGPU / D3D / Vulkan-style ("wgpu")
//! - NDC X/Y: `[-1, 1]`
//! - NDC Z: `[0, 1]`
//!
//! WebGPU follows the D3D/Vulkan convention.
//!
//! ## Why we expose both matrices
//! Renderers that expect WebGPU conventions must *not* receive the raw matrix.
//! Conversely, applying the fixup matrix twice will silently break depth.
//!
//! To make this explicit, [`crate::CameraMatrices`] exposes:
//! - `view_projection_raw`: `projection * view` (NDC Z `[-1, 1]`)
//! - `view_projection_wgpu`: `OPENGL_TO_WGPU_MATRIX * projection * view` (NDC Z `[0, 1]`)
//!
//! A guardrail test (`engine/tests/camera_matrices.rs`) asserts these ranges.
