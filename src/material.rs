use crate::{Shader, Vec4};

pub trait Material: 'static {
    fn apply(&self, shader: &Shader);
}

pub enum MaterialDrawKind {
    Basic,
    Texture,
    Light,
}

impl MaterialDrawKind {
    pub(crate) fn into_shader_integer(self) -> i32 {
        match self {
            Self::Basic => 0,
            Self::Light => 1,
            Self::Texture => 2,
        }
    }
}

pub struct BasicMaterial {
    pub color: Vec4,
}

impl BasicMaterial {
    pub fn new() -> Self {
        Self {
            color: Vec4::new(1., 1., 1., 1.),
        }
    }
    pub fn solid_color(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self {
            color: Vec4::new(r, g, b, a),
        }
    }
}

impl Material for BasicMaterial {
    fn apply(&self, shader: &Shader) {
        shader.set_uniform(
            c"u_materialDrawKind",
            MaterialDrawKind::Basic.into_shader_integer(),
        );
        shader.set_uniform(c"u_material.color", self.color);
    }
}

pub enum SolidColor {
    Red,
    Orange,
    Yellow,
    Green,
    LightGreen,
    Leaf,
    Cyan,
    Blue,
    Sky,
    Purple,
    Magenta,
    Pink,
    White,
    Gray,
    Black,
    Transparent,
    /// Example: `SolidColor::RGBA(1.0, 0.0, 0.0, 1.0)` -> Color Red
    RGBA(f32, f32, f32, f32),
}

impl Material for SolidColor {
    fn apply(&self, shader: &Shader) {
        self.material_obj().apply(shader)
    }
}

impl SolidColor {
    pub fn material_obj(&self) -> BasicMaterial {
        use SolidColor as S;
        match self {
            S::White => BasicMaterial::solid_color(1., 1., 1., 1.),
            S::Black => BasicMaterial::solid_color(0., 0., 0., 1.),
            S::Transparent => BasicMaterial::solid_color(0., 0., 0., 0.),
            S::Red => BasicMaterial::solid_color(1., 0., 0., 1.),
            S::Green => BasicMaterial::solid_color(0., 1., 0., 1.),
            S::Blue => BasicMaterial::solid_color(0., 0., 1., 1.),
            S::Orange => BasicMaterial::solid_color(1., 0.5, 0., 1.),
            S::Yellow => BasicMaterial::solid_color(1., 1., 0., 1.),
            S::Magenta => BasicMaterial::solid_color(1., 0., 0.5, 1.),
            S::Pink => BasicMaterial::solid_color(1., 0., 1., 1.),
            S::Leaf => BasicMaterial::solid_color(0.5, 1., 0., 1.),
            S::LightGreen => BasicMaterial::solid_color(0., 1., 0.5, 1.),
            S::Cyan => BasicMaterial::solid_color(0., 1., 1., 1.),
            S::Purple => BasicMaterial::solid_color(0.5, 0., 1., 1.),
            S::Sky => BasicMaterial::solid_color(0., 0.5, 1., 1.),
            S::Gray => BasicMaterial::solid_color(0.5, 0.5, 0.5, 1.),
            S::RGBA(r, g, b, a) => BasicMaterial::solid_color(*r, *g, *b, *a),
        }
    }
}
