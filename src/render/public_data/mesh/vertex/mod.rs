use alexandria::math::{Color3u, Linear, Vector2f, Vector3f};

mod descriptors;
mod from;
mod get;
mod new;
mod set;

/// A vertex in a mesh
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vertex {
    /// The position of the vertex
    position: Vector3f,

    /// The color of the vertex
    color: Color3u<Linear>,

    /// The UV position of the vertex
    uv: Vector2f,

    /// The normal of the vertex
    normal: Vector3f,
}
