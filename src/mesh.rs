use crate::{Actor, ActorKind, Draw, Geometry, Material, Shader, Transform, Transformation};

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
    fn transform(&self) -> &Transform {
        &self.transform
    }

    fn transform_mut(&mut self) -> &mut Transform {
        &mut self.transform
    }
}

impl<G: Geometry, M: Material> Actor for Mesh<G, M> {
    fn kind(&self) -> ActorKind {
        ActorKind::Mesh
    }
}
