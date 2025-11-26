use glfw::{Context, GlfwReceiver, WindowEvent, WindowMode};

pub struct App {
    pub metadata: AppMetadata,
    pub ctx: AppContext,
}

impl App {
    pub fn new(width: u32, height: u32, title: &str) -> anyhow::Result<Self> {
        let mut glfw = glfw::init_no_callbacks()?;
        let (mut window, events_rec) = glfw
            .create_window(width, height, title, WindowMode::Windowed)
            .expect("Failed to create window");

        window.make_current();
        window.set_key_polling(true);

        Self::initialize_opengl(&mut glfw, width, height);

        Ok(Self {
            metadata: AppMetadata {
                width,
                height,
                title: title.to_string(),
            },
            ctx: AppContext {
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
            gl::ClearColor(1.0, 1.0, 1.0, 1.0);
        }
    }

    pub fn open_window<F>(&mut self, draw_cb: F)
    where
        F: Fn(&mut AppContext),
    {
        while !self.ctx.window.should_close() {
            self.ctx.window.swap_buffers();
            self.ctx.glfw.poll_events();

            draw_cb(&mut self.ctx)
        }
    }
}

pub struct AppMetadata {
    pub width: u32,
    pub height: u32,
    pub title: String,
}

type EventsReciever = GlfwReceiver<(f64, WindowEvent)>;
pub struct AppContext {
    pub window: glfw::PWindow,
    pub glfw: glfw::Glfw,
    pub events_reciever: EventsReciever,
}
