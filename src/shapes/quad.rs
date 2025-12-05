use crate::VertexPT;

pub(crate) const fn vertecies(width: f32, height: f32) -> [VertexPT; 4] {
    [
        VertexPT {
            position: [width * -0.5, height * 0.5, 0.0],
            tex_coords: [0.0, 1.0],
        },
        VertexPT {
            position: [width * 0.5, height * 0.5, 0.0],
            tex_coords: [1.0, 1.0],
        },
        VertexPT {
            position: [width * -0.5, height * -0.5, 0.0],
            tex_coords: [0.0, 0.0],
        },
        VertexPT {
            position: [width * 0.5, height * -0.5, 0.0],
            tex_coords: [1.0, 0.0],
        },
    ]
}

pub(crate) const fn indices() -> [u32; 6] {
    [
        0, 1, 2, //
        2, 3, 1,
    ]
}
