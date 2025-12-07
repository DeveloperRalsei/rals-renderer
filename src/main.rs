use std::path::PathBuf;

use three_rs::{
    Camera3D, Mesh, Shader, Shape3D, SolidColor, Texture, Transformation, Window, WindowContext,
    vec3,
};

const VERTEX_SHADER_SRC: &str = include_str!("../resources/shaders/default.vert");
const FRAGMENT_SHADER_SRC: &str = include_str!("../resources/shaders/default.frag");
const RESOLUTION: (f32, f32) = (1366., 768.);

struct AppContext {
    camera: Camera3D,
    last_x: f32,
    last_y: f32,
    first_mouse: bool,
}

type MainResult = Result<(), Box<dyn std::error::Error>>;
fn main() -> MainResult {
    let (width, height) = RESOLUTION;
    let mut app = match Window::new(
        width as u32,
        height as u32,
        "OpenGL - My first OpenGL App",
        AppContext {
            camera: Camera3D::new(vec3(0., 0., 3.), 0.1, 50., 10.),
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

    let shader_program = Shader::create(VERTEX_SHADER_SRC, FRAGMENT_SHADER_SRC)?;

    shader_program.r#use();

    let my_texture =
        Texture::<SolidColor>::new(&PathBuf::from("./resources/textures/awesomeface.png"), None)?;
    let mut my_mesh = Mesh::new(
        Shape3D::Cube {
            width: 2.,
            height: 2.,
            depth: 2.,
        },
        my_texture,
    );

    let mut grid = Mesh::new(
        Shape3D::Grid3D {
            size: 10,
            spacing: 1.,
        },
        SolidColor::Red,
    );

    app.open_window(|ctx, v_ctx| unsafe {
        handle_input(ctx, v_ctx);
        let _time = ctx.glfw.get_time() as f32;

        gl::Clear(gl::COLOR_BUFFER_BIT | gl::DEPTH_BUFFER_BIT);

        // 3d camera stuff
        // Global model matrix for every object in the scene
        // let mut model = Mat4::identity();
        let view = v_ctx.camera.get_view_matrix();
        let proj = v_ctx
            .camera
            .get_proj_matrix(width as _, height as _, 0.1, 100.);

        // 2D camera Stuff
        // let model = glm::translate(
        //     &Mat4::identity(),
        //     &vec3(width / 2., height / 2., 0.),
        // );
        //
        // let view = Mat4::identity();
        // let proj = ortho(width, 0., height, 0., -1.0, 1.0);

        shader_program.set_uniform(c"view", view);
        shader_program.set_uniform(c"proj", proj);

        my_mesh.rotate(_time, vec3(1., 0., 0.));
        shader_program.set_uniform(c"model", my_mesh.get_model_matrix());

        my_mesh.draw(shader_program);

        shader_program.set_uniform(c"model", grid.get_model_matrix());
        grid.draw(shader_program);

        Ok(())
    });

    Ok(())
}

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
            WindowEvent::Key(Key::R, _, _, _) => camera.position = vec3(0., 0., 0.),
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
    use three_rs::CameraAction::*;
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
