use glfw::{Context, GlfwReceiver, WindowEvent, WindowMode};

#[derive(Debug)]
pub struct WindowCreationError<'a>(&'a str);
impl std::error::Error for WindowCreationError<'_> {}
impl std::fmt::Display for WindowCreationError<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}

pub type Resolution = (u32, u32);
pub type DrawError = Box<dyn std::error::Error>;

pub struct Window<V> {
    ctx: WindowContext,
    /// User defined values that can change on every frame
    values: V,
}

impl<V> Window<V> {
    pub fn new(width: u32, height: u32, title: &str, values: V) -> Result<Self, glfw::InitError> {
        let mut glfw = glfw::init_no_callbacks()?;
        let (mut window, events_rec) = glfw
            .create_window(width, height, title, WindowMode::Windowed)
            .expect("Failed to create window: create_window returned `None`");

        window.make_current();

        Self::initialize_input_polling_events(&mut window);
        Self::initialize_opengl(&mut glfw, width, height);
        Self::initialize_window(&mut window);

        Ok(Self {
            ctx: WindowContext {
                metadata: WindowMetadata {
                    width,
                    height,
                    title: title.to_string(),
                    is_fullscreen: false,
                },
                window,
                glfw,
                events_reciever: events_rec,
                delta: 0.,
            },
            values,
        })
    }

    /// Use this after initialize a window
    pub fn config<F>(&mut self, config_cb: F)
    where
        F: Fn(&mut WindowContext, &mut V),
    {
        config_cb(&mut self.ctx, &mut self.values)
    }

    pub fn new_fullscreen(
        width: u32,
        height: u32,
        title: &str,
        values: V,
    ) -> Result<Self, glfw::InitError> {
        let mut glfw = glfw::init_no_callbacks()?;
        let (mut window, events_rec) = glfw
            .clone()
            .with_primary_monitor(|_, m| {
                glfw.create_window(
                    width,
                    height,
                    title,
                    m.map_or(WindowMode::Windowed, |m| WindowMode::FullScreen(m)),
                )
            })
            .expect("Failed to create GLFW window.");

        window.make_current();

        Self::initialize_input_polling_events(&mut window);
        Self::initialize_opengl(&mut glfw, width, height);
        Self::initialize_window(&mut window);

        Ok(Self {
            ctx: WindowContext {
                metadata: WindowMetadata {
                    width,
                    height,
                    title: title.to_string(),
                    is_fullscreen: true,
                },
                window,
                glfw,
                events_reciever: events_rec,
                delta: 0.,
            },
            values,
        })
    }

    fn initialize_opengl(glfw: &mut glfw::Glfw, width: u32, height: u32) {
        gl::load_with(|proc_name| {
            glfw.get_proc_address_raw(proc_name)
                .expect("Failed to initialize OpenGL") as *const _
        });

        unsafe {
            gl::Viewport(0, 0, width as i32, height as i32);
            gl::ClearColor(0.0, 0.0, 0.0, 0.0);
        }
    }

    fn initialize_input_polling_events(window: &mut glfw::PWindow) {
        window.set_all_polling(true);
        window.set_char_polling(false);
        window.set_char_mods_polling(false);
        window.set_cursor_mode(glfw::CursorMode::Hidden);
    }

    fn initialize_window(window: &mut glfw::PWindow) {
        use glfw::{OpenGlProfileHint, WindowHint};
        window.glfw.window_hint(WindowHint::ContextVersionMajor(3));
        window.glfw.window_hint(WindowHint::ContextVersionMinor(3));
        window
            .glfw
            .window_hint(WindowHint::OpenGlProfile(OpenGlProfileHint::Core));
    }

    pub fn open_window<F, T>(&mut self, mut draw_cb: F)
    where
        F: FnMut(&mut WindowContext, &mut V) -> Result<T, DrawError>,
    {
        let mut last_frame = self.ctx.glfw.get_time() as f32;
        while !self.ctx.window.should_close() {
            let now = self.ctx.glfw.get_time() as f32;
            let delta = now - last_frame;
            last_frame = now;
            self.ctx.delta = delta;

            self.ctx.window.swap_buffers();
            self.ctx.glfw.poll_events();

            if let Err(err) = draw_cb(&mut self.ctx, &mut self.values) {
                panic!("{err}")
            };
        }
    }

    pub fn close_window<F>(&mut self, mut clear_cb: F)
    where
        F: FnMut(&mut WindowContext),
    {
        clear_cb(&mut self.ctx);
        self.ctx.window.set_should_close(true);
    }
}

pub struct WindowMetadata {
    pub width: u32,
    pub height: u32,
    pub title: String,
    pub is_fullscreen: bool,
}

type EventsReciever = GlfwReceiver<(f64, WindowEvent)>;
pub struct WindowContext {
    pub window: glfw::PWindow,
    pub glfw: glfw::Glfw,
    pub events_reciever: EventsReciever,
    pub metadata: WindowMetadata,
    pub delta: f32,
}
