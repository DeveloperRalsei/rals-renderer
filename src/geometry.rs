use crate::{DrawBuffer, DrawType, Vertex};

#[derive(Clone, Copy)]
pub struct Geometry {
    buf: DrawBuffer,
    draw_type: DrawType,
}

impl Geometry {
    pub fn new<V: Vertex>(vertecies: &[V], indices: Option<&[u32]>, draw_type: DrawType) -> Self {
        Self {
            buf: DrawBuffer::new(vertecies, indices),
            draw_type,
        }
    }

    pub fn draw(&self) {
        self.buf.draw(self.draw_type);
    }
}
