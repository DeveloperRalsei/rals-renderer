use std::{
    path::{Path, PathBuf},
    ptr::null,
};

use gl::types::*;
use nalgebra_glm as glm;
use opengl_app::{Camera, Shader, Window, WindowContext};

const VERTEX_SHADER_PATH: &str = "./resources/shaders/default.vert";
const FRAGMENT_SHADER_PATH: &str = "./resources/shaders/default.frag";
const RESOLUTION: (u32, u32) = (1366, 768);

struct AppContext {
    camera: Camera,
    last_x: f32,
    last_y: f32,
    first_mouse: bool,
}

fn main() -> anyhow::Result<()> {
    let (width, height) = RESOLUTION;
    let mut app = match Window::new_fullscreen(
        width,
        height,
        "OpenGL - My first OpenGL App",
        AppContext {
            camera: Camera::new(glm::vec3(0., 0., 3.), 0.1, 50., 5.),
            last_x: width as f32 / 2.,
            last_y: height as f32 / 2.,
            first_mouse: true,
        },
    ) {
        Ok(app) => app,
        Err(err) => panic!("\x1b[31mError\x1b[0m: {err}"),
    };

    app.config(|window_ctx, _| unsafe {
        window_ctx
            .window
            .set_cursor_pos(width as f64 / 2., height as f64 / 2.);
        window_ctx
            .window
            .set_cursor_mode(glfw::CursorMode::Disabled);

        gl::ClearColor(0.1, 0.1, 0.1, 1.);
        gl::Enable(gl::DEPTH_TEST);
    });

    let cube_positions = [
        glm::vec3(0.0, 0.0, 0.0),
        glm::vec3(2.0, 5.0, -5.0),
        glm::vec3(-1.5, -2.2, -2.5),
        glm::vec3(-3.8, -2.0, -2.3),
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
        0, 1, 2, /*    */ 2, 3, 0, // front
        4, 5, 6, /*    */ 6, 7, 4, // back
        8, 9, 10, /*   */ 10, 11, 8, // left
        12, 13, 14, /* */ 14, 15, 12, // right
        16, 17, 18, /* */ 18, 19, 16, // top
        20, 21, 22, /* */ 22, 23, 20, // bottom
    ];

    let container_texture = create_textures(&PathBuf::from("./resources/textures/container.jpg"))?;

    let (_, vao, _) = create_buffers(&buf_data, &indices);
    let (grid_vao, grid_ver_count) = grid_vao(10, 1.);

    let shader_program = Shader::new(
        &PathBuf::from(VERTEX_SHADER_PATH),
        &PathBuf::from(FRAGMENT_SHADER_PATH),
    )?;
    shader_program.r#use();
    unsafe {
        gl::ActiveTexture(gl::TEXTURE0);
        gl::BindTexture(gl::TEXTURE_2D, container_texture);
    }

    app.open_window(|ctx, v_ctx| unsafe {
        handle_input(ctx, v_ctx);
        let time = ctx.glfw.get_time() as f32 * 2.;

        gl::Clear(gl::COLOR_BUFFER_BIT | gl::DEPTH_BUFFER_BIT);
        gl::BindVertexArray(vao);

        // Global model matrix for every object in the scene
        let model = glm::Mat4::identity();
        let view = v_ctx.camera.get_view_matrix();
        let proj = glm::perspective(
            width as f32 / height as f32,
            if v_ctx.camera.zoomed {
                20f32.to_radians()
            } else {
                v_ctx.camera.fov.to_radians()
            },
            0.1,
            100.,
        );

        shader_program.set_mat4(c"model", model)?;
        shader_program.set_mat4(c"view", view)?;
        shader_program.set_mat4(c"proj", proj)?;

        for (i, cube_pos) in cube_positions.iter().enumerate() {
            // A model matrix for a single cube
            // Not for every item in the scene
            let mut model = glm::Mat4::identity();
            model = glm::translate(&model, cube_pos);
            let angle = 20_f32 * i as f32;
            model = glm::rotate(&model, angle.to_radians(), &glm::vec3(1.0, 0.3, 0.5));
            model = glm::rotate(&model, time, &glm::vec3(1., 1., 1.));
            shader_program.set_mat4(c"model", model)?;
            gl::DrawElements(gl::TRIANGLES, indices.len() as _, gl::UNSIGNED_INT, null());
        }
        gl::BindVertexArray(grid_vao);
        shader_program.set_mat4(c"model", glm::Mat4::identity())?;
        gl::DrawArrays(gl::LINES, 0, grid_ver_count);
        Ok(())
    });

    Ok(())
}

// since the we don't use values contex the value type doesn't matter
fn handle_input(window_ctx: &mut WindowContext, values_ctx: &mut AppContext) {
    use glfw::{Action, Key, MouseButton, WindowEvent};

    process_camera_keyboard_inputs(values_ctx, window_ctx);
    process_camera_mouse_inputs(window_ctx.window.get_cursor_pos(), values_ctx);

    let camera = &mut values_ctx.camera;

    for (_, event) in glfw::flush_messages(&window_ctx.events_reciever) {
        match event {
            WindowEvent::Key(Key::Escape | Key::Q, _, _, _) => {
                window_ctx.window.set_should_close(true);
            }
            WindowEvent::Key(Key::R, _, _, _) => camera.position = glm::vec3(0., 0., 0.),
            WindowEvent::MouseButton(MouseButton::Button2, action, _) => {
                if let Action::Press = action {
                    camera.zoomed = true
                } else if let Action::Release = action {
                    camera.zoomed = false
                }
            }
            WindowEvent::Size(width, heigth) => unsafe { gl::Viewport(0, 0, width, heigth) },
            _ => {}
        }
    }
}
fn process_camera_keyboard_inputs(values_ctx: &mut AppContext, window_ctx: &mut WindowContext) {
    let window = &window_ctx.window;
    let delta = window_ctx.delta;
    let camera = &mut values_ctx.camera;

    use glfw::{Action, Key};
    use opengl_app::CameraMovementDirection::*;
    if let Action::Press = window.get_key(Key::W) {
        camera.process_keyboard(Forward, delta);
    }
    if let Action::Press = window.get_key(Key::S) {
        camera.process_keyboard(Backward, delta);
    }
    if let Action::Press = window.get_key(Key::A) {
        camera.process_keyboard(Left, delta);
    }
    if let Action::Press = window.get_key(Key::D) {
        camera.process_keyboard(Right, delta);
    }
    if let Action::Press = window.get_key(Key::Space) {
        camera.process_keyboard(Up, delta);
    }
    if let Action::Press = window.get_key(Key::LeftShift) {
        camera.process_keyboard(Down, delta);
    }
}

fn process_camera_mouse_inputs((xpos, ypos): (f64, f64), values_ctx: &mut AppContext) {
    let camera = &mut values_ctx.camera;
    let (xpos, ypos) = (xpos as f32, ypos as f32);

    if values_ctx.first_mouse {
        values_ctx.last_x = xpos;
        values_ctx.last_y = ypos;
        values_ctx.first_mouse = false
    }

    let xoffset = xpos - values_ctx.last_x;
    let yoffset = values_ctx.last_y - ypos;

    values_ctx.last_x = xpos;
    values_ctx.last_y = ypos;

    camera.process_mouse_movement(xoffset, yoffset);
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

fn grid_vao(size: i32, spacing: f32) -> (GLuint, i32) {
    let mut vertices: Vec<f32> = Vec::new();

    for i in -size..=size {
        let x = i as f32 * spacing;
        let z = i as f32 * spacing;

        // yatay çizgi
        vertices.extend_from_slice(&[-size as f32 * spacing, 0.0, z]);
        vertices.extend_from_slice(&[size as f32 * spacing, 0.0, z]);

        // dikey çizgi
        vertices.extend_from_slice(&[x, 0.0, -size as f32 * spacing]);
        vertices.extend_from_slice(&[x, 0.0, size as f32 * spacing]);
    }

    let vertex_count = (vertices.len() / 3) as i32;

    unsafe {
        let mut vao: GLuint = 0;
        let mut vbo: GLuint = 0;

        gl::CreateVertexArrays(1, &mut vao);
        gl::CreateBuffers(1, &mut vbo);

        gl::BindVertexArray(vao);

        gl::BindBuffer(gl::ARRAY_BUFFER, vbo);
        gl::BufferData(
            gl::ARRAY_BUFFER,
            (vertices.len() * std::mem::size_of::<f32>()) as _,
            vertices.as_ptr() as _,
            gl::STATIC_DRAW,
        );

        gl::EnableVertexAttribArray(0);
        gl::VertexAttribPointer(
            0,
            3,
            gl::FLOAT,
            gl::FALSE,
            (3 * std::mem::size_of::<f32>()) as _,
            std::ptr::null(),
        );

        gl::BindVertexArray(0);

        (vao, vertex_count)
    }
}
