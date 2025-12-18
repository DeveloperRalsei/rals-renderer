use crate::{DrawBuffer, DrawType, Geometry, GeometryObj};

mod circle;
mod crosshair;
mod cube;
mod grid2d;
mod grid3d;
mod plane;
mod sphere;
mod triangle;

#[derive(Clone, Copy)]
pub enum Shape2D {
    Triangle,
    Plane { width: f32, height: f32 },
    Circle { resolution: usize, radius: f32 },
    Grid2D { size: u32, spacing: f32 },
    Crosshair { size: f32 },
}

#[derive(Clone, Copy)]
pub enum Shape3D {
    Cube { width: f32, height: f32, depth: f32 },
    Sphere { resolution: usize, radius: f32 },
    Grid3D { size: u32, spacing: f32 },
}

impl Geometry for Shape2D {
    fn draw(&self) {
        self.into_geometry().draw();
    }

    fn draw_buffer(&self) -> DrawBuffer {
        self.into_geometry().draw_buffer()
    }

    fn draw_type(&self) -> DrawType {
        self.into_geometry().draw_type()
    }
}

impl Geometry for Shape3D {
    fn draw(&self) {
        self.into_geometry().draw();
    }

    fn draw_buffer(&self) -> DrawBuffer {
        self.into_geometry().draw_buffer()
    }

    fn draw_type(&self) -> DrawType {
        self.into_geometry().draw_type()
    }
}

impl Shape2D {
    pub fn into_geometry(self) -> GeometryObj {
        use Shape2D as S;
        match self {
            S::Triangle => GeometryObj::new(
                &triangle::vertices(),
                Some(&triangle::indices()),
                DrawType::Triangles,
            ),
            S::Plane { width, height } => GeometryObj::new(
                &plane::vertices(width, height),
                Some(&plane::indices()),
                DrawType::Triangles,
            ),
            S::Circle { resolution, radius } => GeometryObj::new(
                &circle::vertices(resolution, radius),
                Some(&circle::indices(resolution)),
                DrawType::Triangles,
            ),
            S::Grid2D { size, spacing } => GeometryObj::new(
                &grid2d::vertices(size as i32, spacing),
                None,
                DrawType::Lines,
            ),
            S::Crosshair { size } => GeometryObj::new(
                &crosshair::vertices(size),
                Some(&crosshair::indices()),
                DrawType::Lines,
            ),
        }
    }
}

impl Shape3D {
    pub fn into_geometry(self) -> GeometryObj {
        use Shape3D as S;
        match self {
            S::Cube {
                width,
                height,
                depth,
            } => GeometryObj::new(
                &cube::vertices(width, height, depth),
                Some(&cube::indices()),
                DrawType::Triangles,
            ),
            S::Sphere { resolution, radius } => GeometryObj::new(
                &sphere::vertices(resolution, radius),
                Some(&sphere::indices(resolution)),
                DrawType::Triangles,
            ),
            S::Grid3D { size, spacing } => GeometryObj::new(
                &grid3d::vertices(size as i32, spacing),
                None,
                DrawType::Lines,
            ),
        }
    }
}
