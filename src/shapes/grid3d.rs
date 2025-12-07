use crate::VertexP;

pub(super) fn vertices(size: i32, spacing: f32) -> Vec<VertexP> {
    let mut vertices = Vec::new();

    for i in -size..=size {
        let x = i as f32 * spacing;
        let z = i as f32 * spacing;

        vertices.push(VertexP {
            position: [-size as f32 * spacing, 0.0, z],
        });
        vertices.push(VertexP {
            position: [size as f32 * spacing, 0.0, z],
        });

        vertices.push(VertexP {
            position: [x, 0.0, -size as f32 * spacing],
        });
        vertices.push(VertexP {
            position: [x, 0.0, size as f32 * spacing],
        });
    }

    vertices
}
