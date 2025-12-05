use crate::{Camera, Shader};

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
