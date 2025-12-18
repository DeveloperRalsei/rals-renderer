use glfw::MouseButton;
use ralsy::{
    BasicMaterial, DirectionalLight, Mesh, OrthographicCamera, PerpectiveCamera, PointLight,
    Renderer, Renderer3D, RendererSettings, Scene, Shape2D, Shape3D, SolidColor, Texture,
    Transformation, Window, WindowContext, vec3, vec4,
};

const RESOLUTION: (f32, f32) = (1366., 768.);

struct AppContext {
    last_x: f32,
    last_y: f32,
    first_mouse: bool,
    renderer: Option<Renderer3D>,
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
            renderer: None,
        },
    ) {
        Ok(app) => app,
        Err(err) => panic!("\x1b[31mError\x1b[0m: {err}"),
    };

    window.config(|window_ctx, values_ctx| {
        window_ctx
            .window
            .set_cursor_pos(width as f64 / 2., height as f64 / 2.);
        window_ctx
            .window
            .set_cursor_mode(glfw::CursorMode::Disabled);

        let settings = RendererSettings {
            ambient_color: vec3(0.3, 0.3, 0.3),
            use_lighting: true,
        };
        let renderer = Renderer3D::with_settings(settings);
        values_ctx.renderer = Some(renderer);
    });

    let mut camera = PerpectiveCamera::new(width, height, vec3(0., 1., 4.), 0.1, 60., 25.);
    let gui_camera = OrthographicCamera::new(width, height, vec3(0.0, 0.0, 1.0));

    let mut crosshair = Mesh::new(Shape2D::Crosshair { size: 10. }, SolidColor::White);

    crosshair.transform.position = vec3(width / 2., height / 2., 1.0);

    let mut my_texture = Texture::new("./resources/textures/container2.png")?;
    my_texture.add_specular("./resources/textures/container2_specular.png")?;

    let grid = Mesh::new(
        Shape3D::Grid3D {
            size: 100,
            spacing: 1.,
        },
        BasicMaterial {
            color: vec4(1.0, 1.0, 1.0, 1.0),
            diffuse: vec3(1.0, 1.0, 1.0),
            specular: vec3(0., 0., 0.),
            shininess: 1.,
        },
    );

    let light = PointLight::new(
        1.0,
        vec3(1.0, 1.0, 1.0),
        Shape3D::Cube {
            width: 1.0,
            height: 1.0,
            depth: 1.0,
        },
    );

    let dir_light = DirectionalLight::new(vec3(1.0, 1.0, 1.0), vec3(0.0, -1.0, 0.0));

    let sphere = Mesh::new(
        Shape3D::Sphere {
            resolution: 64,
            radius: 1.0,
        },
        SolidColor::LightGreen,
    );

    let cube = Mesh::new(
        Shape3D::Cube {
            width: 1.,
            height: 1.,
            depth: 1.,
        },
        SolidColor::Gray,
    );

    let container = Mesh::new(
        Shape3D::Cube {
            width: 2.,
            height: 2.,
            depth: 2.,
        },
        my_texture,
    );

    let mut scene = Scene::default();

    scene.add_actor(grid);
    scene.add_actor(dir_light);

    let light_handle = scene.add_actor(light);
    let sphere_handle = scene.add_actor(sphere);
    let cube_handle = scene.add_actor(cube);
    let container_handle = scene.add_actor(container);

    let mut gui_scene = Scene::default();
    gui_scene.add_actor(crosshair);

    scene
        .get_actor_mut(&sphere_handle)
        .unwrap()
        .translate(vec3(0.5, 0.5, 4.5));
    scene
        .get_actor_mut(&light_handle)
        .unwrap()
        .translate(vec3(0.5, 3.5, 0.5));
    scene
        .get_actor_mut(&cube_handle)
        .unwrap()
        .translate(vec3(-0.5, 0.5, -4.5));
    scene
        .get_actor_mut(&container_handle)
        .unwrap()
        .transform
        .position
        .y += 1.5;

    window.open(|ctx, v_ctx| {
        handle_input(ctx, v_ctx, &mut camera);
        let time = ctx.glfw.get_time() as f32;
        let light = scene.get_actor_mut(&light_handle).unwrap();

        light.color = vec3(time.sin(), 0.5, time.cos());

        light.transform.rotation.x = time.cos();
        light.transform.rotation.z = time.sin();

        light.translate(vec3(time.sin() * 8., 5.0, time.cos() * 8.));

        let cube = scene.get_actor_mut(&cube_handle).unwrap();
        cube.transform.position.y = time.sin() * 10.;

        v_ctx.renderer.as_mut().unwrap().render(&scene, &camera);
        v_ctx
            .renderer
            .as_mut()
            .unwrap()
            .render(&gui_scene, &gui_camera);
    });

    Ok(())
}

fn handle_input(
    window_ctx: &mut WindowContext,
    values_ctx: &mut AppContext,
    camera: &mut PerpectiveCamera,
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
                let use_lighting = values_ctx.renderer.as_ref().unwrap().settings.use_lighting;
                values_ctx.renderer.as_mut().unwrap().settings.use_lighting = !use_lighting;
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
