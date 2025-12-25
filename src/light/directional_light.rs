use crate::{DrawKind, Light, LightKind, Transform, Transformation, Vec3, format_c_str};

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

impl Transformation for DirectionalLight {
    fn transform_mut(&mut self) -> &mut Transform {
        &mut self.transform
    }

    fn transform(&self) -> &Transform {
        &self.transform
    }
}

impl Light for DirectionalLight {
    fn kind(&self) -> LightKind {
        LightKind::DirectionalLight {
            direction: self.transform.rotation,
        }
    }

    fn illuminate(&self, shader: &crate::Shader, light_idx: usize) {
        let draw_kind = DrawKind::Light;
        let light_kind = Light::kind(self);
        let i = light_idx;

        shader.set_uniform(c"u_drawKind", draw_kind);
        shader.set_uniform(c"u_light_object_color_idx", light_idx as i32);
        shader.set_uniform(&format_c_str!("u_lights[{i}].kind"), light_kind);
        shader.set_uniform(
            &format_c_str!("u_lights[{i}].direction"),
            self.transform.rotation,
        );

        let light = self.color;
        shader.set_uniform(&format_c_str!("u_lights[{i}].ambient"), light);
        shader.set_uniform(&format_c_str!("u_lights[{i}].diffuse"), light);
        shader.set_uniform(&format_c_str!("u_lights[{i}].specular"), light);
    }
}
