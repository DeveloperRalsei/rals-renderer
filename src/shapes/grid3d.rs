use crate::VertexPN;

pub(super) fn vertices(size: i32, spacing: f32) -> Vec<VertexPN> {
    let mut vertices = Vec::new();

    for i in -size..=size {
        let x = i as f32 * spacing;
        let z = i as f32 * spacing;
        let normal = [0.0, 1.0, 0.0];

        vertices.push(VertexPN {
            position: [-size as f32 * spacing, 0.0, z],
            normal,
        });
        vertices.push(VertexPN {
            position: [size as f32 * spacing, 0.0, z],
            normal,
        });

        vertices.push(VertexPN {
            position: [x, 0.0, -size as f32 * spacing],
            normal,
        });
        vertices.push(VertexPN {
            position: [x, 0.0, size as f32 * spacing],
            normal,
        });
    }

    vertices
}
