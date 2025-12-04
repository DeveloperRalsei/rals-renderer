use crate::{Camera, Renderer, Renderer3D, RendererType, Resolution, Window};

pub struct Engine<V> {
    window: Window<V>,
    renderer: Box<dyn Renderer>,
}

impl<V> Engine<V> {
    pub fn new(
        resolution: Resolution,
        title: &str,
        context: V,
        renderer_type: RendererType,
        camera: Camera,
    ) -> Self {
        let window = match Window::new(resolution.0, resolution.1, title, context) {
            Ok(w) => w,
            Err(err) => panic!("{err}"),
        };
        let renderer: Box<_> = match renderer_type {
            RendererType::ThreeDimensional => Renderer3D::new(camera),
            RendererType::TwoDimensional => todo!(),
        }
        .into();

        Self { window, renderer }
    }
}
