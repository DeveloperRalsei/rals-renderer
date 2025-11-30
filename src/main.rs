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

#[derive(Default)]
struct AppContext {
    speed_multiplier: f32,
}

fn main() -> anyhow::Result<()> {
    let (width, height) = RESOLUTION;
    let mut app = match Window::new_fullscreen(
        width,
        height,
        "OpenGL - My first OpenGL App",
        AppContext::default(),
    ) {
        Ok(app) => app,
        Err(err) => panic!("\x1b[31mError\x1b[0m: {err}"),
    };

    app.config(|_| unsafe {
        gl::ClearColor(0.1, 0.1, 0.1, 1.);
    });

    let buf_data: [f32; _] = [
        // Vertecies(2) | Colors(3) | UV(2) = Stride(7)
        -0.5, 0.5, /*  */ 1.0, 0.0, 0.0, /* */ 0.0, 1.0, // top left, red
        -0.5, -0.5, /* */ 0.0, 1.0, 0.0, /* */ 0.0, 0.0, // bottom left, green
        0.5, 0.5, /*   */ 0.0, 0.0, 1.0, /* */ 1.0, 1.0, // top right, blue,
        0.5, -0.5, /*  */ 1.0, 1.0, 0.0, /* */ 1.0, 0.0, // bottom right, yellow
    ];

    let indecies = [
        0, 1, 2, //
        2, 3, 1, //
    ];

    let container_texture = create_textures(&PathBuf::from("./resources/textures/container.jpg"))?;
    let awesome_face_texture =
        create_textures(&PathBuf::from("./resources/textures/awesomeface.png"))?;

    let (_, vao, _) = create_buffers(&buf_data, &indecies);

    let shader_program = Shader::new(
        &PathBuf::from(VERTEX_SHADER_PATH),
        &PathBuf::from(FRAGMENT_SHADER_PATH),
    )?;

    app.open_window(|ctx, _| unsafe {
        handle_input(ctx);

        gl::Clear(gl::COLOR_BUFFER_BIT);

        shader_program.r#use();
        let mut trans = glm::Mat4::identity();

        let time = ctx.glfw.get_time() as f32;

        trans = glm::translate(
            &trans,
            &glm::vec3(
                time.cos() * ctx.values.speed_multiplier,
                time.sin() * ctx.values.speed_multiplier,
                0.,
            ),
        );
        trans = glm::rotate(&trans, time, &glm::vec3(0., 0., 1.));
        trans = glm::scale(&trans, &glm::vec3(1.0, 1., 1.));
        shader_program.set_mat4(c"trans", trans)?;
        if ctx.values.speed_multiplier != 2. {
            ctx.values.speed_multiplier += 0.001;
        }

        gl::ActiveTexture(gl::TEXTURE0);
        gl::BindTexture(gl::TEXTURE_2D, container_texture);
        gl::ActiveTexture(gl::TEXTURE1);
        gl::BindTexture(gl::TEXTURE_2D, awesome_face_texture);

        shader_program.set_int(c"u_tex_1", 0)?;
        shader_program.set_int(c"u_tex_2", 1)?;

        gl::BindVertexArray(vao);
        gl::DrawElements(gl::TRIANGLES, indecies.len() as _, gl::UNSIGNED_INT, null());
        gl::DrawElements(gl::TRIANGLES, indecies.len() as _, gl::UNSIGNED_INT, null());
        Ok(())
    });

    Ok(())
}

fn handle_input(ctx: &mut WindowContext<AppContext>) {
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
            2,
            gl::FLOAT,
            gl::FALSE,
            (7 * size_of::<f32>()) as i32,
            std::ptr::null(),
        );
        gl::VertexAttribPointer(
            1,
            3,
            gl::FLOAT,
            gl::FALSE,
            (7 * size_of::<f32>()) as i32,
            (2 * size_of::<f32>()) as *const _,
        );
        gl::VertexAttribPointer(
            2,
            2,
            gl::FLOAT,
            gl::FALSE,
            (7 * size_of::<f32>()) as i32,
            (5 * size_of::<f32>()) as *const _,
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
