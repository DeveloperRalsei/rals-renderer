use crate::{
    Actor, ActorKind, Draw, DrawKind, Geometry, Light, LightKind, Transform, Transformation, Vec3,
    normalize,
};

pub struct SpotLight<G: Geometry> {
    pub transform: Transform,
    pub cutoff: f32,
    pub outer_cutoff: f32,
    pub color: Vec3,

    geometry: G,
}

impl<G: Geometry> SpotLight<G> {
    pub fn new(cutoff: f32, outer_cutoff: f32, direction: Vec3, color: Vec3, geometry: G) -> Self {
        Self {
            transform: Transform {
                rotation: normalize(&direction),
                ..Default::default()
            },
            color,
            cutoff: cutoff.to_radians().cos(),
            outer_cutoff: outer_cutoff.to_radians().cos(),
            geometry,
        }
    }
}

impl<G: Geometry> Transformation for SpotLight<G> {
    fn transform_mut(&mut self) -> &mut Transform {
        &mut self.transform
    }

    fn transform(&self) -> &Transform {
        &self.transform
    }
}

impl<G: Geometry> Actor for SpotLight<G> {
    fn kind(&self) -> ActorKind {
        ActorKind::Light(Light::kind(self))
    }
}

impl<G: Geometry> Draw for SpotLight<G> {
    fn draw(&self, shader: &crate::Shader) {
        let draw_kind = DrawKind::Light;
        let light_kind = Light::kind(self);

        shader.set_uniform(c"u_drawKind", draw_kind);
        shader.set_uniform(c"u_light.kind", light_kind);
        shader.set_uniform(c"u_light.position", self.transform.position);
        shader.set_uniform(c"u_light.objectColor", self.color);

        let lighting_color = self.color;
        shader.set_uniform(c"u_light.ambient", lighting_color);
        shader.set_uniform(c"u_light.diffuse", lighting_color);
        shader.set_uniform(c"u_light.specular", lighting_color);

        shader.set_uniform(c"u_light.cutoff", self.cutoff);
        shader.set_uniform(c"u_light.outer_cutoff", self.outer_cutoff);
        shader.set_uniform(c"u_light.direction", self.transform.rotation);

        self.geometry.draw();
    }
}

impl<G: Geometry> Light for SpotLight<G> {
    fn kind(&self) -> LightKind {
        LightKind::Spotlight {
            direction: self.transform.rotation,
            position: self.transform.position,
            cutoff: self.cutoff,
            outer_cutoff: self.outer_cutoff,
        }
    }
}
