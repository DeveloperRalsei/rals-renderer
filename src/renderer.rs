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
    camera: Camera,
}

pub struct Renderer2D {
    shader: Shader,
}

impl Renderer3D {
    pub fn new(camera: Camera) -> Self {
        Self::with_shader(Shader::default_3d(), camera)
    }

    pub fn with_shader(shader: Shader, camera: Camera) -> Self {
        Self { camera, shader }
    }
}

impl Renderer for Renderer3D {
    fn update(&mut self) {}
    fn render(&mut self) {}
}
impl Renderer for Renderer2D {
    fn update(&mut self) {}
    fn render(&mut self) {}
}
