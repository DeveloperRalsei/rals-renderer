use crate::VertexPNT;

pub(super) const fn vertices(w: f32, h: f32, d: f32) -> [VertexPNT; 24] {
    let hw = w * 0.5;
    let hh = h * 0.5;
    let hd = d * 0.5;

    [
        // front (+Z)
        VertexPNT {
            position: [-hw, -hh, hd],
            tex_coords: [0.0, 0.0],
            normal: [0.0, 0.0, 1.0],
        },
        VertexPNT {
            position: [hw, -hh, hd],
            tex_coords: [1.0, 0.0],
            normal: [0.0, 0.0, 1.0],
        },
        VertexPNT {
            position: [hw, hh, hd],
            tex_coords: [1.0, 1.0],
            normal: [0.0, 0.0, 1.0],
        },
        VertexPNT {
            position: [-hw, hh, hd],
            tex_coords: [0.0, 1.0],
            normal: [0.0, 0.0, 1.0],
        },
        // back (−Z)
        VertexPNT {
            position: [hw, -hh, -hd],
            tex_coords: [0.0, 0.0],
            normal: [0.0, 0.0, -1.0],
        },
        VertexPNT {
            position: [-hw, -hh, -hd],
            tex_coords: [1.0, 0.0],
            normal: [0.0, 0.0, -1.0],
        },
        VertexPNT {
            position: [-hw, hh, -hd],
            tex_coords: [1.0, 1.0],
            normal: [0.0, 0.0, -1.0],
        },
        VertexPNT {
            position: [hw, hh, -hd],
            tex_coords: [0.0, 1.0],
            normal: [0.0, 0.0, -1.0],
        },
        // left (−X)
        VertexPNT {
            position: [-hw, -hh, -hd],
            tex_coords: [0.0, 0.0],
            normal: [-1.0, 0.0, 0.0],
        },
        VertexPNT {
            position: [-hw, -hh, hd],
            tex_coords: [1.0, 0.0],
            normal: [-1.0, 0.0, 0.0],
        },
        VertexPNT {
            position: [-hw, hh, hd],
            tex_coords: [1.0, 1.0],
            normal: [-1.0, 0.0, 0.0],
        },
        VertexPNT {
            position: [-hw, hh, -hd],
            tex_coords: [0.0, 1.0],
            normal: [-1.0, 0.0, 0.0],
        },
        // right (+X)
        VertexPNT {
            position: [hw, -hh, hd],
            tex_coords: [0.0, 0.0],
            normal: [1.0, 0.0, 0.0],
        },
        VertexPNT {
            position: [hw, -hh, -hd],
            tex_coords: [1.0, 0.0],
            normal: [1.0, 0.0, 0.0],
        },
        VertexPNT {
            position: [hw, hh, -hd],
            tex_coords: [1.0, 1.0],
            normal: [1.0, 0.0, 0.0],
        },
        VertexPNT {
            position: [hw, hh, hd],
            tex_coords: [0.0, 1.0],
            normal: [1.0, 0.0, 0.0],
        },
        // top (+Y)
        VertexPNT {
            position: [-hw, hh, hd],
            tex_coords: [0.0, 0.0],
            normal: [0.0, 1.0, 0.0],
        },
        VertexPNT {
            position: [hw, hh, hd],
            tex_coords: [1.0, 0.0],
            normal: [0.0, 1.0, 0.0],
        },
        VertexPNT {
            position: [hw, hh, -hd],
            tex_coords: [1.0, 1.0],
            normal: [0.0, 1.0, 0.0],
        },
        VertexPNT {
            position: [-hw, hh, -hd],
            tex_coords: [0.0, 1.0],
            normal: [0.0, 1.0, 0.0],
        },
        // bottom (−Y)
        VertexPNT {
            position: [-hw, -hh, -hd],
            tex_coords: [0.0, 0.0],
            normal: [0.0, -1.0, 0.0],
        },
        VertexPNT {
            position: [hw, -hh, -hd],
            tex_coords: [1.0, 0.0],
            normal: [0.0, -1.0, 0.0],
        },
        VertexPNT {
            position: [hw, -hh, hd],
            tex_coords: [1.0, 1.0],
            normal: [0.0, -1.0, 0.0],
        },
        VertexPNT {
            position: [-hw, -hh, hd],
            tex_coords: [0.0, 1.0],
            normal: [0.0, -1.0, 0.0],
        },
    ]
}

pub(super) const fn indices() -> [u32; 36] {
    [
        0, 1, 2, /*    */ 2, 3, 0, // front
        4, 5, 6, /*    */ 6, 7, 4, // back
        8, 9, 10, /*   */ 10, 11, 8, // left
        12, 13, 14, /* */ 14, 15, 12, // right
        16, 17, 18, /* */ 18, 19, 16, // top
        20, 21, 22, /*  */ 22, 23, 20, // bottom
    ]
}
