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

// WARN: Don't forget to fuck ai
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

pub enum NodeKind {
    Mesh,
    Light,
}

pub trait Node: Draw + Transformation {
    fn kind(&self) -> NodeKind;
}

pub struct Renderer {
    shader: Shader,
}

impl Default for Renderer {
    fn default() -> Self {
        Self::with_shader(Shader::default())
    }
}

impl Renderer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_shader(shader: Shader) -> Self {
        Self { shader }
    }

    pub fn render<N: Draw, C: Camera>(&mut self, node: &N, camera: &C) {
        let view = camera.view_matrix();
        let proj = camera.proj_matrix();

        self.shader.set_uniform(c"viewPos", camera.pos());
        self.shader.set_uniform(c"view", view);
        self.shader.set_uniform(c"proj", proj);

        node.draw(&self.shader)
    }
}
