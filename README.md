# Ralsy

A simple 3D/2D OpenGL renderer built-in rust. It supports meshes, lights, scenes,
perspective / orthographic cameras, 2D and 3D presets shapes and materials, textures
and more.

## Usage Example

```rust
use std::path::PathBuf;

use ralsy::{
    Mesh, PerpectiveCamera, PointLight, Renderer, Scene, Shape3D, SolidColor,
    Texture, Window,
    WindowContext, vec3,
};

const RESOLUTION: (f32, f32) = (1366., 768.);

type MainResult = Result<(), Box<dyn std::error::Error>>;
fn main() -> MainResult {
    let (width, height) = RESOLUTION;
    // Create a window
    let mut window = match Window::new_fullscreen(
        width as u32,
        height as u32,
        "My awesome 3D Game",
        None
    ) {
        Ok(app) => app,
        Err(err) => panic!("\x1b[31mError\x1b[0m: {err}"),
    };

    // Create a camera
    let mut camera = PerpectiveCamera::new(
        width,
        height,
        vec3(0., 1., 4.), 0.1, 60., 10.
    );
    let mut renderer = Renderer::new();

    // Create a texture
    let my_texture = Texture::new(
        &PathBuf::from("./resources/textures/container.jpg"),
        None
    )?;

    let mut grid = Mesh::new(
        Shape3D::Grid3D {
            size: 30,
            spacing: 1.,
        },
        SolidColor::White,
    );

    // Create actors using `Geometries` and `Materials`
    let mut yellow_light = PointLight::new(
        1.0,
        vec3(1., 1., 0.),
        Shape3D::Cube { // <- A geometry preset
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
        my_texture, // <- Textures are materials
    );
    let mut cube = Mesh::new(
        Shape3D::Cube {
            width: 3.,
            height: 3.,
            depth: 3.,
        },
        SolidColor::White, // <- A white color material preset
    );

    // Create a scene
    let mut scene = Scene::new();

    // Meshes and lights (actors) to the scene
    scene.add_actor(&mut grid);

    let yellow_light_handle = scene.add_actor(&mut yellow_light);
    let sphere_handle = scene.add_actor(&mut sphere);
    let cube_handle = scene.add_actor(&mut cube);

    // Rust ownership model doesn't let us use actors when moved in to the scene
    // So scene gives us a `ActorHandle` to get mutable references of actors
    // and like this we can modify them easily
    scene
        .get_actor(sphere_handle)
        .translate(vec3(0.5, 0.5, 4.5));
    scene
        .get_actor(yellow_light_handle)
        .translate(vec3(0.5, 3.5, 0.5));
    scene
        .get_actor(cube_handle)
        .translate(vec3(-0.5, 0.5, -4.5));

    // Keeps window open and starts a render loop that provides
    // user defined value context, window context and a delta time value
    window.open(|ctx, _| {
        let time = ctx.glfw.get_time() as f32;
        let light = scene.get_actor(yellow_light_handle);

        // Move light as time goes on.
        light.translate(vec3(
            time.sin() * 11.,
            light.transform().position.y,
            time.cos() * 11.,
        ));

        // Rotate the light as time goes on.
        light.rotate(time, vec3(1., 1., 1.));

        // Render scene with the camera
        renderer.render(&scene, &camera);
    });

    Ok(())
}

## Result
![meow]("./resources/doc/renderer.gif")
```
