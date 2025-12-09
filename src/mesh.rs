use std::{cell::RefCell, rc::Rc};

use crate::{Draw, Geometry, Mat4, Material, Node, Shader, Transform, Transformation, Vec3, vec3};

pub struct Mesh<G: Geometry, M: Material> {
    geometry: G,
    material: M,

    pub transform: Transform,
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

            transform: Transform::new(vec3(0., 0., 0.), vec3(0., 0., 0.), vec3(1., 1., 1.)),
        }
    }

    pub fn new_shareable(geometry: G, material: M) -> Rc<RefCell<Self>> {
        Rc::new(RefCell::new(Self {
            geometry,
            material,

            transform: Transform::new(vec3(0., 0., 0.), vec3(0., 0., 0.), vec3(1., 1., 1.)),
        }))
    }
}

impl<G, M> Draw for Mesh<G, M>
where
    G: Geometry,
    M: Material,
{
    fn draw(&self, shader: Shader) {
        shader.set_uniform(c"model", self.model_matrix());
        self.material.apply(shader);
        self.geometry.draw();
        // No need to unbind the material because next material will
        // overwrite the shader uniforms
    }
}

impl<G: Geometry, M: Material> Transformation for Mesh<G, M> {
    fn model_matrix(&self) -> Mat4 {
        self.transform.model_matrix()
    }

    fn translate(&mut self, location: Vec3) {
        self.transform.translate(location);
    }

    fn rotate(&mut self, angle: f32, axis: Vec3) {
        self.transform.rotate(angle, axis);
    }

    fn scale(&mut self, size: Vec3) {
        self.transform.scale(size);
    }
}

impl<G: Geometry, M: Material> Node for Mesh<G, M> {}
