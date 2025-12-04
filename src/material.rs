// WARN: WIP!

#[derive(Clone, Copy)]
pub struct Material {}

impl Material {
    pub(crate) fn bind(&self) {}
}

#[derive(Clone, Copy)]
pub enum SolidColor {
    Red,
    Orange,
    Yellow,
    Green,
    Cyan,
    Blue,
    Purple,
}

impl SolidColor {
    pub fn into_material(self) -> Material {
        match self {
            Self::Red => Material {},
            _ => todo!(),
        }
    }
}
