use crate::{DrawBuffer, DrawType, Geometry, GeometryObject};

mod cube;
mod quad;
mod triangle;

#[derive(Clone, Copy)]
pub enum Shape2D {
    Triangle,
    Quad { width: f32, height: f32 },
    Circle,
    Grid2D,
}

#[derive(Clone, Copy)]
pub enum Shape3D {
    Pyramid,
    Cube { width: f32, height: f32, depth: f32 },
    Sphere,
    Grid3D,
}

impl Geometry for Shape2D {
    fn draw(self) {
        self.into_geometry().draw();
    }

    fn draw_buffer(self) -> DrawBuffer {
        self.into_geometry().draw_buffer()
    }

    fn draw_type(self) -> DrawType {
        self.into_geometry().draw_type()
    }
}

impl Geometry for Shape3D {
    fn draw(self) {
        self.into_geometry().draw();
    }

    fn draw_buffer(self) -> DrawBuffer {
        self.into_geometry().draw_buffer()
    }

    fn draw_type(self) -> DrawType {
        self.into_geometry().draw_type()
    }
}

impl Shape2D {
    pub fn into_geometry(self) -> GeometryObject {
        use Shape2D as S;
        match self {
            S::Triangle => GeometryObject::new(
                &triangle::vertecies(),
                Some(&triangle::indices()),
                DrawType::Triangles,
            ),
            S::Quad { width, height } => GeometryObject::new(
                &quad::vertecies(width, height),
                Some(&quad::indices()),
                DrawType::Triangles,
            ),
            _ => todo!(),
        }
    }
}

impl Shape3D {
    pub fn into_geometry(self) -> GeometryObject {
        use Shape3D as S;
        match self {
            S::Cube {
                width,
                height,
                depth,
            } => GeometryObject::new(
                &cube::vertecies(width, height, depth),
                Some(&cube::indices()),
                DrawType::Triangles,
            ),
            _ => todo!(),
        }
    }
}
