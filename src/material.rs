use crate::{DrawKind, Shader, Vec3, Vec4, vec3, vec4};

pub trait Material: 'static {
    fn apply(&self, shader: &Shader);
}

pub struct BasicMaterial {
    pub color: Vec4,
    pub diffuse: Vec3,
    pub specular: Vec3,
    pub shininess: f32,
}

impl Default for BasicMaterial {
    fn default() -> Self {
        Self {
            color: vec4(1.0, 1.0, 1.0, 1.0),
            diffuse: vec3(1.0, 1.0, 1.0),
            specular: vec3(1.0, 1.0, 1.0),
            shininess: 32.,
        }
    }
}

impl BasicMaterial {
    pub fn new(color: Vec4, diffuse: Vec3, specular: Vec3, shininess: f32) -> Self {
        Self {
            color,
            diffuse,
            specular,
            shininess,
        }
    }
    pub fn solid_color(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self {
            color: vec4(r, g, b, a),
            ..Default::default()
        }
    }
}

impl Material for BasicMaterial {
    fn apply(&self, shader: &Shader) {
        shader.set_uniform(c"u_drawKind", DrawKind::Basic);
        shader.set_uniform(c"u_material.color", self.color);
        shader.set_uniform(c"u_material.diffuse", self.diffuse);
        shader.set_uniform(c"u_material.specular", self.specular);
        shader.set_uniform(c"u_material.shininess", self.shininess);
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

pub struct BlankMaterial;
impl Material for BlankMaterial {
    fn apply(&self, _: &Shader) {}
}
