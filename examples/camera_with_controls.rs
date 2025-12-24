use ralsy::{
    BasicMaterial, Mesh, OrthographicCamera, PerpectiveCamera, Renderer, Renderer3D,
    RendererSettings, Shape2D, Shape3D, SolidColor, Window, WindowContext, vec3, vec4,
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

    let settings = RendererSettings {
        use_lighting: false,
        ..Default::default()
    };

    let mut renderer = Renderer3D::with_settings(settings);

    let mut camera = PerpectiveCamera::new(width / height, vec3(0., 1., 4.), 60.);
    let gui_camera = OrthographicCamera::new(width, height, vec3(0.0, 0.0, 1.0));

    let mut crosshair = Mesh::new(Shape2D::Crosshair { size: 10. }, SolidColor::White);
    crosshair.transform.position = vec3(width / 2., height / 2., 1.0);

    let grid = Mesh::new(
        Shape3D::Grid3D {
            size: 10,
            spacing: 1.,
        },
        BasicMaterial {
            color: vec4(1.0, 1.0, 1.0, 1.0),
            diffuse: vec3(1.0, 1.0, 1.0),
            specular: vec3(0., 0., 0.),
            shininess: 1.,
        },
    );

    window.open(|ctx, v_ctx| {
        handle_input(ctx, v_ctx, &mut camera, &mut renderer.settings);

        renderer.render(&grid, &camera);
        renderer.render(&crosshair, &gui_camera);
    });

    Ok(())
}

fn handle_input(
    window_ctx: &mut WindowContext,
    values_ctx: &mut AppContext,
    camera: &mut PerpectiveCamera,
    renderer_settings: &mut RendererSettings,
) {
    use glfw::{Action, Key, WindowEvent};

    process_camera_keyboard_inputs(window_ctx, camera);
    process_camera_mouse_inputs(window_ctx.window.get_cursor_pos(), values_ctx, camera);

    for (_, event) in glfw::flush_messages(&window_ctx.events_reciever) {
        match event {
            WindowEvent::Key(Key::Escape | Key::Q, _, _, _) => {
                window_ctx.window.set_should_close(true);
            }
            WindowEvent::Key(Key::T, _, Action::Press, _) => {
                let use_lighting = renderer_settings.use_lighting;
                renderer_settings.use_lighting = !use_lighting;
            }
            WindowEvent::Key(Key::R, _, _, _) => camera.position = vec3(0., 0., 0.),
            WindowEvent::Size(width, heigth) => unsafe { gl::Viewport(0, 0, width, heigth) },
            _ => {}
        }
    }
}
fn process_camera_keyboard_inputs(window_ctx: &mut WindowContext, camera: &mut PerpectiveCamera) {
    let window = &window_ctx.window;
    let delta = window_ctx.delta;
    let movement_speed = 10.;

    use glfw::{Action, Key};
    use ralsy::PerpectiveCameraAction::*;
    if let Action::Press = window.get_key(Key::W) {
        camera.process_action(Forward, delta, movement_speed);
    }
    if let Action::Press = window.get_key(Key::S) {
        camera.process_action(Backward, delta, movement_speed);
    }
    if let Action::Press = window.get_key(Key::A) {
        camera.process_action(Left, delta, movement_speed);
    }
    if let Action::Press = window.get_key(Key::D) {
        camera.process_action(Right, delta, movement_speed);
    }
    if let Action::Press = window.get_key(Key::Space) {
        camera.process_action(Up, delta, movement_speed);
    }
    if let Action::Press = window.get_key(Key::LeftShift) {
        camera.process_action(Down, delta, movement_speed);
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

    camera.process_mouse_movement(xoffset, yoffset, 0.1);
}
