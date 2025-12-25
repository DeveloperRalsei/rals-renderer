use crate::{Mat2, Mat3, Mat4, Vec2, Vec3, Vec4};
use gl::types::GLuint;
use nalgebra_glm as glm;
use std::{
    ffi::{CStr, CString},
    fs, io,
    path::Path,
    ptr::{null, null_mut},
};

pub struct Shader {
    id: GLuint,
}

#[derive(Debug)]
pub struct ShaderCompilationError(String);
impl std::error::Error for ShaderCompilationError {}
impl std::fmt::Display for ShaderCompilationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Debug)]
struct ProgramLinkError(String);
impl std::error::Error for ProgramLinkError {}
impl std::fmt::Display for ProgramLinkError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

pub const DEFAULT_VERTEX_SHADER: &str = include_str!("./shaders/default.vert");
pub const DEFAULT_FRAGMENT_SHADER: &str = include_str!("./shaders/default.frag");

pub enum UniformValue {
    Int(i32),
    Float(f32),
    Bool(bool),

    Vec2(glm::Vec2),
    Vec3(glm::Vec3),
    Vec4(glm::Vec4),
    Mat2(glm::Mat2),
    Mat3(glm::Mat3),
    Mat4(glm::Mat4),
}

macro_rules! set_uniform {
    ($uniform_fn:expr, $program_id: expr, $location:expr, $($value:expr),* ) => {
        unsafe {
            let location_id = gl::GetUniformLocation($program_id, $location.as_ptr());

            if location_id >= 0 {
                $uniform_fn(location_id, $($value),*);
            } else {
                panic!("undefined location {:?}", $location)
            }
        }
    };
    (matrix $uniform_fn:expr, $program_id: expr, $location:expr, $value:expr) => {
        unsafe {
            let location_id = gl::GetUniformLocation($program_id, $location.as_ptr());
            if location_id >= 0 {
                $uniform_fn(location_id, 1, gl::FALSE, $value.as_ptr());
            } else {
                panic!("undefined location {:?}", $location)
            }
        }
    };
}

macro_rules! impl_uniform {
    ($primitive_type:ty, $uniform_value: path) => {
        impl Uniform for $primitive_type {
            fn into_uniform_value(self) -> UniformValue {
                $uniform_value(self)
            }
        }
    };
}

pub trait Uniform {
    fn into_uniform_value(self) -> UniformValue;
}

impl_uniform!(f32, UniformValue::Float);
impl_uniform!(i32, UniformValue::Int);
impl_uniform!(bool, UniformValue::Bool);
impl_uniform!(Mat4, UniformValue::Mat4);
impl_uniform!(Mat3, UniformValue::Mat3);
impl_uniform!(Mat2, UniformValue::Mat2);
impl_uniform!(Vec4, UniformValue::Vec4);
impl_uniform!(Vec3, UniformValue::Vec3);
impl_uniform!(Vec2, UniformValue::Vec2);

#[macro_export]
macro_rules! format_c_str {
    ($($format_loc: tt)*) => {
        $crate::shader::format_c_string(format_args!($($format_loc)*))
    };
}

pub(crate) fn format_c_string(format_args: std::fmt::Arguments) -> CString {
    if let Some(formated) = format_args.as_str() {
        CString::new(formated).unwrap()
    } else {
        CString::new(format_args.to_string()).unwrap()
    }
}

impl Default for Shader {
    fn default() -> Self {
        Self {
            id: create_shader(DEFAULT_VERTEX_SHADER, DEFAULT_FRAGMENT_SHADER).unwrap(),
        }
    }
}

impl Shader {
    pub fn new(vertex_shader_path: &Path, fragment_shader_path: &Path) -> io::Result<Self> {
        let vertex_src = fs::read_to_string(vertex_shader_path)?;
        let fragment_src = fs::read_to_string(fragment_shader_path)?;

        let program_id = match create_shader(&vertex_src, &fragment_src) {
            Ok(p) => p,
            Err(err) => return Err(io::Error::new(io::ErrorKind::InvalidData, err)),
        };

        Ok(Self { id: program_id })
    }

    pub fn create(
        vertex_shader_src: &str,
        fragment_shader_src: &str,
    ) -> Result<Self, ShaderCompilationError> {
        Ok(Self {
            id: create_shader(vertex_shader_src, fragment_shader_src)?,
        })
    }

    pub fn r#use(&self) {
        unsafe {
            gl::UseProgram(self.id);
        }
    }

    pub fn set_uniform<U: Uniform>(&self, location: &CStr, value: U) {
        self.r#use();
        let value = value.into_uniform_value();

        use UniformValue as V;
        match value {
            V::Int(v) => set_uniform!(gl::Uniform1i, self.id, location, v),
            V::Float(v) => set_uniform!(gl::Uniform1f, self.id, location, v),
            V::Bool(v) => set_uniform!(gl::Uniform1i, self.id, location, v as i32),
            V::Vec2(vec) => set_uniform!(gl::Uniform2f, self.id, location, vec.x, vec.y),
            V::Vec3(vec) => set_uniform!(gl::Uniform3f, self.id, location, vec.x, vec.y, vec.z),
            V::Vec4(vec) => {
                set_uniform!(gl::Uniform4f, self.id, location, vec.x, vec.y, vec.z, vec.w)
            }

            V::Mat2(mat) => {
                set_uniform!(matrix gl::UniformMatrix2fv, self.id,location, mat)
            }
            V::Mat3(mat) => {
                set_uniform!(matrix gl::UniformMatrix3fv, self.id,location, mat)
            }
            V::Mat4(mat) => {
                set_uniform!(matrix gl::UniformMatrix4fv, self.id,location, mat)
            }
        }
    }
}

fn create_shader(v_src: &str, f_src: &str) -> Result<GLuint, ShaderCompilationError> {
    let (v_src_c, f_src_c) = (
        CString::new(v_src).expect("Vertex shader source is unavailable to use as CString"),
        CString::new(f_src).expect("Fragment shader source is unavailable to use as CString"),
    );

    unsafe {
        let (vertex_shader, fragment_shader) = (
            gl::CreateShader(gl::VERTEX_SHADER),
            gl::CreateShader(gl::FRAGMENT_SHADER),
        );
        gl::ShaderSource(vertex_shader, 1, &v_src_c.as_ptr(), null());
        gl::ShaderSource(fragment_shader, 1, &f_src_c.as_ptr(), null());

        gl::CompileShader(vertex_shader);
        check_shader(vertex_shader, "vertex")?;

        gl::CompileShader(fragment_shader);
        check_shader(fragment_shader, "fragment")?;

        let program = gl::CreateProgram();
        gl::AttachShader(program, vertex_shader);
        gl::AttachShader(program, fragment_shader);
        gl::LinkProgram(program);

        if let Err(program_link_error) = check_program(program) {
            return Err(ShaderCompilationError(program_link_error.0));
        }

        Ok(program)
    }
}

fn check_shader(shader: GLuint, name: &str) -> Result<(), ShaderCompilationError> {
    let mut success = 0i32;
    unsafe { gl::GetShaderiv(shader, gl::COMPILE_STATUS, &mut success) };

    if success == 0 {
        let mut log = vec![0i8; 256];
        unsafe {
            gl::GetShaderInfoLog(shader, 256, null_mut(), log.as_mut_ptr());
        }

        let msg = log.iter().map(|c| *c as u8 as char).collect::<String>();

        return Err(ShaderCompilationError(format!(
            "{} shader error:\n{}",
            name, msg
        )));
    }

    Ok(())
}

fn check_program(program: GLuint) -> Result<(), ProgramLinkError> {
    unsafe {
        let mut success = 0;
        gl::GetProgramiv(program, gl::LINK_STATUS, &mut success);
        if success == 0 {
            let mut log = [0_i8; 256];
            gl::GetProgramInfoLog(program, 256, null_mut(), log.as_mut_ptr());
            let log_str = log
                .into_iter()
                .map(|ch| ch as u8 as char)
                .collect::<String>();
            return Err(ProgramLinkError(format!(
                "program linking failed: {log_str}",
            )));
        }
        Ok(())
    }
}
