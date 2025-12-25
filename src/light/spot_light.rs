use crate::{
    DrawKind, Geometry, Light, LightKind, Transform, Transformation, Vec3, format_c_str, normalize,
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

impl<G: Geometry> Light for SpotLight<G> {
    fn kind(&self) -> LightKind {
        LightKind::Spotlight {
            direction: self.transform.rotation,
            position: self.transform.position,
            cutoff: self.cutoff,
            outer_cutoff: self.outer_cutoff,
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
            &format_c_str!("u_lights[{i}].position"),
            self.transform.position,
        );
        shader.set_uniform(&format_c_str!("u_lights[{i}].objectColor"), self.color);

        let lighting_color = self.color;
        shader.set_uniform(&format_c_str!("u_lights[{i}].ambient"), lighting_color);
        shader.set_uniform(&format_c_str!("u_lights[{i}].diffuse"), lighting_color);
        shader.set_uniform(&format_c_str!("u_lights[{i}].specular"), lighting_color);

        shader.set_uniform(&format_c_str!("u_lights[{i}].cutoff"), self.cutoff);
        shader.set_uniform(
            &format_c_str!("u_lights[{i}].outer_cutoff"),
            self.outer_cutoff,
        );
        shader.set_uniform(
            &format_c_str!("u_lights[{i}].direction"),
            self.transform.rotation,
        );

        self.geometry.draw();
    }
}
