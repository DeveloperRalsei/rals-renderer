use crate::{Geometry, Material};

#[derive(Clone, Copy)]
pub struct Mesh<G: Geometry, M: Material> {
    geometry: G,
    material: M,
}

impl<G, M> Mesh<G, M>
where
    G: Geometry,
    M: Material,
{
    pub fn new(geometry: G, material: M) -> Self {
        Self { geometry, material }
    }

    /// Does undenfined behavior if uses before setting shader uniforms in material
    pub fn draw(self) {
        self.geometry.draw();
    }
}
