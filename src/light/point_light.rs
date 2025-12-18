use crate::{Actor, Draw, DrawKind, Geometry, Light, LightKind, Transform, Transformation, Vec3};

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

    fn transform_mut(&mut self) -> &mut Transform {
        &mut self.transform
    }
}

impl<G: Geometry> Draw for PointLight<G> {
    fn draw(&self, shader: &crate::Shader) {
        let node_kind = DrawKind::Light;
        let light_kind = self.kind();

        shader.set_uniform(c"u_drawKind", node_kind);
        shader.set_uniform(c"u_light.kind", light_kind);
        shader.set_uniform(c"u_light.position", self.transform.position);

        shader.set_uniform(c"u_light.objectColor", self.color);

        let ligthing_color = self.color.xyz() * self.intensity;
        shader.set_uniform(c"u_light.ambient", ligthing_color);
        shader.set_uniform(c"u_light.diffuse", ligthing_color);
        shader.set_uniform(c"u_light.specular", ligthing_color);

        // shader.set_uniform(c"u_light.constant", 1.0);
        // shader.set_uniform(c"u_light.linear", 0.045);
        // shader.set_uniform(c"u_light.quadratic", 0.0075);

        self.geometry.draw()
    }
}

impl<G: Geometry> Actor for PointLight<G> {}
impl<G: Geometry> Light for PointLight<G> {
    fn kind(&self) -> LightKind {
        LightKind::PointLight
    }
}
