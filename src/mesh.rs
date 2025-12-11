use crate::{Draw, Geometry, Material, Node, NodeKind, Shader, Transform, Transformation, Vec3};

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

            transform: Transform::default(),
        }
    }
}

impl<G, M> Draw for Mesh<G, M>
where
    G: Geometry,
    M: Material,
{
    fn draw(&self, shader: &Shader) {
        shader.set_uniform(c"model", self.model_matrix());
        self.material.apply(shader);
        self.geometry.draw();
        // No need to unbind the material because next material will
        // overwrite the shader uniforms
    }
}

impl<G: Geometry, M: Material> Transformation for Mesh<G, M> {
    fn translate(&mut self, location: Vec3) {
        self.transform.translate(location);
    }

    fn rotate(&mut self, angle: f32, axis: Vec3) {
        self.transform.rotate(angle, axis);
    }

    fn scale(&mut self, size: Vec3) {
        self.transform.scale(size);
    }

    fn transform(&self) -> &Transform {
        &self.transform
    }
}

impl<G: Geometry, M: Material> Node for Mesh<G, M> {
    fn kind(&self) -> NodeKind {
        NodeKind::Mesh
    }
}
