use crate::render::Vertex;

impl From<parthenon::Vertex> for Vertex {
    fn from(vertex: parthenon::Vertex) -> Self {
        Vertex {
            position: vertex.position,
            color: vertex.color,
            uv: vertex.uv,
            normal: vertex.normal,
        }
    }
}
