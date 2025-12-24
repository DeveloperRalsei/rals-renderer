use ralsy::{
    FallOff, Mesh, PerpectiveCamera, PointLight, Renderer, Renderer3D, RendererSettings, Scene,
    Shape3D, SolidColor, Window, vec3,
};

const RESOLUTION: (f32, f32) = (1366., 768.);

fn main() {
    let (width, height) = RESOLUTION;

    let mut window = match Window::new_fullscreen(
        width as u32,
        height as u32,
        "Planet and The Sun",
        None::<i8>,
    ) {
        Ok(app) => app,
        Err(err) => panic!("\x1b[31mError\x1b[0m: {err}"),
    };

    let settings = RendererSettings {
        ambient_color: vec3(0.0, 0.0, 0.0),
        use_lighting: true,
    };
    let renderer = Renderer3D::with_settings(settings);

    let mut camera = PerpectiveCamera::new(width / height, vec3(0., 10., 20.), 60.);
    camera.look_at(&vec3(0., -0.3, -1.));

    let mut sun = PointLight::new(
        10.0,
        vec3(1.0, 1.0, 1.0),
        Shape3D::Sphere {
            resolution: 64,
            radius: 2.,
        },
        FallOff::Quadratic,
    );

    sun.transform.position.y += 5.;

    let planet = Mesh::new(
        Shape3D::Sphere {
            resolution: 64,
            radius: 1.0,
        },
        SolidColor::LightGreen,
    );

    let mut scene = Scene::default();
    let sun_handle = scene.add_actor(sun);
    let planet_handle = scene.add_actor(planet);

    window.open(|ctx, _| {
        let time = ctx.glfw.get_time() as f32;
        let sun_height = scene.get_actor(&sun_handle).unwrap().transform.position.y;
        let planet = scene.get_actor_mut(&planet_handle).unwrap();

        let planet_orbit_radius = 12.5;
        planet.transform.position = vec3(
            time.cos() * planet_orbit_radius,
            sun_height,
            time.sin() * planet_orbit_radius,
        );

        renderer.render(&scene, &camera);
    });
}
