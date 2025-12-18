mod directional_light;
mod point_light;

pub use directional_light::*;
pub use point_light::*;

use crate::{Actor, Uniform, UniformValue};

#[derive(Clone, Copy)]
pub enum LightKind {
    PointLight,
    DirectionalLight,
    Spotlight,
}

impl Uniform for LightKind {
    fn into_uniform_value(self) -> UniformValue {
        match self {
            Self::PointLight => UniformValue::Int(0),
            Self::DirectionalLight => UniformValue::Int(1),
            Self::Spotlight => UniformValue::Int(2),
        }
    }
}

pub trait Light: Actor {
    fn kind(&self) -> LightKind;
}
