use crate::{DrawType, Geometry};

mod triangle;

pub enum Shape {
    Triangle,
    Quad,
    Circle,
    Pyramid,
    Cube,
    Sphere,
    Grid,
}

impl Shape {
    pub fn into_geometry(self) -> Geometry {
        use Shape as S;
        match self {
            S::Triangle => Geometry::new(
                triangle::DATA,
                Some(&triangle::INDICES),
                DrawType::Triangles,
            ),
            _ => todo!(),
        }
    }
}
