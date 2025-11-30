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

#[derive(Default, Debug)]
struct Camera {
    pos: glm::Vec3,
    front: glm::Vec3,
    up: glm::Vec3,
    target: glm::Vec3,
    direction: glm::Vec3,
    right: glm::Vec3,
    speed: f32,
    sensitivity: f32,
    pitch: f32,
    yaw: f32,
    roll: f32,
    first_mouse: bool,
    fov: f32,
    last_x: f32,
    last_y: f32,
    zoomed: bool,
}

#[derive(Default)]
struct AppContext {
    camera: Camera,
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

    app.config(|window_ctx, v_ctx| unsafe {
        let camera = &mut v_ctx.camera;

        camera.pos = glm::vec3(0., 0., 3.);
        camera.target = glm::vec3(0., 0., 0.); // scene origin
        camera.direction = glm::normalize(&(camera.pos - camera.target));
        camera.right = glm::normalize(&glm::cross(&glm::vec3(0., 1., 0.), &camera.direction));
        camera.up = glm::vec3(0., 1., 0.);
        camera.front = glm::vec3(0., 0., -1.);
        camera.speed = 7.0;
        camera.sensitivity = 0.1;
        camera.yaw = -90.;
        camera.first_mouse = true;

        camera.fov = 80.;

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

    app.open_window(|ctx, v_ctx| unsafe {
        handle_input(ctx, v_ctx);
        let time = ctx.glfw.get_time() as f32 * 2.;

        gl::Clear(gl::COLOR_BUFFER_BIT | gl::DEPTH_BUFFER_BIT);

        // Global model matrix for every object in the scene
        let model = glm::Mat4::identity();
        let view = glm::look_at(
            &v_ctx.camera.pos,
            &(v_ctx.camera.pos + v_ctx.camera.front),
            &v_ctx.camera.up,
        );

        let proj = glm::perspective(
            width as f32 / height as f32,
            if v_ctx.camera.zoomed {
                20f32.to_radians()
            } else {
                v_ctx.camera.fov.to_radians()
            },
            0.1,
            100.0,
        );

        shader_program.set_mat4(c"model", model)?;
        shader_program.set_mat4(c"view", view)?;
        shader_program.set_mat4(c"proj", proj)?;

        gl::BindVertexArray(vao);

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
        Ok(())
    });

    Ok(())
}

// since the we don't use values contex the value type doesn't matter
fn handle_input(window_ctx: &mut WindowContext, values_ctx: &mut AppContext) {
    use glfw::{Action, Key, MouseButton, WindowEvent};
    let camera = &mut values_ctx.camera;
    let old_fov = camera.fov;

    process_mouse_inputs(camera, window_ctx);
    process_camera_inputs(camera, window_ctx);

    for (_, event) in glfw::flush_messages(&window_ctx.events_reciever) {
        match event {
            WindowEvent::Key(Key::Escape | Key::Q, _, _, _) => {
                window_ctx.window.set_should_close(true);
            }
            WindowEvent::Key(Key::F11, _, _, _) => {
                if window_ctx.metadata.is_fullscreen {
                    window_ctx.window.iconify();
                } else {
                    window_ctx.window.maximize();
                }
                window_ctx.metadata.is_fullscreen = !window_ctx.metadata.is_fullscreen;
            }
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

fn process_mouse_inputs(camera: &mut Camera, window_ctx: &WindowContext) {
    let (m_xpos, m_ypos) = window_ctx.window.get_cursor_pos();

    if camera.first_mouse {
        camera.last_x = m_xpos as f32;
        camera.last_y = m_ypos as f32;
        camera.first_mouse = false;
    }

    let xoffset = (m_xpos as f32 - camera.last_x) * camera.sensitivity;
    let yoffset = (camera.last_y - m_ypos as f32) * camera.sensitivity;

    camera.last_x = m_xpos as f32;
    camera.last_y = m_ypos as f32;

    camera.yaw += xoffset;
    camera.pitch += yoffset;

    // pitch clamp
    camera.pitch = camera.pitch.clamp(-89.0, 89.0);

    // yön vektörü güncelle
    let dir = glm::vec3(
        camera.yaw.to_radians().cos() * camera.pitch.to_radians().cos(),
        camera.pitch.to_radians().sin(),
        camera.yaw.to_radians().sin() * camera.pitch.to_radians().cos(),
    );
    camera.front = glm::normalize(&dir);
}

/// THIS IS DISGUSTING
fn process_camera_inputs(camera: &mut Camera, window_ctx: &WindowContext) {
    use glfw::{Action, Key};
    let window = &window_ctx.window;

    let cam_speed = camera.speed * window_ctx.delta;
    if let Action::Press = window.get_key(Key::W) {
        camera.pos += cam_speed * camera.front;
    } else if let Action::Press = window.get_key(Key::S) {
        camera.pos -= cam_speed * camera.front;
    } else if let Action::Press = window.get_key(Key::A) {
        camera.pos -= glm::normalize(&glm::cross(&camera.front, &camera.up)) * cam_speed;
    } else if let Action::Press = window.get_key(Key::D) {
        camera.pos += glm::normalize(&glm::cross(&camera.front, &camera.up)) * cam_speed;
    } else if let Action::Press = window.get_key(Key::Space) {
        camera.pos.y += cam_speed;
    } else if let Action::Press = window.get_key(Key::LeftShift) {
        camera.pos.y -= cam_speed;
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
