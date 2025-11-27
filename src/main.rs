mod app;
use std::{path::PathBuf, ptr::null};

use app::{Window, WindowContext};
use gl::types::*;

use crate::app::Shader;

macro_rules! log_error_and_exit {
    ( $msg: expr ) => {
        panic!("\x1b[31mError\x1b[0m: {}", $msg)
    };
}

const VERTEX_SHADER_PATH: &str = "./shaders/default.vert";
const FRAGMENT_SHADER_PATH: &str = "./shaders/default.frag";

fn main() -> anyhow::Result<()> {
    let mut app = match Window::new_fullscreen(1366, 768, "OpenGL - My first OpenGL App") {
        Ok(app) => app,
        Err(err) => log_error_and_exit!(err),
    };

    let buf_data: [f32; _] = [
        // vertecies                   // Colors
        // corners
        -1.0, 1.0, /* left top     */ 1.0, 0.0, 0.0, /* red */
        -1.0, -1.0, /* left bottom */ 0.0, 1.0, 0.0, /* green */
        1.0, -1.0, /* right bottom */ 0.0, 0.0, 1.0, /* blue */
        1.0, 1.0, /* right top     */ 1.0, 1.0, 0.0, /* yellow */
    ];

    let indecies = [
        0, 1, 2, /* first triangle */
        2, 3, 0, /* second triangle */
    ];

    let (_, vao, _) = create_buffers(&buf_data, &indecies);

    let shader_program = Shader::new(
        &PathBuf::from(VERTEX_SHADER_PATH),
        &PathBuf::from(FRAGMENT_SHADER_PATH),
    )?;

    app.open_window(|ctx| {
        handle_input(ctx);
        if let Err(err) = draw(shader_program, vao, &ctx.glfw) {
            panic!("{err}")
        };
    });

    Ok(())
}

fn draw(program: Shader, vao: GLuint, glfw: &glfw::Glfw) -> anyhow::Result<()> {
    unsafe {
        gl::Clear(gl::COLOR_BUFFER_BIT);

        program.r#use();
        gl::BindVertexArray(vao);

        let time = glfw.get_time() as f32;
        let u_color = time.sin();
        program.set_float(c"u_color", u_color)?;

        gl::DrawElements(gl::TRIANGLES, 6, gl::UNSIGNED_INT, null());
        Ok(())
    }
}

fn handle_input(ctx: &mut WindowContext) {
    use glfw::{Key, WindowEvent};
    for (_, event) in glfw::flush_messages(&ctx.events_reciever) {
        println!("{event:?}");
        if let WindowEvent::Key(Key::Escape | Key::Q, _, _, _) = event {
            ctx.window.set_should_close(true)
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
            data.as_ptr() as *const _,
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
            (5 * size_of::<f32>()) as i32,
            std::ptr::null(),
        );
        gl::VertexAttribPointer(
            1,
            3,
            gl::FLOAT,
            gl::FALSE,
            (5 * size_of::<f32>()) as i32,
            (2 * size_of::<f32>()) as *const _,
        );
        gl::EnableVertexAttribArray(0);
        gl::EnableVertexAttribArray(1);

        (vbo, vao, ebo)
    }
}
