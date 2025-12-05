use crate::VertexPT;

pub(crate) const fn vertecies() -> [VertexPT; 3] {
    [
        VertexPT {
            position: [0.5, -0.5, 0.0],
            tex_coords: [1.0, 0.0],
        },
        VertexPT {
            position: [-0.5, -0.5, 0.0],
            tex_coords: [0.0, 0.0],
        },
        VertexPT {
            position: [0.0, 0.5, 0.0],
            tex_coords: [0.5, 1.0],
        },
    ]
}

pub(crate) const fn indices() -> [u32; 3] {
    [0, 1, 2]
}
