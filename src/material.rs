use crate::{Shader, Vec4};

pub trait Material: Copy {
    fn apply(&self, shader: Shader);
    fn unbind(&self, shader: Shader);
}

#[derive(Clone, Copy)]
pub struct BasicMaterial {
    pub color: Vec4,
}

impl Default for BasicMaterial {
    fn default() -> Self {
        Self {
            color: Vec4::new(1., 1., 1., 1.),
        }
    }
}

impl BasicMaterial {
    fn solid_color(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self {
            color: Vec4::new(r, g, b, a),
            ..Default::default()
        }
    }
}

impl Material for BasicMaterial {
    fn apply(&self, shader: Shader) {
        shader.r#use();
        shader.set_uniform(c"u_flags.useTex", false);
        shader.set_uniform(
            c"u_material.color",
            Vec4::new(
                self.color.x, // r
                self.color.y, // g
                self.color.z, // b
                self.color.w, // a
            ),
        );
    }

    fn unbind(&self, shader: Shader) {
        shader.r#use();
        shader.set_uniform(c"u_flags.useTex", false);
        shader.set_uniform(c"u_material.color", Self::default().color);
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
    fn apply(&self, shader: Shader) {
        self.into_material_obj().apply(shader)
    }

    fn unbind(&self, shader: Shader) {
        self.into_material_obj().unbind(shader);
    }
}

impl SolidColor {
    pub fn into_material_obj(self) -> BasicMaterial {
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
            S::RBGA(r, g, b, a) => BasicMaterial::solid_color(r, g, b, a),
        }
    }
}
