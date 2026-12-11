use alexandria::math::{Color4u, Srgb, Vector2};

mod new;

/// The GPU representation of a UI rectangle
#[repr(C, align(16))]
pub(in crate::render) struct GpuUiRectangle {
    /// The position of the rectangle
    position: Vector2<i16>,

    /// The size of the rectangle
    size: Vector2<u16>,

    /// The z-level of the rectangle
    z: i16,

    /// The color of the rectangle
    color: Color4u<Srgb>,
}
