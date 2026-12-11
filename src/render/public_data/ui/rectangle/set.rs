use crate::render::UiRectangle;
use alexandria::math::{Color4u, Srgb};

impl UiRectangle {
    /// Set the color of the rectangle
    pub fn set_color<C: Into<Color4u<Srgb>>>(&mut self, color: C) {
        self.color = color.into();
    }
}
