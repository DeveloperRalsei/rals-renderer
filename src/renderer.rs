use crate::{Camera, Mat4, Shader, Vec3};

pub trait Transformation {
    fn translate(&mut self, location: Vec3);
    fn rotate(&mut self, angle: f32, axis: Vec3);
    fn scale(&mut self, size: Vec3);
    fn model_matrix(&self) -> Mat4;
}

pub struct Transform {
    pub position: Vec3,
    pub rotation: Vec3,
    pub size: Vec3,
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
        self.position += location;
    }

    fn scale(&mut self, size: Vec3) {
        self.size = size
    }

    fn rotate(&mut self, angle: f32, axis: Vec3) {
        self.rotation += axis.normalize() * angle
    }

    fn model_matrix(&self) -> Mat4 {
        Mat4::new_translation(&self.position)
            * Mat4::new_rotation(self.rotation)
            * Mat4::new_nonuniform_scaling(&self.size)
    }
}

pub trait Draw {
    /// Has to change the "model" uniform for it's own space
    fn draw(&self, shader: Shader);
}
pub trait Node: Draw + Transformation {}

#[derive(Default)]
pub struct Renderer {
    shader: Shader,
}

impl Renderer {
    pub fn new() -> Self {
        Self::with_shader(Shader::default())
    }

    pub fn with_shader(shader: Shader) -> Self {
        Self { shader }
    }

    pub fn render<N: Draw, C: Camera>(&mut self, actor: &N, camera: &C) {
        let view = camera.view_matrix();
        let proj = camera.proj_matrix();

        self.shader.set_uniform(c"view", view);
        self.shader.set_uniform(c"proj", proj);

        actor.draw(self.shader);
    }
}
