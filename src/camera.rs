use crate::{Mat4, Vec3, cross, look_at, normalize, ortho, perspective, vec3};

pub trait Camera {
    fn view_matrix(&self) -> Mat4;
    fn proj_matrix(&self) -> Mat4;
    /// uses in 3d fragment shader
    fn pos(&self) -> Vec3;
}

pub enum PerpectiveCameraAction {
    Forward,
    Backward,
    Left,
    Right,
    Up,
    Down,
}

pub struct PerpectiveCamera {
    pub position: Vec3,
    pub fov: f32,
    pub front: Vec3,
    pub up: Vec3,
    pub right: Vec3,
    pub near: f32,
    pub far: f32,

    aspect_ratio: f32,
    pitch: f32,
    yaw: f32,
    _roll: f32,
}

impl PerpectiveCamera {
    pub fn new(aspect_ratio: f32, position: Vec3, fov: f32) -> Self {
        let mut camera = PerpectiveCamera {
            position,
            fov,
            near: 0.1,
            far: 1000.,

            aspect_ratio,
            up: vec3(0., 1., 0.),
            right: Vec3::default(),
            front: vec3(0., 0., -1.),

            yaw: -90.,
            pitch: 0.,
            _roll: 0.,
        };
        camera.update_camera_vectors();
        camera
    }

    pub fn process_action(
        &mut self,
        movement: PerpectiveCameraAction,
        movement_speed: f32,
        delta_time: f32,
    ) {
        use PerpectiveCameraAction::*;

        let velocity = movement_speed * delta_time;
        if let Forward = movement {
            self.position += self.front * velocity
        }
        if let Backward = movement {
            self.position -= self.front * velocity
        }
        if let Left = movement {
            self.position += self.right * velocity
        }
        if let Right = movement {
            self.position -= self.right * velocity
        }
        if let Up = movement {
            self.position.y += velocity;
        }
        if let Down = movement {
            self.position.y -= velocity;
        }
    }

    pub fn look_at(&mut self, direction: &Vec3) {
        self.front = normalize(direction);
    }

    pub fn process_mouse_movement(&mut self, mut xoffset: f32, mut yoffset: f32, sensitivity: f32) {
        xoffset *= sensitivity;
        yoffset *= sensitivity;

        self.yaw += xoffset;
        self.pitch += yoffset;

        self.pitch = self.pitch.clamp(-89.9999, 89.9999);

        self.update_camera_vectors();
    }

    fn update_camera_vectors(&mut self) {
        let front = Vec3::new(
            self.yaw.to_radians().cos() * self.pitch.to_radians().cos(),
            self.pitch.to_radians().sin(),
            self.yaw.to_radians().sin() * self.pitch.to_radians().cos(),
        );
        let world_up = vec3(0.0, 1.0, 0.0);

        self.front = normalize(&front);
        self.right = normalize(&cross(&world_up, &self.front));
        self.up = normalize(&cross(&self.front, &self.right))
    }
}

impl Camera for PerpectiveCamera {
    fn view_matrix(&self) -> Mat4 {
        look_at(&self.position, &(self.position + self.front), &self.up)
    }

    fn proj_matrix(&self) -> Mat4 {
        let fov = self.fov.to_radians();
        perspective(self.aspect_ratio, fov, self.near, self.far)
    }

    fn pos(&self) -> Vec3 {
        self.position
    }
}

pub struct OrthographicCamera {
    pub position: Vec3,
    pub width: f32,
    pub height: f32,
    pub near: f32,
    pub far: f32,
}

impl OrthographicCamera {
    pub fn new(width: f32, height: f32, position: Vec3) -> Self {
        Self {
            position,
            width,
            height,
            near: -1.0,
            far: 1.0,
        }
    }
}

impl Camera for OrthographicCamera {
    fn view_matrix(&self) -> Mat4 {
        Mat4::identity()
    }

    fn proj_matrix(&self) -> Mat4 {
        ortho(0., self.width, self.height, 0., self.near, self.far)
        /* 0, 0                         self.width, 0
                       *--------------*
                       |    Screen    |
                       |              |
                       *--------------*
          0, self.height                self.width, self.height
        */
    }

    fn pos(&self) -> Vec3 {
        self.position
    }
}
