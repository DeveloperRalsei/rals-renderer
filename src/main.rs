use std::path::PathBuf;

use ralsy::{
    Mesh, PerpectiveCamera, PointLight, Renderer, Scene, Shape3D, SolidColor, Texture, Window,
    WindowContext, vec3,
};

const RESOLUTION: (f32, f32) = (1366., 768.);

struct AppContext {
    last_x: f32,
    last_y: f32,
    first_mouse: bool,
}

type MainResult = Result<(), Box<dyn std::error::Error>>;
fn main() -> MainResult {
    let (width, height) = RESOLUTION;
    let mut window = match Window::new_fullscreen(
        width as u32,
        height as u32,
        "My awesome 3D Game",
        AppContext {
            last_x: width / 2.,
            last_y: height / 2.,
            first_mouse: true,
        },
    ) {
        Ok(app) => app,
        Err(err) => panic!("\x1b[31mError\x1b[0m: {err}"),
    };

    window.config(|window_ctx, _| {
        window_ctx
            .window
            .set_cursor_pos(width as f64 / 2., height as f64 / 2.);
        window_ctx
            .window
            .set_cursor_mode(glfw::CursorMode::Disabled);
    });

    let mut camera = PerpectiveCamera::new(width, height, vec3(0., 1., 4.), 0.1, 60., 10.);
    let mut renderer = Renderer::new();

    let my_texture =
        Texture::<SolidColor>::new(&PathBuf::from("./resources/textures/container.jpg"), None)?;

    let mut grid = Mesh::new(
        Shape3D::Grid3D {
            size: 30,
            spacing: 1.,
        },
        SolidColor::White,
    );

    let mut yellow_light = PointLight::new(
        1.0,
        vec3(1., 1., 0.),
        Shape3D::Cube {
            width: 1.,
            height: 1.,
            depth: 1.,
        },
    );
    let mut sphere = Mesh::new(
        Shape3D::Sphere {
            resolution: 64,
            radius: 1.0,
        },
        my_texture,
    );
    let mut cube = Mesh::new(
        Shape3D::Cube {
            width: 3.,
            height: 3.,
            depth: 3.,
        },
        SolidColor::White,
    );

    let mut scene = Scene::new();

    scene.add_actor(&mut grid);

    let yellow_light_handle = scene.add_actor(&mut yellow_light);
    let sphere_handle = scene.add_actor(&mut sphere);
    let cube_handle = scene.add_actor(&mut cube);

    scene
        .get_actor(sphere_handle)
        .translate(vec3(0.5, 0.5, 4.5));
    scene
        .get_actor(yellow_light_handle)
        .translate(vec3(0.5, 3.5, 0.5));
    scene
        .get_actor(cube_handle)
        .translate(vec3(-0.5, 0.5, -4.5));

    window.open(|ctx, v_ctx| {
        handle_input(ctx, v_ctx, &mut camera);
        let time = ctx.glfw.get_time() as f32;
        let light = scene.get_actor(yellow_light_handle);

        light.translate(vec3(
            time.sin() * 11.,
            light.transform().position.y,
            time.cos() * 11.,
        ));
        light.rotate(time, vec3(1., 1., 1.));

        renderer.render(&scene, &camera);
    });

    Ok(())
}

fn handle_input(
    window_ctx: &mut WindowContext,
    values_ctx: &mut AppContext,
    camera: &mut PerpectiveCamera,
) {
    use glfw::{Action, Key, MouseButton, WindowEvent};

    process_camera_keyboard_inputs(window_ctx, camera);
    process_camera_mouse_inputs(window_ctx.window.get_cursor_pos(), values_ctx, camera);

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
fn process_camera_keyboard_inputs(window_ctx: &mut WindowContext, camera: &mut PerpectiveCamera) {
    let window = &window_ctx.window;
    let delta = window_ctx.delta;

    use glfw::{Action, Key};
    use ralsy::PerpectiveCameraAction::*;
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
    if let Action::Press = window.get_key(Key::LeftControl) {
        camera.process_action(SpeedUp, delta);
    }
}

fn process_camera_mouse_inputs(
    (xpos, ypos): (f64, f64),
    values_ctx: &mut AppContext,
    camera: &mut PerpectiveCamera,
) {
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
