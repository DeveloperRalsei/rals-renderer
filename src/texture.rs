use std::path::Path;

use gl::types::GLuint;

use crate::{Material, Shader};

#[derive(Clone, Copy)]
pub struct Texture<Mask: Material> {
    id: GLuint,
    mask: Option<Mask>,
}

impl<M: Material> Texture<M> {
    pub fn new(path: &Path, mask: Option<M>) -> Result<Self, image::ImageError> {
        Ok(Self {
            id: create_texture(path)?,
            mask,
        })
    }

    pub(crate) fn bind(&self, unit: u32) {
        unsafe {
            gl::ActiveTexture(gl::TEXTURE0 + unit);
            gl::BindTexture(gl::TEXTURE_2D, self.id);
        }
    }
}

impl<M: Material> Material for Texture<M> {
    fn apply(&self, shader: Shader) {
        self.bind(0);
        shader.set_uniform(c"u_flags.useTex", true);
        shader.set_uniform(c"u_texture.diffuse0", 0);
        if let Some(ref mask) = self.mask {
            mask.apply(shader);
        }
    }

    fn unbind(&self) {
        // unsafe {
        //     gl::ActiveTexture(gl::TEXTURE0);
        //     gl::BindTexture(gl::TEXTURE_2D, 0);
        // }
    }
}

fn create_texture(path: &Path) -> Result<GLuint, image::ImageError> {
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
            gl::RGBA as _,
            width as i32,
            height as i32,
            0,
            gl::RGBA,
            gl::UNSIGNED_BYTE,
            img_data.as_ptr() as *const core::ffi::c_void,
        );
        gl::GenerateMipmap(gl::TEXTURE_2D);

        Ok(texture)
    }
}
