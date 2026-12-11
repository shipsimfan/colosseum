use crate::render::public_data::ui::layout_engine::LayoutEngine;
use alexandria::math::Vector2;

impl LayoutEngine {
    /// Create a new [`LayoutEngine`]
    pub(in crate::render::public_data) fn new() -> LayoutEngine {
        LayoutEngine {
            scaled_size: Vector2::ZERO,
        }
    }
}
