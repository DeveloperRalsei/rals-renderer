mod buffers;
mod camera;
mod geometry;
mod light;
mod material;
mod mesh;
mod renderer;
mod scene;
mod shader;
mod shapes;
mod texture;
mod window;

pub use buffers::*;
pub use camera::*;
pub use geometry::*;
pub use light::*;
pub use material::*;
pub use mesh::*;
pub use renderer::*;
pub use scene::*;
pub use shader::*;
pub use shapes::*;
pub use texture::*;
pub use window::*;

pub use nalgebra_glm::{
    Mat2, Mat3, Mat4, Vec2, Vec3, Vec4, rotate, scale, translate, vec2, vec3, vec4,
};
pub(crate) use nalgebra_glm::{cross, dot, look_at, normalize, ortho, perspective};

#[cfg(feature = "glfw")]
pub use glfw;

#[cfg(feature = "gl")]
pub use gl;

#[cfg(feature = "glm")]
pub use nalgebra_glm as glm;
