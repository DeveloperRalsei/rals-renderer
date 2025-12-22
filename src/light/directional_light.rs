use crate::{Actor, ActorKind, Draw, DrawKind, Light, LightKind, Transform, Transformation, Vec3};

pub struct DirectionalLight {
    pub color: Vec3,
    pub transform: Transform,
}

impl DirectionalLight {
    pub fn new(color: Vec3, direction: Vec3) -> Self {
        Self {
            color,
            transform: Transform {
                rotation: direction,

                // It's always on (0, 0, 0) position and does not need to scale
                ..Default::default()
            },
        }
    }
}

impl Actor for DirectionalLight {
    fn kind(&self) -> ActorKind {
        ActorKind::Light(Light::kind(self))
    }
}

impl Transformation for DirectionalLight {
    fn transform_mut(&mut self) -> &mut Transform {
        &mut self.transform
    }

    fn transform(&self) -> &Transform {
        &self.transform
    }
}

impl Draw for DirectionalLight {
    fn draw(&self, shader: &crate::Shader) {
        let draw_kind = DrawKind::Light;
        let light_kind = Light::kind(self);

        shader.set_uniform(c"u_drawKind", draw_kind);
        shader.set_uniform(c"u_light.kind", light_kind);
        shader.set_uniform(c"u_light.direction", self.transform.rotation);

        let light = self.color;
        shader.set_uniform(c"u_light.ambient", light);
        shader.set_uniform(c"u_light.diffuse", light);
        shader.set_uniform(c"u_light.specular", light);
    }
}

impl Light for DirectionalLight {
    fn kind(&self) -> LightKind {
        LightKind::DirectionalLight {
            direction: self.transform.rotation,
        }
    }
}
