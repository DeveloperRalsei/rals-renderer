use crate::{
    Draw, Geometry, LightKind, MaterialDrawKind, Node, NodeKind, Transform, Transformation, Vec3,
};

pub struct PointLight<G: Geometry> {
    pub intensity: f32,
    pub color: Vec3,
    pub transform: Transform,

    geometry: G,
}

impl<G: Geometry> PointLight<G> {
    pub fn new(intensity: f32, color: Vec3, geometry: G) -> Self {
        Self {
            intensity,
            color,
            geometry,
            transform: Transform::default(),
        }
    }
}

impl<G: Geometry> Transformation for PointLight<G> {
    fn transform(&self) -> &Transform {
        &self.transform
    }

    fn translate(&mut self, location: nalgebra_glm::Vec3) {
        self.transform.translate(location);
    }

    fn rotate(&mut self, angle: f32, axis: nalgebra_glm::Vec3) {
        self.transform.rotate(angle, axis);
    }

    fn scale(&mut self, size: nalgebra_glm::Vec3) {
        self.transform.scale(size);
    }
}

impl<G: Geometry> Draw for PointLight<G> {
    fn draw(&self, shader: &crate::Shader) {
        let node_kind = MaterialDrawKind::Light.into_shader_integer();
        let light_kind = LightKind::PointLight;
        shader.set_uniform(c"u_materialDrawKind", node_kind);
        shader.set_uniform(c"u_light.color", self.color);
        shader.set_uniform(c"u_light.kind", light_kind.into_shader_integer());
        shader.set_uniform(c"u_light.position", self.transform.position);

        self.geometry.draw()
    }
}

impl<G: Geometry> Node for PointLight<G> {
    fn kind(&self) -> NodeKind {
        NodeKind::Light
    }
}
