use crate::VertexPT;

pub(crate) const DATA: &[VertexPT] = &[
    // front (z = +0.5)
    VertexPT {
        position: [-0.5, -0.5, 0.5],
        tex_coords: [0.0, 0.0],
    },
    VertexPT {
        position: [0.5, -0.5, 0.5],
        tex_coords: [1.0, 0.0],
    },
    VertexPT {
        position: [0.5, 0.5, 0.5],
        tex_coords: [1.0, 1.0],
    },
    VertexPT {
        position: [-0.5, 0.5, 0.5],
        tex_coords: [0.0, 1.0],
    },
    // back (z = -0.5)
    VertexPT {
        position: [0.5, -0.5, -0.5],
        tex_coords: [0.0, 0.0],
    },
    VertexPT {
        position: [-0.5, -0.5, -0.5],
        tex_coords: [1.0, 0.0],
    },
    VertexPT {
        position: [-0.5, 0.5, -0.5],
        tex_coords: [1.0, 1.0],
    },
    VertexPT {
        position: [0.5, 0.5, -0.5],
        tex_coords: [0.0, 1.0],
    },
    // left (x = -0.5)
    VertexPT {
        position: [-0.5, -0.5, -0.5],
        tex_coords: [0.0, 0.0],
    },
    VertexPT {
        position: [-0.5, -0.5, 0.5],
        tex_coords: [1.0, 0.0],
    },
    VertexPT {
        position: [-0.5, 0.5, 0.5],
        tex_coords: [1.0, 1.0],
    },
    VertexPT {
        position: [-0.5, 0.5, -0.5],
        tex_coords: [0.0, 1.0],
    },
    // right (x = +0.5)
    VertexPT {
        position: [0.5, -0.5, 0.5],
        tex_coords: [0.0, 0.0],
    },
    VertexPT {
        position: [0.5, -0.5, -0.5],
        tex_coords: [1.0, 0.0],
    },
    VertexPT {
        position: [0.5, 0.5, -0.5],
        tex_coords: [1.0, 1.0],
    },
    VertexPT {
        position: [0.5, 0.5, 0.5],
        tex_coords: [0.0, 1.0],
    },
    // top (y = +0.5)
    VertexPT {
        position: [-0.5, 0.5, 0.5],
        tex_coords: [0.0, 0.0],
    },
    VertexPT {
        position: [0.5, 0.5, 0.5],
        tex_coords: [1.0, 0.0],
    },
    VertexPT {
        position: [0.5, 0.5, -0.5],
        tex_coords: [1.0, 1.0],
    },
    VertexPT {
        position: [-0.5, 0.5, -0.5],
        tex_coords: [0.0, 1.0],
    },
    // bottom (y = -0.5)
    VertexPT {
        position: [-0.5, -0.5, -0.5],
        tex_coords: [0.0, 0.0],
    },
    VertexPT {
        position: [0.5, -0.5, -0.5],
        tex_coords: [1.0, 0.0],
    },
    VertexPT {
        position: [0.5, -0.5, 0.5],
        tex_coords: [1.0, 1.0],
    },
    VertexPT {
        position: [-0.5, -0.5, 0.5],
        tex_coords: [0.0, 1.0],
    },
];

pub(crate) const INDICES: [u32; 36] = [
    0, 1, 2, /*    */ 2, 3, 0, // front
    4, 5, 6, /*    */ 6, 7, 4, // back
    8, 9, 10, /*   */ 10, 11, 8, // left
    12, 13, 14, /* */ 14, 15, 12, // right
    16, 17, 18, /* */ 18, 19, 16, // top
    20, 21, 22, /*  */ 22, 23, 20,
];
