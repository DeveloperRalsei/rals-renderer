mod point_light;

pub use point_light::*;

#[derive(Clone, Copy)]
pub enum LightKind {
    PointLight,
    DirectionalLight,
    Spotlight,
}

impl LightKind {
    pub(crate) fn into_shader_integer(self) -> i32 {
        match self {
            Self::PointLight => 0,
            Self::DirectionalLight => 1,
            Self::Spotlight => 2,
        }
    }
}

pub trait Light {
    fn kind(&self) -> LightKind;
}
