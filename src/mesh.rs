use crate::{
    Actor, ActorKind, Draw, Geometry, GeometryObj, Material, Shader, Transform, Transformation,
};

pub struct Mesh<M: Material> {
    geometry_obj: GeometryObj,
    material: M,

    pub transform: Transform,
}

impl<M> Mesh<M>
where
    M: Material,
{
    pub fn new<G: Geometry>(geometry: G, material: M) -> Self {
        Self {
            geometry_obj: geometry.into_geometry_object(),
            material,

            transform: Transform::default(),
        }
    }

    pub fn update_geometry<G: Geometry>(&mut self, geometry: G) {
        self.geometry_obj = geometry.into_geometry_object();
    }
}

impl<M> Draw for Mesh<M>
where
    M: Material,
{
    fn draw(&self, shader: &Shader) {
        shader.set_uniform(c"model", self.model_matrix());
        self.material.apply(shader);
        self.geometry_obj.draw();
        // No need to unbind the material because next material will
        // overwrite the shader uniforms
    }
}

impl<M: Material> Transformation for Mesh<M> {
    fn transform(&self) -> &Transform {
        &self.transform
    }

    fn transform_mut(&mut self) -> &mut Transform {
        &mut self.transform
    }
}

impl<M: Material> Actor for Mesh<M> {
    fn kind(&self) -> ActorKind {
        ActorKind::Mesh
    }
}
