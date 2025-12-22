use crate::Vec3;

mod directional_light;
mod point_light;
mod spot_light;

pub use directional_light::*;
pub use point_light::*;
pub use spot_light::*;

use crate::{Actor, Uniform, UniformValue};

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

pub trait Light: Actor {
    fn kind(&self) -> LightKind;
}
