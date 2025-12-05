use crate::{Shader, UniformBindingError, UniformValue, Vec4};

pub trait Material: Copy {
    fn apply(self, shader: Shader) -> Result<(), UniformBindingError>;
}

#[derive(Clone, Copy)]
pub struct MaterialObj {
    pub color: Vec4,
    pub another_attr: Vec4,
}

impl Default for MaterialObj {
    fn default() -> Self {
        Self {
            color: Vec4::new(1., 1., 1., 1.),
            another_attr: Vec4::new(1., 1., 1., 1.),
        }
    }
}

impl MaterialObj {
    fn solid_color(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self {
            color: Vec4::new(r, g, b, a),
            ..Default::default()
        }
    }
}

impl Material for MaterialObj {
    fn apply(self, shader: Shader) -> Result<(), UniformBindingError> {
        shader.r#use();
        shader.set_uniform(
            c"u_color",
            UniformValue::Vec4(Vec4::new(
                self.color.x, // r
                self.color.y, // g
                self.color.z, // b
                self.color.w, // a
            )),
        )?;
        Ok(())
    }
}

#[derive(Clone, Copy)]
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
    RBGA(f32, f32, f32, f32),
}

impl Material for SolidColor {
    fn apply(self, shader: Shader) -> Result<(), UniformBindingError> {
        self.into_material_obj().apply(shader)
    }
}

impl SolidColor {
    pub fn into_material_obj(self) -> MaterialObj {
        use SolidColor as S;
        match self {
            S::White => MaterialObj::solid_color(1., 1., 1., 1.),
            S::Black => MaterialObj::solid_color(0., 0., 0., 1.),
            S::Transparent => MaterialObj::solid_color(0., 0., 0., 0.),
            S::Red => MaterialObj::solid_color(1., 0., 0., 1.),
            S::Green => MaterialObj::solid_color(0., 1., 0., 1.),
            S::Blue => MaterialObj::solid_color(0., 0., 1., 1.),
            S::Orange => MaterialObj::solid_color(1., 0.5, 0., 1.),
            S::Yellow => MaterialObj::solid_color(1., 1., 0., 1.),
            S::Magenta => MaterialObj::solid_color(1., 0., 0.5, 1.),
            S::Pink => MaterialObj::solid_color(1., 0., 1., 1.),
            S::Leaf => MaterialObj::solid_color(0.5, 1., 0., 1.),
            S::LightGreen => MaterialObj::solid_color(0., 1., 0.5, 1.),
            S::Cyan => MaterialObj::solid_color(0., 1., 1., 1.),
            S::Purple => MaterialObj::solid_color(0.5, 0., 1., 1.),
            S::Sky => MaterialObj::solid_color(0., 0.5, 1., 1.),
            S::Gray => MaterialObj::solid_color(0.5, 0.5, 0.5, 1.),
            S::RBGA(r, g, b, a) => MaterialObj::solid_color(r, g, b, a),
        }
    }
}
