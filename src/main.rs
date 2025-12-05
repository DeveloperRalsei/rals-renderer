use std::path::{Path, PathBuf};

use gl::types::*;
use nalgebra_glm::{self as glm, Vec4};
use opengl_renderer_engine::{
    Camera, Material, MaterialObj, Mesh, Shader, Shape2D, Shape3D, SolidColor, Window,
    WindowContext,
};

const VERTEX_SHADER_PATH: &str = "./resources/shaders/default.vert";
const FRAGMENT_SHADER_PATH: &str = "./resources/shaders/default.frag";
const RESOLUTION: (f32, f32) = (1366., 768.);

struct AppContext {
    camera: Camera,
    last_x: f32,
    last_y: f32,
    first_mouse: bool,
}

type MainResult = Result<(), Box<dyn std::error::Error>>;
fn main() -> MainResult {
    let (width, height) = RESOLUTION;
    let mut app = match Window::new_fullscreen(
        width as u32,
        height as u32,
        "OpenGL - My first OpenGL App",
        AppContext {
            camera: Camera::new(glm::vec3(0., 0., 3.), 0.1, 50., 10.),
            last_x: width / 2.,
            last_y: height / 2.,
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

        gl::Enable(gl::DEPTH_TEST);
    });

    let container_texture = create_textures(&PathBuf::from("./resources/textures/container2.png"))?;

    let (grid_vao, grid_ver_count) = grid_vao(30, 1.);

    let shader_program = Shader::new(
        &PathBuf::from(VERTEX_SHADER_PATH),
        &PathBuf::from(FRAGMENT_SHADER_PATH),
    )?;

    shader_program.r#use();
    unsafe {
        gl::ActiveTexture(gl::TEXTURE0);
        gl::BindTexture(gl::TEXTURE_2D, container_texture);
    }

    let my_material = SolidColor::Transparent;

    let my_mesh = Mesh::new(Shape2D::Quad { width, height }, my_material);

    app.open_window(|ctx, v_ctx| unsafe {
        handle_input(ctx, v_ctx);
        let _time = ctx.glfw.get_time() as f32;

        gl::Clear(gl::COLOR_BUFFER_BIT | gl::DEPTH_BUFFER_BIT);

        // 3d camera stuff
        // Global model matrix for every object in the scene
        // let mut model = glm::Mat4::identity();
        // let view = v_ctx.camera.get_view_matrix();
        // let proj = v_ctx
        //     .camera
        //     .get_proj_matrix(width as _, height as _, 0.1, 100.);

        let model = glm::translate(
            &glm::Mat4::identity(),
            &glm::vec3(width / 2., height / 2., 0.),
        );

        let view = glm::Mat4::identity();
        let proj = glm::ortho(width, 0., height, 0., -1.0, 1.0);

        // model = glm::rotate(&model, _time, &glm::vec3(0., 0., -1.));

        shader_program.set_mat4(c"model", model)?;
        shader_program.set_mat4(c"view", view)?;
        shader_program.set_mat4(c"proj", proj)?;

        my_material.apply(shader_program)?;
        my_mesh.draw();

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
    use opengl_renderer_engine::CameraAction::*;
    if let Action::Press = window.get_key(Key::W) {
        camera.process_action(Forward, delta);
    }
    if let Action::Press = window.get_key(Key::S) {
        camera.process_action(Backward, delta);
    }
    if let Action::Press = window.get_key(Key::A) {
        camera.process_action(Left, delta);
    }
    if let Action::Press = window.get_key(Key::D) {
        camera.process_action(Right, delta);
    }
    if let Action::Press = window.get_key(Key::Space) {
        camera.process_action(Up, delta);
    }
    if let Action::Press = window.get_key(Key::LeftShift) {
        camera.process_action(Down, delta);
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
    let mut vertices = Vec::new();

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
            (vertices.len() * size_of::<f32>()) as _,
            vertices.as_ptr() as _,
            gl::STATIC_DRAW,
        );

        gl::EnableVertexAttribArray(0);
        gl::VertexAttribPointer(
            0,
            3,
            gl::FLOAT,
            gl::FALSE,
            (3 * size_of::<f32>()) as _,
            std::ptr::null(),
        );

        gl::BindVertexArray(0);

        (vao, vertex_count)
    }
}
