use gl::types::*;
use nalgebra_glm as na;
use std::{
    ffi::{CStr, CString},
    fs,
    path::Path,
    ptr::{null, null_mut},
};

#[derive(Clone, Copy)]
pub struct Shader {
    program_id: GLuint,
}

#[derive(Debug)]
pub struct ShaderCompilationError(pub String);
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

#[derive(Debug)]
pub struct UniformBindingError(String);
impl std::error::Error for UniformBindingError {}
impl std::fmt::Display for UniformBindingError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

macro_rules! set_uniform {
    ($uniform_fn:expr, $program_id: expr, $location:expr, $($value:expr),* ) => {
        unsafe {
            let location_id = gl::GetUniformLocation($program_id, $location.as_ptr());

            if location_id >= 0 {
                $uniform_fn(location_id, $($value),*);
                Ok(())
            } else {
                Err(UniformBindingError(format!(
                    "undifined location {:?}",
                    $location
                )))
            }
        }
    };
}

macro_rules! set_uniform_mat {
    ($uniform_fn:expr, $program_id: expr, $location:expr, $value:expr) => {
        unsafe {
            let location_id = gl::GetUniformLocation($program_id, $location.as_ptr());

            if location_id >= 0 {
                $uniform_fn(location_id, 1, gl::FALSE, $value.as_ptr());
                Ok(())
            } else {
                Err(UniformBindingError(format!(
                    "undifined location {:?}",
                    $location
                )))
            }
        }
    };
}

impl Shader {
    pub fn new(vertex_shader_path: &Path, fragment_shader_path: &Path) -> anyhow::Result<Self> {
        let vertex_src = fs::read_to_string(vertex_shader_path)?;
        let fragment_src = fs::read_to_string(fragment_shader_path)?;

        let program_id = Self::create_shader(&vertex_src, &fragment_src)?;

        Ok(Self { program_id })
    }

    /// Panics: if any of sources are invalid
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

    pub fn r#use(&self) {
        unsafe {
            gl::UseProgram(self.program_id);
        }
    }

    pub fn set_float(&self, location: &CStr, value: f32) -> Result<(), UniformBindingError> {
        set_uniform!(gl::Uniform1f, self.program_id, location, value)
    }
    pub fn set_float4(
        &self,
        location: &CStr,
        v0: f32,
        v1: f32,
        v2: f32,
        v3: f32,
    ) -> Result<(), UniformBindingError> {
        set_uniform!(gl::Uniform4f, self.program_id, location, v0, v1, v2, v3)
    }
    pub fn set_float3(
        &self,
        location: &CStr,
        v0: f32,
        v1: f32,
        v2: f32,
    ) -> Result<(), UniformBindingError> {
        set_uniform!(gl::Uniform3f, self.program_id, location, v0, v1, v2)
    }
    pub fn set_int(&self, location: &CStr, value: i32) -> Result<(), UniformBindingError> {
        set_uniform!(gl::Uniform1i, self.program_id, location, value)
    }
    pub fn set_bool(&self, location: &CStr, value: bool) -> Result<(), UniformBindingError> {
        set_uniform!(gl::Uniform1i, self.program_id, location, value as i32)
    }

    pub fn set_mat4(&self, location: &CStr, value: na::Mat4) -> Result<(), UniformBindingError> {
        set_uniform_mat!(gl::UniformMatrix4fv, self.program_id, location, value)
    }
}

fn check_shader(shader: GLuint, name: &str) -> Result<(), ShaderCompilationError> {
    let mut success = 0i32;
    unsafe { gl::GetShaderiv(shader, gl::COMPILE_STATUS, &mut success) };

    if success == 0 {
        let mut log = vec![0i8; 512];
        unsafe {
            gl::GetShaderInfoLog(shader, 512, null_mut(), log.as_mut_ptr());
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
            let mut log = [0_i8; 512];
            gl::GetProgramInfoLog(program, 512, null_mut(), log.as_mut_ptr());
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
