use crate::{
    DrawBuffer, DrawKind, DrawType, Geometry, Light, LightKind, Transform, Transformation, Vec3,
    format_c_str,
};

#[derive(Default, Clone, Copy)]
pub enum FallOff {
    #[default]
    None,
    Linear,
    Quadratic,
    HardCutOff,
}

pub struct PointLight {
    pub intensity: f32,
    pub color: Vec3,
    pub transform: Transform,
    pub falloff: FallOff,

    draw_buf: DrawBuffer,
    draw_ty: DrawType,
}

impl PointLight {
    pub fn new<G: Geometry>(intensity: f32, color: Vec3, geometry: G, falloff: FallOff) -> Self {
        Self {
            intensity,
            color,
            falloff,
            transform: Transform::default(),

            draw_buf: geometry.draw_buffer(),
            draw_ty: geometry.draw_type(),
        }
    }
}

impl Transformation for PointLight {
    fn transform(&self) -> &Transform {
        &self.transform
    }

    fn transform_mut(&mut self) -> &mut Transform {
        &mut self.transform
    }
}

impl Light for PointLight {
    fn kind(&self) -> LightKind {
        LightKind::PointLight {
            intensity: self.intensity,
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

        let lighting_color = self.color * self.intensity;
        shader.set_uniform(&format_c_str!("u_lights[{i}].ambient"), lighting_color);
        shader.set_uniform(&format_c_str!("u_lights[{i}].diffuse"), lighting_color);
        shader.set_uniform(&format_c_str!("u_lights[{i}].specular"), lighting_color);

        shader.set_uniform(&format_c_str!("u_lights[{i}].intensity"), self.intensity);
        shader.set_uniform(&format_c_str!("u_lights[{i}].falloff"), self.falloff as i32);

        self.draw_buf.draw(self.draw_ty);
    }
}
