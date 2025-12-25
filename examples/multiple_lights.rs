use ralsy::{
    BasicMaterial, FallOff, Mesh, PerpectiveCamera, PointLight, Renderer, Renderer3D,
    RendererSettings, Scene, Shape3D, SolidColor, Window, vec3, vec4,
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

    let mut camera = PerpectiveCamera::new(width / height, vec3(0., 10., 20.), 60.);
    camera.look_at(&vec3(0., -0.3, -1.));

    let no_spec = BasicMaterial::new(
        vec4(1.0, 1.0, 1.0, 1.0),
        vec3(1.0, 1.0, 1.0),
        vec3(0.0, 0.0, 0.0),
        1.,
    );

    let grid = Mesh::new(
        Shape3D::Grid3D {
            size: 20,
            spacing: 1.,
        },
        no_spec,
    );

    let light1 = PointLight::new(
        0.4,
        vec3(1.0, 1.0, 1.0),
        Shape3D::Sphere {
            resolution: 64,
            radius: 1.,
        },
        FallOff::None,
    );

    let light2 = PointLight::new(
        0.4,
        vec3(1.0, 1.0, 1.0),
        Shape3D::Sphere {
            resolution: 64,
            radius: 1.,
        },
        FallOff::None,
    );

    let mut big_sphere = Mesh::new(
        Shape3D::Sphere {
            resolution: 64,
            radius: 4.0,
        },
        SolidColor::Yellow,
    );

    let floor_gap = 5f32;

    big_sphere.transform.position.y = floor_gap;

    let mut scene = Scene::default();
    let ligth1_handle = scene.add_light(light1);
    let ligth2_handle = scene.add_light(light2);
    scene.add_actor(big_sphere);
    scene.add_actor(grid);

    let settings = RendererSettings {
        ambient_color: vec3(0.0, 0.0, 0.0),
        use_lighting: true,
    };
    let renderer = Renderer3D::with_settings(settings);

    window.open(|ctx, _| {
        let time = ctx.glfw.get_time() as f32;
        let radius = 15.5;

        let light1 = scene.get_light_mut(&ligth1_handle).unwrap();
        light1.transform.position = vec3(time.cos() * radius, floor_gap, time.sin() * radius);

        let light2 = scene.get_light_mut(&ligth2_handle).unwrap();
        light2.transform.position = vec3(-time.cos() * radius, floor_gap, -time.sin() * radius);

        renderer.render(&scene, &camera);
    });
}
