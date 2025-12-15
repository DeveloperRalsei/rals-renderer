use std::any::Any;

use crate::{Camera, Mat4, Shader, Vec3, vec3};

pub trait Transformation {
    fn translate(&mut self, location: Vec3);
    fn rotate(&mut self, angle: f32, axis: Vec3);
    fn scale(&mut self, size: Vec3);

    fn transform(&self) -> &Transform;

    fn model_matrix(&self) -> Mat4 {
        self.transform().model_matrix()
    }
}

pub struct Transform {
    pub position: Vec3,
    pub rotation: Vec3,
    pub size: Vec3,
}

impl Default for Transform {
    fn default() -> Self {
        Self::new(vec3(0., 0., 0.), vec3(0., 0., 0.), vec3(1., 1., 1.))
    }
}

impl Transform {
    pub fn new(position: Vec3, direction: Vec3, size: Vec3) -> Self {
        Self {
            position,
            size,
            rotation: direction,
        }
    }
}

impl Transformation for Transform {
    fn translate(&mut self, location: Vec3) {
        self.position = location;
    }

    fn scale(&mut self, size: Vec3) {
        self.size = size
    }

    fn rotate(&mut self, angle: f32, axis: Vec3) {
        self.rotation = angle * axis.normalize()
    }

    fn model_matrix(&self) -> Mat4 {
        Mat4::new_translation(&self.position)
            * Mat4::new_rotation(self.rotation)
            * Mat4::new_nonuniform_scaling(&self.size)
    }

    fn transform(&self) -> &Transform {
        self
    }
}

pub trait Draw {
    /// Has to change the "model" uniform for it's own space
    fn draw(&self, shader: &Shader);
}

pub enum DrawKind {
    Basic,
    Texture,
    Light,
}

impl DrawKind {
    pub(crate) fn into_shader_integer(self) -> i32 {
        match self {
            Self::Basic => 0,
            Self::Light => 1,
            Self::Texture => 2,
        }
    }
}

pub trait Node: Draw + Transformation + Any + 'static {}

pub struct RendererSettings {
    pub ambient_color: Vec3,
    pub use_lighting: bool,
}

impl Default for RendererSettings {
    fn default() -> Self {
        Self {
            ambient_color: vec3(1.0, 1.0, 1.0),
            use_lighting: false,
        }
    }
}

#[derive(Default)]
pub struct Renderer {
    pub settings: RendererSettings,

    shader: Shader,
}

impl Renderer {
    pub fn new_with_settings(settings: RendererSettings) -> Self {
        Self {
            settings,
            shader: Shader::default(),
        }
    }

    pub fn with_shader(shader: Shader) -> Self {
        Self {
            shader,
            ..Default::default()
        }
    }

    fn use_settings(&self) {
        self.shader
            .set_uniform(c"u_material.ambient", self.settings.ambient_color);

        self.shader
            .set_uniform(c"u_flags.useLighting", self.settings.use_lighting);
    }

    pub fn render<N: Draw, C: Camera>(&mut self, node: &N, camera: &C) {
        let view = camera.view_matrix();
        let proj = camera.proj_matrix();

        self.shader.set_uniform(c"viewPos", camera.pos());
        self.shader.set_uniform(c"view", view);
        self.shader.set_uniform(c"proj", proj);

        self.use_settings();

        node.draw(&self.shader)
    }
}
