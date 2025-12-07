use crate::VertexP;

pub(super) fn vertices(size: i32, spacing: f32) -> Vec<VertexP> {
    let mut vertices = Vec::new();

    for i in -size..=size {
        let x = i as f32 * spacing;
        let y = i as f32 * spacing;

        vertices.push(VertexP {
            position: [size as f32 * spacing, y, 0.0],
        });
        vertices.push(VertexP {
            position: [-size as f32 * spacing, y, 0.0],
        });

        vertices.push(VertexP {
            position: [x, -size as f32 * spacing, 0.0],
        });
        vertices.push(VertexP {
            position: [x, size as f32 * spacing, 0.0],
        });
    }

    vertices
}
