use crate::{
    Actor, ActorKind, Draw, DrawKind, Geometry, Light, LightKind, Transform, Transformation, Vec3,
};

#[derive(Default, Clone, Copy)]
pub enum FallOff {
    #[default]
    None,
    Linear,
    Quadratic,
    HardCutOff,
}

pub struct PointLight<G: Geometry> {
    pub intensity: f32,
    pub color: Vec3,
    pub transform: Transform,
    pub falloff: FallOff,

    geometry: G,
}

impl<G: Geometry> PointLight<G> {
    pub fn new(intensity: f32, color: Vec3, geometry: G, falloff: FallOff) -> Self {
        Self {
            intensity,
            color,
            geometry,
            falloff,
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
        let light_kind = Light::kind(self);

        shader.set_uniform(c"u_drawKind", node_kind);
        shader.set_uniform(c"u_light.kind", light_kind);
        shader.set_uniform(c"u_light.position", self.transform.position);

        shader.set_uniform(c"u_light.objectColor", self.color);

        let ligthing_color = self.color.xyz() * self.intensity;
        shader.set_uniform(c"u_light.ambient", ligthing_color);
        shader.set_uniform(c"u_light.diffuse", ligthing_color);
        shader.set_uniform(c"u_light.specular", ligthing_color);

        shader.set_uniform(c"u_light.intensity", self.intensity);
        shader.set_uniform(c"u_light.falloff", self.falloff as i32);

        self.geometry.draw()
    }
}

impl<G: Geometry> Actor for PointLight<G> {
    fn kind(&self) -> ActorKind {
        ActorKind::Light(Light::kind(self))
    }
}

impl<G: Geometry> Light for PointLight<G> {
    fn kind(&self) -> LightKind {
        LightKind::PointLight {
            intensity: self.intensity,
        }
    }
}
