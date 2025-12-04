use nalgebra_glm as glm;

pub enum CameraAction {
    Forward,
    Backward,
    Left,
    Right,
    Up,
    Down,
}

pub enum ViewType {
    Perpective3D,
    Orthographic2D,
}

#[derive(Debug)]
pub struct Camera {
    pub position: glm::Vec3,
    pub movement_speed: f32,
    pub sensitivity: f32,
    pub fov: f32,
    pub zoomed: bool,

    front: glm::Vec3,
    up: glm::Vec3,
    right: glm::Vec3,
    pitch: f32,
    yaw: f32,
    _roll: f32,

    world_up: glm::Vec3,
}

impl Camera {
    pub fn new(position: glm::Vec3, sensitivity: f32, fov: f32, movement_speed: f32) -> Self {
        let world_up = glm::vec3(0., 1f32, 0.);

        let mut camera = Camera {
            position,
            sensitivity,
            fov,
            movement_speed,
            zoomed: false,

            up: glm::vec3(0., 1., 0.),
            right: glm::Vec3::default(),
            front: glm::vec3(0., 0., -1.),

            yaw: -90.,
            pitch: 0.,
            _roll: 0.,

            world_up,
        };
        camera.update_camera_vectors();
        camera
    }

    pub fn get_view_matrix(&self) -> glm::Mat4 {
        glm::look_at(&self.position, &(self.position + self.front), &self.up)
    }

    pub fn get_proj_matrix(
        &self,
        r#type: ViewType,
        width: f32,
        height: f32,
        near: f32,
        far: f32,
    ) -> glm::Mat4 {
        let fov = if self.zoomed {
            (self.fov - 20.).to_radians()
        } else {
            self.fov.to_radians()
        };
        match r#type {
            ViewType::Perpective3D => glm::perspective(width / height, fov, near, far),
            ViewType::Orthographic2D => glm::ortho(0., width, 0., height, near, far),
        }
    }

    pub fn process_keyboard(&mut self, movement: CameraAction, delta_time: f32) {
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
        let front = glm::Vec3::new(
            self.yaw.to_radians().cos() * self.pitch.to_radians().cos(),
            self.pitch.to_radians().sin(),
            self.yaw.to_radians().sin() * self.pitch.to_radians().cos(),
        );

        self.front = glm::normalize(&front);
        self.right = glm::normalize(&glm::cross(&self.world_up, &self.front));
        self.up = glm::normalize(&glm::cross(&self.front, &self.right))
    }
}
