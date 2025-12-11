use crate::VertexPNT;
use std::f32::consts::PI;

/// resolution
pub(super) fn vertices(resolution: usize, radius: f32) -> Vec<VertexPNT> {
    let mut vertices = Vec::with_capacity((resolution + 1).pow(2));

    for lat in 0..=resolution {
        let lat = lat as f32;
        let phi = (lat / resolution as f32) * PI; // 0..pi

        for lon in 0..=resolution {
            let lon = lon as f32;
            let theta = (lon / resolution as f32) * PI * 2.0; // 0..2pi

            let x = radius * phi.sin() * theta.cos();
            let y = radius * phi.cos();
            let z = radius * phi.sin() * theta.sin();

            // Normals = normalize(position)
            let nx = x / radius;
            let ny = y / radius;
            let nz = z / radius;

            // UV Coords
            let u = lon / resolution as f32;
            let v = -(lat / resolution as f32);

            vertices.push(VertexPNT {
                position: [x, y, z],
                normal: [nx, ny, nz],
                tex_coords: [u, v],
            })
        }
    }

    vertices
}

pub(super) fn indices(resolution: usize) -> Vec<u32> {
    let mut indices = Vec::with_capacity(resolution.pow(2) * 6);

    for lat in 0..resolution {
        for lon in 0..resolution {
            let a = (lat * (resolution + 1) + lon) as u32;
            let b = a + 1;
            let c = a + (resolution as u32 + 1);
            let d = c + 1;

            // Triangle 1
            indices.push(a);
            indices.push(b);
            indices.push(c);

            // Triangle 2
            indices.push(b);
            indices.push(d);
            indices.push(c);
        }
    }

    indices
}
