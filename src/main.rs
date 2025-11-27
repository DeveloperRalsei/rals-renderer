mod app;
use std::ptr::{null, null_mut};

use app::{Window, WindowContext};
use gl::types::*;

const VERTEXT_SHADER_SOURCE: &str = include_str!("./shaders/default.vert");
const FRAGMENT_SHADER_SOURCE: &str = include_str!("./shaders/default.frag");

macro_rules! log_error_and_exit {
    ( $msg: expr ) => {
        panic!("\x1b[31mError\x1b[0m: {}", $msg)
    };
}

fn main() {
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

    let (vertex_shader, fragment_shader) =
        match compile_shaders(VERTEXT_SHADER_SOURCE, FRAGMENT_SHADER_SOURCE) {
            Ok(shaders) => shaders,
            Err(err) => log_error_and_exit!(err),
        };

    let program = match create_program(vertex_shader, fragment_shader) {
        Ok(p) => p,
        Err(err) => log_error_and_exit!(err),
    };

    app.open_window(|ctx| {
        handle_input(ctx);
        draw(program, vao, &ctx.glfw);
    });
}

fn draw(program: GLuint, vao: GLuint, glfw: &glfw::Glfw) {
    unsafe {
        gl::Clear(gl::COLOR_BUFFER_BIT);

        gl::UseProgram(program);
        gl::BindVertexArray(vao);

        let time = glfw.get_time();
        let u_color = time.sin() as f32;
        let u_color_location = gl::GetUniformLocation(program, c"u_color".as_ptr());
        if u_color_location < 0 {
            panic!(
                "{} is not found in given program",
                stringify!(u_color_location)
            )
        }
        gl::Uniform3f(u_color_location, u_color, u_color, u_color);

        gl::DrawElements(gl::TRIANGLES, 6, gl::UNSIGNED_INT, null());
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

#[derive(Debug)]
struct ShaderCompilationError(String);
impl std::error::Error for ShaderCompilationError {}
impl std::fmt::Display for ShaderCompilationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

fn compile_shaders(
    vertex_src: &str,
    fragment_src: &str,
) -> Result<(GLuint, GLuint), ShaderCompilationError> {
    use std::ffi::CString;
    unsafe {
        // CString -> NUL-terminated
        let vertex_c = CString::new(vertex_src).unwrap();
        let fragment_c = CString::new(fragment_src).unwrap();

        let vertex_shader = gl::CreateShader(gl::VERTEX_SHADER);
        let fragment_shader = gl::CreateShader(gl::FRAGMENT_SHADER);

        let v_ptr = vertex_c.as_ptr();
        gl::ShaderSource(vertex_shader, 1, &v_ptr, null());

        let f_ptr = fragment_c.as_ptr();
        gl::ShaderSource(fragment_shader, 1, &f_ptr, null());

        gl::CompileShader(vertex_shader);
        check_shader(vertex_shader, "vertex")?;

        gl::CompileShader(fragment_shader);
        check_shader(fragment_shader, "fragment")?;

        Ok((vertex_shader, fragment_shader))
    }
}

fn check_shader(shader: GLuint, name: &str) -> Result<(), ShaderCompilationError> {
    let mut success = 0i32;
    unsafe { gl::GetShaderiv(shader, gl::COMPILE_STATUS, &mut success) };

    if success == 0 {
        let mut log = vec![0i8; 512];
        unsafe {
            gl::GetShaderInfoLog(shader, 512, null_mut(), log.as_mut_ptr());
        }

        let msg = log.iter().map(|c| *c as u8 as char).collect::<String>();

        return Err(ShaderCompilationError(format!(
            "{} shader error:\n{}",
            name, msg
        )));
    }

    Ok(())
}

#[derive(Debug)]
struct ProgramLinkError(String);
impl std::error::Error for ProgramLinkError {}
impl std::fmt::Display for ProgramLinkError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
fn create_program(
    vertex_shader: GLuint,
    fragment_shader: GLuint,
) -> Result<GLuint, ProgramLinkError> {
    unsafe {
        let program = gl::CreateProgram();
        gl::AttachShader(program, vertex_shader);
        gl::AttachShader(program, fragment_shader);
        gl::LinkProgram(program);

        let mut success = 0;
        gl::GetProgramiv(program, gl::LINK_STATUS, &mut success);
        if success == 0 {
            let mut log = [0_i8; 512];
            gl::GetProgramInfoLog(program, 512, null_mut(), log.as_mut_ptr());
            let log_str = log
                .into_iter()
                .map(|ch| ch as u8 as char)
                .collect::<String>();
            return Err(ProgramLinkError(format!(
                "program linking failed: {log_str}",
            )));
        }
        Ok(program)
    }
}
