use crate::{Draw, Shader, Transformation, Uniform, UniformValue, Vec3};
use std::any::Any;

mod directional_light;
mod point_light;
mod spot_light;

pub use directional_light::*;
pub use point_light::*;
pub use spot_light::*;

#[derive(Clone, Copy)]
pub enum LightKind {
    PointLight {
        intensity: f32,
    },
    DirectionalLight {
        direction: Vec3,
    },
    Spotlight {
        position: Vec3,
        direction: Vec3,
        cutoff: f32,
        outer_cutoff: f32,
    },
}

impl Uniform for LightKind {
    fn into_uniform_value(self) -> UniformValue {
        match self {
            Self::PointLight { .. } => UniformValue::Int(0),
            Self::DirectionalLight { .. } => UniformValue::Int(1),
            Self::Spotlight { .. } => UniformValue::Int(2),
        }
    }
}

pub trait Light: Transformation + Any + 'static {
    fn kind(&self) -> LightKind;
    fn illuminate(&self, shader: &Shader, light_idx: usize);
}

impl<L: Light> Draw for L {
    fn draw(&self, shader: &Shader) {
        self.illuminate(shader, 0);
    }
}
