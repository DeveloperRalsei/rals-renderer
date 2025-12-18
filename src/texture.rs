use std::path::Path;

use gl::types::{GLenum, GLuint};

use crate::{DrawKind, Material, Shader};

pub struct Texture {
    diffuse_id: GLuint,
    specular_id: Option<GLuint>,
}

impl Texture {
    pub fn new<P: AsRef<Path>>(diffuse_path: P) -> Result<Self, image::ImageError> {
        let diffuse_texture = create_texture(&diffuse_path, gl::RGBA)?;
        Ok(Self {
            diffuse_id: diffuse_texture,
            specular_id: None,
        })
    }

    pub fn add_specular<P: AsRef<Path>>(
        &mut self,
        specular_path: P,
    ) -> Result<(), image::ImageError> {
        let specular_texture = create_texture(&specular_path, gl::RGBA)?;
        self.specular_id = Some(specular_texture);

        Ok(())
    }

    pub(crate) fn bind(&self) {
        unsafe {
            gl::ActiveTexture(gl::TEXTURE0);
            gl::BindTexture(gl::TEXTURE_2D, self.diffuse_id);

            if let Some(spec_id) = self.specular_id {
                gl::ActiveTexture(gl::TEXTURE1);
                gl::BindTexture(gl::TEXTURE_2D, spec_id);
            }
        }
    }
}

impl Material for Texture {
    fn apply(&self, shader: &Shader) {
        shader.set_uniform(c"u_drawKind", DrawKind::Texture);
        shader.set_uniform(c"u_texture.diffuse", 0);

        if self.specular_id.is_some() {
            shader.set_uniform(c"u_texture.specular", 1);
            shader.set_uniform(c"u_texture.useSpecular", true);
        }

        self.bind();
    }
}

fn create_texture<P: AsRef<Path>>(
    path: &P,
    channel_type: GLenum,
) -> Result<GLuint, image::ImageError> {
    use image::GenericImageView;
    let img = image::open(path)?.flipv();
    // as pixels
    let (width, height) = img.dimensions();
    let img_data = img.into_rgba8().into_raw();

    unsafe {
        let mut texture: GLuint = 0;

        gl::GenTextures(1, &mut texture);
        gl::BindTexture(gl::TEXTURE_2D, texture);
        gl::TexImage2D(
            gl::TEXTURE_2D,
            0,
            channel_type as i32,
            width as i32,
            height as i32,
            0,
            channel_type,
            gl::UNSIGNED_BYTE,
            img_data.as_ptr() as *const core::ffi::c_void,
        );
        gl::GenerateMipmap(gl::TEXTURE_2D);

        Ok(texture)
    }
}
