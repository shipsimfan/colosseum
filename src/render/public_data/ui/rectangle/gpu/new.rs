use crate::render::GpuUiRectangle;
use alexandria::math::{Color4u, Srgb, Vector2};

impl GpuUiRectangle {
    /// Create a new [`GpuUiRectangle`]
    pub(in crate::render::public_data::ui::rectangle) fn new(
        position: Vector2<i16>,
        size: Vector2<u16>,
        z: i16,
        color: Color4u<Srgb>,
    ) -> GpuUiRectangle {
        GpuUiRectangle {
            position,
            size,
            z,
            color,
        }
    }
}
