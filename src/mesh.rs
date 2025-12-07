use crate::{
    Geometry, Mat4, Material, Shader, Transformation, Vec3, rotate, scale, translate, vec3,
};

#[derive(Clone, Copy)]
pub struct Mesh<G: Geometry, M: Material> {
    geometry: G,
    material: M,

    model_space: Mat4,

    pub position: Vec3,
    pub rotation: Vec3,
    pub size: Vec3,
}

impl<G, M> Mesh<G, M>
where
    G: Geometry,
    M: Material,
{
    pub fn new(geometry: G, material: M) -> Self {
        Self {
            geometry,
            material,
            model_space: Mat4::identity(),
            position: vec3(0., 0., 0.),
            size: vec3(0., 0., 0.),
            rotation: vec3(0., 0., 0.),
        }
    }

    pub fn get_model_matrix(&self) -> Mat4 {
        self.model_space
    }

    /// Does undenfined behavior if uses before setting shader uniforms in material
    pub fn draw(&mut self, shader: Shader) {
        self.material.apply(shader);
        self.geometry.draw();
        self.material.unbind(shader);
        self.reset();
    }
}

impl<G, M> Transformation for Mesh<G, M>
where
    G: Geometry,
    M: Material,
{
    fn translate(&mut self, location: Vec3) {
        self.model_space = translate(&self.model_space, &location);
        self.position = location
    }

    fn rotate(&mut self, angle: f32, axis: Vec3) {
        self.model_space = rotate(&self.model_space, angle, &axis);
    }

    fn scale(&mut self, size: Vec3) {
        self.model_space = scale(&self.model_space, &size);
    }

    fn reset(&mut self) {
        self.model_space = Mat4::identity()
    }
}
