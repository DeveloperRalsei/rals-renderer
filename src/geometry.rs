use crate::{DrawBuffer, DrawType, Vertex, VertexP};

pub trait Geometry: 'static {
    fn draw_buffer(&self) -> DrawBuffer;
    fn draw_type(&self) -> DrawType;
    fn draw(&self) {
        self.draw_buffer().draw(self.draw_type());
    }
}

#[derive(Clone, Copy)]
pub struct GeometryObj {
    buf: DrawBuffer,
    draw_type: DrawType,
}

impl GeometryObj {
    pub fn new<V: Vertex>(vertices: &[V], indices: Option<&[u32]>, draw_type: DrawType) -> Self {
        Self {
            buf: DrawBuffer::new(vertices, indices),
            draw_type,
        }
    }
}

impl Geometry for GeometryObj {
    fn draw_buffer(&self) -> DrawBuffer {
        self.buf
    }

    fn draw_type(&self) -> DrawType {
        self.draw_type
    }

    fn draw(&self) {
        self.buf.draw(self.draw_type);
    }
}

pub struct EmptyGeometry;

impl Geometry for EmptyGeometry {
    fn draw_buffer(&self) -> DrawBuffer {
        DrawBuffer::new::<VertexP>(&[], None)
    }

    fn draw_type(&self) -> DrawType {
        DrawType::Points
    }
}
