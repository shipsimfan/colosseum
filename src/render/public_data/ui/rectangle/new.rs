use crate::render::UiRectangle;
use alexandria::math::{Color4u, Srgb};

impl UiRectangle {
    /// Create a new [`UiRectangle`]
    pub fn new<C: Into<Color4u<Srgb>>>(color: C) -> UiRectangle {
        UiRectangle {
            color: color.into(),
        }
    }
}
