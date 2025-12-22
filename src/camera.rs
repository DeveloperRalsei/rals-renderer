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
    SpeedUp,
    SpeedDown,
}

pub struct PerpectiveCamera {
    pub position: Vec3,
    pub movement_speed: f32,
    pub faster_speed_amount: f32,
    pub sensitivity: f32,
    pub fov: f32,
    pub front: Vec3,
    pub up: Vec3,
    pub right: Vec3,
    pub zoomed: bool,
    pub near: f32,
    pub far: f32,

    width: f32,
    height: f32,
    pitch: f32,
    yaw: f32,
    _roll: f32,

    world_up: Vec3,
}

impl PerpectiveCamera {
    pub fn new(
        width: f32,
        height: f32,
        position: Vec3,
        sensitivity: f32,
        fov: f32,
        movement_speed: f32,
    ) -> Self {
        let mut camera = PerpectiveCamera {
            position,
            sensitivity,
            fov,
            movement_speed,
            faster_speed_amount: movement_speed + 10.,
            near: 0.1,
            far: 1000.,
            zoomed: false,

            width,
            height,
            up: vec3(0., 1., 0.),
            right: Vec3::default(),
            front: vec3(0., 0., -1.),

            yaw: -90.,
            pitch: 0.,
            _roll: 0.,

            world_up: vec3(0., 1., 0.),
        };
        camera.update_camera_vectors();
        camera
    }

    pub fn process_action(&mut self, movement: PerpectiveCameraAction, delta_time: f32) {
        use PerpectiveCameraAction::*;

        let velocity = self.movement_speed * delta_time;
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

    pub fn process_mouse_movement(&mut self, mut xoffset: f32, mut yoffset: f32) {
        xoffset *= self.sensitivity;
        yoffset *= self.sensitivity;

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

        self.front = normalize(&front);
        self.right = normalize(&cross(&self.world_up, &self.front));
        self.up = normalize(&cross(&self.front, &self.right))
    }
}

impl Camera for PerpectiveCamera {
    fn view_matrix(&self) -> Mat4 {
        look_at(&self.position, &(self.position + self.front), &self.up)
    }

    fn proj_matrix(&self) -> Mat4 {
        let fov = if self.zoomed {
            (self.fov - 40.).to_radians()
        } else {
            self.fov.to_radians()
        };
        perspective(self.width / self.height, fov, self.near, self.far)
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
    }

    fn pos(&self) -> Vec3 {
        self.position
    }
}
