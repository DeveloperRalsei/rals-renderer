use crate::{DrawBuffer, DrawType, Vertex};

pub trait Geometry: Copy {
    fn draw_buffer(self) -> DrawBuffer;
    fn draw_type(self) -> DrawType;
    fn draw(self) {
        self.draw_buffer().draw(self.draw_type());
    }
}

#[derive(Clone, Copy)]
pub struct GeometryObject {
    buf: DrawBuffer,
    draw_type: DrawType,
}

impl GeometryObject {
    pub fn new<V: Vertex>(vertecies: &[V], indices: Option<&[u32]>, draw_type: DrawType) -> Self {
        Self {
            buf: DrawBuffer::new(vertecies, indices),
            draw_type,
        }
    }
}

impl Geometry for GeometryObject {
    fn draw_buffer(self) -> DrawBuffer {
        self.buf
    }

    fn draw_type(self) -> DrawType {
        self.draw_type
    }

    fn draw(self) {
        self.buf.draw(self.draw_type);
    }
}
