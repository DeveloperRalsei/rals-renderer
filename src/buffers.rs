use std::mem::offset_of;
use std::os::raw::c_void;

use gl::types::GLuint;

pub trait Vertex: Sized + Copy {
    fn stride() -> i32;
    fn attributes(&self);
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct VertexPNT {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub tex_coords: [f32; 2],
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct VertexPT {
    pub position: [f32; 3],
    pub tex_coords: [f32; 2],
}

impl Vertex for VertexPNT {
    fn stride() -> i32 {
        size_of::<VertexPNT>() as i32
    }

    fn attributes(&self) {
        unsafe {
            // position (location = 0)
            gl::EnableVertexAttribArray(0);
            gl::VertexAttribPointer(
                0,
                3,
                gl::FLOAT,
                gl::FALSE,
                Self::stride(),
                offset_of!(VertexPNT, position) as *const c_void,
            );
            // normal (location = 1)
            gl::EnableVertexAttribArray(1);
            gl::VertexAttribPointer(
                1,
                3,
                gl::FLOAT,
                gl::FALSE,
                Self::stride(),
                offset_of!(VertexPNT, normal) as *const c_void,
            );
            // texcoords (location = 2)
            gl::EnableVertexAttribArray(2);
            gl::VertexAttribPointer(
                2,
                2,
                gl::FLOAT,
                gl::FALSE,
                Self::stride(),
                offset_of!(VertexPNT, tex_coords) as *const c_void,
            );
        }
    }
}

impl Vertex for VertexPT {
    fn stride() -> i32 {
        size_of::<VertexPT>() as i32
    }

    fn attributes(&self) {
        unsafe {
            gl::VertexAttribPointer(
                0,
                3,
                gl::FLOAT,
                gl::FALSE,
                Self::stride(),
                offset_of!(Self, position) as *const c_void,
            );
            gl::EnableVertexAttribArray(0);
            gl::VertexAttribPointer(
                1,
                3,
                gl::FLOAT,
                gl::FALSE,
                Self::stride(),
                offset_of!(Self, tex_coords) as *const c_void,
            );
            gl::EnableVertexAttribArray(1);
        }
    }
}

#[derive(Clone, Copy)]
pub struct VBO {
    _id: GLuint,
}
#[derive(Clone, Copy)]
pub struct EBO {
    _id: GLuint,
}
#[derive(Clone, Copy)]
pub struct VAO {
    id: GLuint,
}

impl VAO {
    pub fn create() -> Self {
        let mut id = 0;
        unsafe { gl::GenVertexArrays(1, &mut id) };
        Self { id }
    }
    pub fn bind(&self) {
        unsafe { gl::BindVertexArray(self.id) }
    }

    pub fn unbind(&self) {
        unsafe { gl::BindVertexArray(0) }
    }
}

impl VBO {
    pub fn create<T: Vertex + Copy>(data: &[T]) -> Self {
        let id = create_buffer();
        unsafe {
            gl::BindBuffer(gl::ARRAY_BUFFER, id);
            gl::BufferData(
                gl::ARRAY_BUFFER,
                size_of_val(data) as isize,
                data.as_ptr() as *const c_void,
                gl::STATIC_DRAW,
            );
        }
        Self { _id: id }
    }
}

impl EBO {
    pub fn create(data: &[u32]) -> EBO {
        let id = create_buffer();
        unsafe {
            gl::BindBuffer(gl::ELEMENT_ARRAY_BUFFER, id);
            gl::BufferData(
                gl::ELEMENT_ARRAY_BUFFER,
                size_of_val(data) as isize,
                data.as_ptr() as *const c_void,
                gl::STATIC_DRAW,
            );
        }
        EBO { _id: id }
    }
}
#[derive(Clone, Copy)]
pub enum DrawType {
    Triangles,
    Lines,
    Points,
}

impl DrawType {
    pub fn into_gl_draw_type(self) -> GLuint {
        match self {
            Self::Triangles => gl::TRIANGLES,
            Self::Points => gl::POINTS,
            Self::Lines => gl::LINES,
        }
    }
}

#[derive(Clone, Copy)]
pub struct DrawBuffer {
    vao: VAO,
    _vbo: VBO,
    _ebo: Option<EBO>,
    vertex_count: usize,
    index_count: Option<usize>,
}

impl DrawBuffer {
    pub fn new<V: Vertex + Copy>(vertices: &[V], indices: Option<&[u32]>) -> Self {
        let vao = VAO::create();
        vao.bind();

        let vbo = VBO::create(vertices);

        if let Some(first) = vertices.first() {
            first.attributes();
        }

        let ebo = indices.map(EBO::create);

        unsafe {
            gl::BindVertexArray(0);
            gl::BindBuffer(gl::ARRAY_BUFFER, 0);
            gl::BindBuffer(gl::ELEMENT_ARRAY_BUFFER, 0);
        }

        Self {
            vao,
            _vbo: vbo,
            _ebo: ebo,
            vertex_count: vertices.len(),
            index_count: indices.map(|i| i.len()),
        }
    }

    pub fn bind(&self) {
        self.vao.bind();
    }

    pub fn draw(&self, mode: DrawType) {
        self.bind();
        unsafe {
            if let Some(idx) = self.index_count {
                gl::DrawElements(
                    mode.into_gl_draw_type(),
                    idx as i32,
                    gl::UNSIGNED_INT,
                    std::ptr::null(),
                );
            } else {
                gl::DrawArrays(mode.into_gl_draw_type(), 0, self.vertex_count as i32);
            }
        }
    }
}

fn create_buffer() -> GLuint {
    let mut id = 0;
    unsafe { gl::GenBuffers(1, &mut id) };
    id
}
