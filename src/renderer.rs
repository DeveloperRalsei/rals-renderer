use std::any::Any;

use crate::{Camera, LightKind, Mat4, Shader, Uniform, UniformValue, Vec3, vec3};

pub trait Transformation {
    fn translate(&mut self, location: Vec3) {
        self.transform_mut().translate(location);
    }
    fn rotate(&mut self, angle: f32, axis: Vec3) {
        self.transform_mut().rotate(angle, axis);
    }
    fn scale(&mut self, size: Vec3) {
        self.transform_mut().scale(size);
    }

    fn model_matrix(&self) -> Mat4 {
        self.transform().model_matrix()
    }

    fn transform_mut(&mut self) -> &mut Transform;
    fn transform(&self) -> &Transform;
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

    fn transform_mut(&mut self) -> &mut Transform {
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

impl Uniform for DrawKind {
    fn into_uniform_value(self) -> crate::UniformValue {
        match self {
            Self::Basic => UniformValue::Int(0),
            Self::Texture => UniformValue::Int(1),
            Self::Light => UniformValue::Int(2),
        }
    }
}

pub enum ActorKind {
    Light(LightKind),
    Mesh,
}

pub trait Actor: Draw + Transformation + Any + 'static {
    fn kind(&self) -> ActorKind;
}

pub struct RendererSettings {
    pub ambient_color: Vec3,
    pub use_lighting: bool,
}

pub trait Renderer {
    fn render<A: Draw, C: Camera>(&self, drawable_item: &A, camera: &C);
    fn config(&self);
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
pub struct Renderer3D {
    pub settings: RendererSettings,

    shader: Shader,
}

impl Renderer3D {
    pub fn with_settings(settings: RendererSettings) -> Self {
        Self {
            settings,
            shader: Shader::default(),
        }
    }

    pub fn with_shader(shader: Shader) -> Self {
        Self {
            shader,
            settings: RendererSettings::default(),
        }
    }
}

impl Renderer for Renderer3D {
    fn render<N: Draw, C: Camera>(&self, node: &N, camera: &C) {
        let view = camera.view_matrix();
        let proj = camera.proj_matrix();

        self.shader.set_uniform(c"u_viewPos", camera.pos());
        self.shader.set_uniform(c"view", view);
        self.shader.set_uniform(c"proj", proj);

        self.config();

        node.draw(&self.shader)
    }

    fn config(&self) {
        self.shader
            .set_uniform(c"u_material.ambient", self.settings.ambient_color);

        self.shader
            .set_uniform(c"u_flags.useLighting", self.settings.use_lighting);
    }
}
