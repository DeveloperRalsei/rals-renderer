use crate::{Draw, DrawKind, Geometry, Light, LightKind, Node, Transform, Transformation, Vec4};

pub struct PointLight<G: Geometry> {
    pub intensity: f32,
    pub color: Vec4,
    pub transform: Transform,

    geometry: G,
}

impl<G: Geometry> PointLight<G> {
    pub fn new(intensity: f32, color: Vec4, geometry: G) -> Self {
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
        let node_kind = DrawKind::Light.into_shader_integer();
        let light_kind = self.kind();

        shader.set_uniform(c"u_drawKind", node_kind);
        shader.set_uniform(c"u_light.kind", light_kind.into_shader_integer());
        shader.set_uniform(c"u_light.position", self.transform.position);

        shader.set_uniform(c"u_light.objectColor", self.color);

        let ligthing_color = self.color.xyz() * self.intensity;
        shader.set_uniform(c"u_light.ambient", ligthing_color);
        shader.set_uniform(c"u_light.diffuse", ligthing_color);
        shader.set_uniform(c"u_light.specular", ligthing_color);

        self.geometry.draw()
    }
}

impl<G: Geometry> Node for PointLight<G> {}
impl<G: Geometry> Light for PointLight<G> {
    fn kind(&self) -> LightKind {
        LightKind::PointLight
    }
}
