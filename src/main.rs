use std::{
    path::{Path, PathBuf},
    ptr::null,
};

use gl::types::*;
use nalgebra_glm as glm;
use opengl_app::{Shader, Window, WindowContext};

const VERTEX_SHADER_PATH: &str = "./resources/shaders/default.vert";
const FRAGMENT_SHADER_PATH: &str = "./resources/shaders/default.frag";

const RESOLUTION: (u32, u32) = (1366, 768);
const POV: f32 = 45.0;

fn main() -> anyhow::Result<()> {
    let (width, height) = RESOLUTION;
    let mut app = match Window::new_fullscreen(width, height, "OpenGL - My first OpenGL App", 0) {
        Ok(app) => app,
        Err(err) => panic!("\x1b[31mError\x1b[0m: {err}"),
    };

    app.config(|_| unsafe {
        gl::ClearColor(0.1, 0.1, 0.1, 1.);
        gl::Enable(gl::DEPTH_TEST);
    });

    let cube_positions = [
        glm::vec3(0.0, 0.0, 0.0),
        glm::vec3(2.0, 5.0, -15.0),
        glm::vec3(-1.5, -2.2, -2.5),
        glm::vec3(-3.8, -2.0, -12.3),
        glm::vec3(2.4, -0.4, -3.5),
        glm::vec3(-1.7, 3.0, -7.5),
        glm::vec3(1.3, -2.0, -2.5),
        glm::vec3(1.5, 2.0, -2.5),
        glm::vec3(1.5, 0.2, -1.5),
        glm::vec3(-1.3, 1.0, -1.5),
    ];

    // WARN: Got this from ai (Im lazy to write all myself)
    let buf_data: [f32; _] = [
        // Vertecies(3) + UV(2) = Stride(5)
        // front (z = +0.5)
        -0.5, -0.5, 0.5, 0.0, 0.0, //
        0.5, -0.5, 0.5, 1.0, 0.0, //
        0.5, 0.5, 0.5, 1.0, 1.0, //
        -0.5, 0.5, 0.5, 0.0, 1.0, //
        //
        // back (z = -0.5)
        0.5, -0.5, -0.5, 0.0, 0.0, //
        -0.5, -0.5, -0.5, 1.0, 0.0, //
        -0.5, 0.5, -0.5, 1.0, 1.0, //
        0.5, 0.5, -0.5, 0.0, 1.0, //
        // left (x = -0.5)
        -0.5, -0.5, -0.5, 0.0, 0.0, //
        -0.5, -0.5, 0.5, 1.0, 0.0, //
        -0.5, 0.5, 0.5, 1.0, 1.0, //
        -0.5, 0.5, -0.5, 0.0, 1.0, //
        //
        // right (x = +0.5)
        0.5, -0.5, 0.5, 0.0, 0.0, //
        0.5, -0.5, -0.5, 1.0, 0.0, //
        0.5, 0.5, -0.5, 1.0, 1.0, //
        0.5, 0.5, 0.5, 0.0, 1.0, //
        //
        // top (y = +0.5)
        -0.5, 0.5, 0.5, 0.0, 0.0, //
        0.5, 0.5, 0.5, 1.0, 0.0, //
        0.5, 0.5, -0.5, 1.0, 1.0, //
        -0.5, 0.5, -0.5, 0.0, 1.0, //
        //
        // bottom (y = -0.5)
        -0.5, -0.5, -0.5, 0.0, 0.0, //
        0.5, -0.5, -0.5, 1.0, 0.0, //
        0.5, -0.5, 0.5, 1.0, 1.0, //
        -0.5, -0.5, 0.5, 0.0, 1.0, //
    ];

    let indices = [
        0, 1, 2, /* */ 2, 3, 0, // front
        4, 5, 6, /* */ 6, 7, 4, // back
        8, 9, 10, /* */ 10, 11, 8, // left
        12, 13, 14, /* */ 14, 15, 12, // right
        16, 17, 18, /* */ 18, 19, 16, // top
        20, 21, 22, /* */ 22, 23, 20, // bottom
    ];

    let container_texture = create_textures(&PathBuf::from("./resources/textures/container.jpg"))?;

    let (_, vao, _) = create_buffers(&buf_data, &indices);

    let shader_program = Shader::new(
        &PathBuf::from(VERTEX_SHADER_PATH),
        &PathBuf::from(FRAGMENT_SHADER_PATH),
    )?;
    shader_program.r#use();
    unsafe {
        gl::ActiveTexture(gl::TEXTURE0);
        gl::BindTexture(gl::TEXTURE_2D, container_texture);
    }

    app.open_window(|ctx, _, _| unsafe {
        handle_input(ctx);
        let time = ctx.glfw.get_time() as f32;

        gl::Clear(gl::COLOR_BUFFER_BIT | gl::DEPTH_BUFFER_BIT);

        let mut model = glm::Mat4::identity();
        let view = glm::translate(&glm::Mat4::identity(), &glm::vec3(0., 0., -3.));
        let proj = glm::perspective(width as f32 / height as f32, POV.to_radians(), 0.1, 100.);

        model = glm::rotate(&model, time, &glm::vec3(1., 1., 1.));

        shader_program.set_mat4(c"model", model)?;
        shader_program.set_mat4(c"view", view)?;
        shader_program.set_mat4(c"proj", proj)?;

        gl::BindVertexArray(vao);

        for (i, cube_pos) in cube_positions.iter().enumerate() {
            let mut model = glm::Mat4::identity();
            model = glm::translate(&model, cube_pos);
            let angle = 20_f32 * i as f32;
            model = glm::rotate(&model, angle.to_radians(), &glm::vec3(1.0, 0.3, 0.5));
            model = glm::rotate(&model, time, &glm::vec3(1., 1., 1.));
            shader_program.set_mat4(c"model", model)?;
            gl::DrawElements(gl::TRIANGLES, indices.len() as _, gl::UNSIGNED_INT, null());
        }
        Ok(())
    });

    Ok(())
}

// since the we don't use values contex the value type doesn't matter
fn handle_input(ctx: &mut WindowContext) {
    use glfw::{Key, WindowEvent};
    for (_, event) in glfw::flush_messages(&ctx.events_reciever) {
        println!("{event:?}");
        match event {
            WindowEvent::Key(Key::Escape | Key::Q, _, _, _) => {
                ctx.window.set_should_close(true);
            }
            _ => {
                if ctx.metadata.is_fullscreen {
                    ctx.window.iconify();
                } else {
                    ctx.window.maximize();
                }
                ctx.metadata.is_fullscreen = !ctx.metadata.is_fullscreen;
            }
        }
    }
}

fn create_buffers(data: &[f32], indecies_data: &[u32]) -> (GLuint, GLuint, GLuint) {
    unsafe {
        let mut vbo: GLuint = 0;
        let mut vao: GLuint = 0;
        let mut ebo: GLuint = 0;

        gl::GenVertexArrays(1, &mut vao);
        gl::GenBuffers(1, &mut vbo);
        gl::GenBuffers(1, &mut ebo);

        gl::BindVertexArray(vao);

        gl::BindBuffer(gl::ARRAY_BUFFER, vbo);
        gl::BufferData(
            gl::ARRAY_BUFFER,
            size_of_val(data) as _,
            data.as_ptr() as _,
            gl::STATIC_DRAW,
        );

        gl::BindBuffer(gl::ELEMENT_ARRAY_BUFFER, ebo);
        gl::BufferData(
            gl::ELEMENT_ARRAY_BUFFER,
            size_of_val(indecies_data) as _,
            indecies_data.as_ptr() as *const _,
            gl::STATIC_DRAW,
        );

        gl::VertexAttribPointer(
            0,
            3,
            gl::FLOAT,
            gl::FALSE,
            (5 * size_of::<f32>()) as i32,
            std::ptr::null(),
        );
        gl::VertexAttribPointer(
            1,
            2,
            gl::FLOAT,
            gl::FALSE,
            (5 * size_of::<f32>()) as i32,
            (3 * size_of::<f32>()) as *const _,
        );
        gl::EnableVertexAttribArray(0);
        gl::EnableVertexAttribArray(1);
        gl::EnableVertexAttribArray(2);

        gl::BindBuffer(gl::ARRAY_BUFFER, 0);

        (vbo, vao, ebo)
    }
}

fn create_textures(path: &Path) -> Result<GLuint, image::ImageError> {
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
            gl::RGB as _,
            width as i32,
            height as i32,
            0,
            gl::RGBA,
            gl::UNSIGNED_BYTE,
            img_data.as_ptr() as _,
        );
        gl::GenerateMipmap(gl::TEXTURE_2D);

        Ok(texture)
    }
}
