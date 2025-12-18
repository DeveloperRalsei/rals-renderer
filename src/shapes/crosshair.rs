use crate::VertexP;

pub(super) const fn vertices(size: f32) -> [VertexP; 4] {
    [
        VertexP {
            position: [0.0, -size, 0.0],
        },
        VertexP {
            position: [0.0, size, 0.0],
        },
        VertexP {
            position: [-size, 0.0, 0.0],
        },
        VertexP {
            position: [size, 0.0, 0.0],
        },
    ]
}

pub(super) const fn indices() -> [u32; 4] {
    [0, 1, 2, 3]
}
