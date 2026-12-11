use alexandria::math::{Color4u, Srgb};

mod gpu;

mod new;
mod set;
mod system;

pub(in crate::render) use gpu::*;

/// A rendered rectangle in the UI
pub struct UiRectangle {
    /// The color of the rectangle
    pub color: Color4u<Srgb>,
}
