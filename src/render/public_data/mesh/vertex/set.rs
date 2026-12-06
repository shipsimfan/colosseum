use crate::render::Vertex;
use alexandria::math::{Color3u, Linear, Vector2f, Vector3f};

impl Vertex {
    /// Set the position of the vertex
    pub fn set_position<Position: Into<Vector3f>>(&mut self, position: Position) {
        self.position = position.into();
    }

    /// Set the x coordinate of the vertex
    pub fn set_x(&mut self, x: f32) {
        self.position.x = x;
    }

    /// Set the y coordinate of the vertex
    pub fn set_y(&mut self, y: f32) {
        self.position.y = y;
    }

    /// Set the z coordinate of the vertex
    pub fn set_z(&mut self, z: f32) {
        self.position.z = z;
    }

    /// Set the color of the vertex
    pub fn set_color<Color: Into<Color3u<Linear>>>(&mut self, color: Color) {
        self.color = color.into();
    }

    /// Set the red component of the vertex color
    pub fn set_r(&mut self, r: u8) {
        self.color.r = r;
    }

    /// Set the green component of the vertex color
    pub fn set_g(&mut self, g: u8) {
        self.color.g = g;
    }

    /// Set the blue component of the vertex color
    pub fn set_b(&mut self, b: u8) {
        self.color.b = b;
    }

    /// Set the UV coordinates of the vertex
    pub fn set_uv<UV: Into<Vector2f>>(&mut self, uv: UV) {
        self.uv = uv.into();
    }

    /// Set the x component of the UV coordinates
    pub fn set_u(&mut self, u: f32) {
        self.uv.x = u;
    }

    /// Set the y component of the UV coordinates
    pub fn set_v(&mut self, v: f32) {
        self.uv.y = v;
    }

    /// Set the normal of the vertex
    pub fn set_normal<Normal: Into<Vector3f>>(&mut self, normal: Normal) {
        self.normal = normal.into();
    }

    /// Set the x component of the normal
    pub fn set_normal_x(&mut self, x: f32) {
        self.normal.x = x;
    }

    /// Set the y component of the normal   
    pub fn set_normal_y(&mut self, y: f32) {
        self.normal.y = y;
    }

    /// Set the z component of the normal
    pub fn set_normal_z(&mut self, z: f32) {
        self.normal.z = z;
    }
}
