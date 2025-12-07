use crate::{Mat4, Vec3, cross, look_at, normalize, perspective, vec3};

pub enum CameraAction {
    Forward,
    Backward,
    Left,
    Right,
    Up,
    Down,
}

#[derive(Debug)]
pub struct Camera3D {
    pub position: Vec3,
    pub movement_speed: f32,
    pub sensitivity: f32,
    pub fov: f32,
    pub zoomed: bool,

    front: Vec3,
    up: Vec3,
    right: Vec3,
    pitch: f32,
    yaw: f32,
    _roll: f32,

    world_up: Vec3,
}

impl Camera3D {
    pub fn new(position: Vec3, sensitivity: f32, fov: f32, movement_speed: f32) -> Self {
        let world_up = vec3(0., 1f32, 0.);

        let mut camera = Camera3D {
            position,
            sensitivity,
            fov,
            movement_speed,
            zoomed: false,

            up: vec3(0., 1., 0.),
            right: Vec3::default(),
            front: vec3(0., 0., -1.),

            yaw: -90.,
            pitch: 0.,
            _roll: 0.,

            world_up,
        };
        camera.update_camera_vectors();
        camera
    }

    pub fn get_view_matrix(&self) -> Mat4 {
        look_at(&self.position, &(self.position + self.front), &self.up)
    }

    pub fn get_proj_matrix(&self, width: f32, height: f32, near: f32, far: f32) -> Mat4 {
        let fov = if self.zoomed {
            (self.fov - 40.).to_radians()
        } else {
            self.fov.to_radians()
        };
        perspective(width / height, fov, near, far)
    }

    pub fn process_action(&mut self, movement: CameraAction, delta_time: f32) {
        use CameraAction::*;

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
