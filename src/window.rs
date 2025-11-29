use glfw::{Context, GlfwReceiver, WindowEvent, WindowMode};

pub struct Window {
    pub metadata: WindowMetadata,
    pub ctx: WindowContext,
}

impl Window {
    pub fn new(width: u32, height: u32, title: &str) -> anyhow::Result<Self> {
        let mut glfw = glfw::init_no_callbacks()?;
        let (mut window, events_rec) = glfw
            .create_window(width, height, title, WindowMode::Windowed)
            .expect("Failed to create window");

        window.make_current();

        Self::initialize_input_polling_events(&mut window);
        Self::initialize_opengl(&mut glfw, width, height);
        Self::initialize_window(&mut window);

        Ok(Self {
            metadata: WindowMetadata {
                width,
                height,
                title: title.to_string(),
            },
            ctx: WindowContext {
                window,
                glfw,
                events_reciever: events_rec,
            },
        })
    }

    pub fn new_fullscreen(width: u32, height: u32, title: &str) -> anyhow::Result<Self> {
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
            metadata: WindowMetadata {
                width,
                height,
                title: title.to_string(),
            },
            ctx: WindowContext {
                window,
                glfw,
                events_reciever: events_rec,
            },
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

    pub fn open_window<F>(&mut self, draw_cb: F)
    where
        F: Fn(&mut WindowContext),
    {
        while !self.ctx.window.should_close() {
            self.ctx.window.swap_buffers();
            self.ctx.glfw.poll_events();

            draw_cb(&mut self.ctx)
        }
    }

    pub fn close_window<F>(&mut self, clear_cb: F)
    where
        F: Fn(&mut WindowContext),
    {
        clear_cb(&mut self.ctx);
        self.ctx.window.set_should_close(true);
    }
}

pub struct WindowMetadata {
    pub width: u32,
    pub height: u32,
    pub title: String,
}

type EventsReciever = GlfwReceiver<(f64, WindowEvent)>;
pub struct WindowContext {
    pub window: glfw::PWindow,
    pub glfw: glfw::Glfw,
    pub events_reciever: EventsReciever,
}
