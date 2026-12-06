use crate::render::Vertex;
use alexandria::math::{Color3u, Linear, Vector2f, Vector3f};

impl Vertex {
    /// Get the position of the vertex
    pub fn position(&self) -> Vector3f {
        self.position
    }

    /// Get the x coordinate of the vertex
    pub fn x(&self) -> f32 {
        self.position.x
    }

    /// Get the y coordinate of the vertex
    pub fn y(&self) -> f32 {
        self.position.y
    }

    /// Get the z coordinate of the vertex
    pub fn z(&self) -> f32 {
        self.position.z
    }

    /// Get the color of the vertex
    pub fn color(&self) -> Color3u<Linear> {
        self.color
    }

    /// Get the red component of the vertex color
    pub fn r(&self) -> u8 {
        self.color.r
    }

    /// Get the green component of the vertex color
    pub fn g(&self) -> u8 {
        self.color.g
    }

    /// Get the blue component of the vertex color
    pub fn b(&self) -> u8 {
        self.color.b
    }

    /// Get the UV coordinates of the vertex
    pub fn uv(&self) -> Vector2f {
        self.uv
    }

    /// Get the x component of the UV coordinates
    pub fn u(&self) -> f32 {
        self.uv.x
    }

    /// Get the y component of the UV coordinates
    pub fn v(&self) -> f32 {
        self.uv.y
    }

    /// Get the normal of the vertex
    pub fn normal(&self) -> Vector3f {
        self.normal
    }

    /// Get the x component of the normal
    pub fn nx(&self) -> f32 {
        self.normal.x
    }

    /// Get the y component of the normal
    pub fn ny(&self) -> f32 {
        self.normal.y
    }

    /// Get the z component of the normal
    pub fn nz(&self) -> f32 {
        self.normal.z
    }
}
