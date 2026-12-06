use crate::render::Vertex;
use alexandria::math::{Color3u, Linear, Vector2f, Vector3f};

impl Vertex {
    /// Create a new [`Vertex`]
    pub const fn new<
        Position: [const] Into<Vector3f>,
        Color: [const] Into<Color3u<Linear>>,
        UV: [const] Into<Vector2f>,
        Normal: [const] Into<Vector3f>,
    >(
        position: Position,
        color: Color,
        uv: UV,
        normal: Normal,
    ) -> Vertex {
        Vertex {
            position: position.into(),
            color: color.into(),
            uv: uv.into(),
            normal: normal.into(),
        }
    }
}
