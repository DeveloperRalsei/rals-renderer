use crate::{Shader, Vec3};

pub trait Transformation {
    fn translate(&mut self, location: Vec3);
    fn rotate(&mut self, angle: f32, axis: Vec3);
    fn scale(&mut self, size: Vec3);
    fn reset(&mut self);
}

pub enum RendererType {
    ThreeDimensional,
    TwoDimensional,
}

pub(crate) trait Renderer {
    fn update(&mut self);
    fn render(&mut self);
}

pub struct Renderer3D {
    shader: Shader,
}

pub struct Renderer2D {
    shader: Shader,
}
