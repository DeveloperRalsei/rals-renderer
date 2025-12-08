use std::path::PathBuf;

use three_rs::{
    Mesh, PerpectiveCamera, Renderer, Scene, Shape3D, SolidColor, Texture, Window, WindowContext,
    vec3,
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
        "OpenGL - My first OpenGL App",
        AppContext {
            last_x: width / 2.,
            last_y: height / 2.,
            first_mouse: true,
        },
    ) {
        Ok(app) => app,
        Err(err) => panic!("\x1b[31mError\x1b[0m: {err}"),
    };

    window.config(|window_ctx, _| unsafe {
        window_ctx
            .window
            .set_cursor_pos(width as f64 / 2., height as f64 / 2.);
        window_ctx
            .window
            .set_cursor_mode(glfw::CursorMode::Disabled);

        gl::Enable(gl::DEPTH_TEST);
        gl::Enable(gl::BLEND);
        gl::BlendFunc(gl::SRC_ALPHA, gl::ONE_MINUS_SRC_ALPHA)
    });

    let mut camera = PerpectiveCamera::new(width, height, vec3(0., 1., 4.), 0.1, 60., 10.);
    let mut renderer = Renderer::new();

    let my_texture =
        Texture::<SolidColor>::new(&PathBuf::from("./resources/textures/container.jpg"), None)?;
    let my_mesh = Mesh::new_shareable(
        Shape3D::Cube {
            width: 2.,
            height: 3.,
            depth: 4.,
        },
        my_texture,
    );

    let another_mesh = Mesh::new_shareable(
        Shape3D::Cube {
            width: 1.,
            height: 1.,
            depth: 1.,
        },
        SolidColor::Red,
    );

    let another_texture =
        Texture::<SolidColor>::new(&PathBuf::from("./resources/textures/awesomeface.png"), None)?;

    let third_mesh = Mesh::new_shareable(
        Shape3D::Sphere {
            resolution: 64,
            radius: 1.,
        },
        another_texture,
    );

    another_mesh.borrow_mut().transform.position.x += 3.5;
    another_mesh.borrow_mut().transform.position.y += 0.5;
    another_mesh.borrow_mut().transform.position.z += 0.5;

    let grid = Mesh::new_shareable(
        Shape3D::Grid3D {
            size: 5,
            spacing: 1.,
        },
        SolidColor::White,
    );

    let mut scene = Scene::new();
    scene.add_actor(my_mesh.clone()); // Copies pointer
    scene.add_actor(third_mesh.clone());
    scene.add_actor(grid);
    scene.add_actor(another_mesh);

    window.open(|ctx, v_ctx| unsafe {
        handle_input(ctx, v_ctx, &mut camera);
        let time = ctx.glfw.get_time() as f32;

        gl::Clear(gl::COLOR_BUFFER_BIT | gl::DEPTH_BUFFER_BIT);

        println!("camera pos: {}", camera.position);

        // 3d camera stuff
        // Global model matrix for every object in the scene
        // let mut model = Mat4::identity();

        // 2D camera Stuff
        // let model = glm::translate(
        //     &Mat4::identity(),
        //     &vec3(width / 2., height / 2., 0.),
        // );
        //
        // let view = Mat4::identity();
        // let proj = ortho(width, 0., height, 0., -1.0, 1.0);

        let mut my_mesh_borrowed = my_mesh.borrow_mut();
        // values also changes in the scene object
        my_mesh_borrowed.transform.direction.x = time;
        // Don't forget to drop the borrowed refcell value or in the draw method it will
        // panic
        drop(my_mesh_borrowed);

        third_mesh.borrow_mut().transform.position.x = -3. + time.sin();
        third_mesh.borrow_mut().transform.position.z = time.cos();

        // my_mesh.translate(vec3(_time.cos() * 4., 0.0, _time.sin() * 4.));
        // my_mesh.rotate(_time, vec3(0., -1., 0.));
        // shader_program.set_uniform(c"model", my_mesh.get_model_matrix());
        //
        // my_mesh.draw(shader_program);
        //
        // shader_program.set_uniform(c"model", grid.get_model_matrix());
        // grid.draw(shader_program);
        //
        // another_mesh.translate(vec3(0.5, 0.5, 0.5));
        // shader_program.set_uniform(c"model", another_mesh.get_model_matrix());
        // another_mesh.draw(shader_program);

        renderer.render(&scene, &camera);
        Ok(())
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
    use three_rs::PerpectiveCameraAction::*;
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
