use crate::{Geometry, Material};

#[derive(Clone, Copy)]
pub struct Mesh {
    geometry: Geometry,
    material: Material,
}

impl Mesh {
    pub fn new(geometry: Geometry, material: Material) -> Self {
        Self { geometry, material }
    }

    pub fn draw(self) {
        self.material.bind();
        self.geometry.draw();
    }
}
