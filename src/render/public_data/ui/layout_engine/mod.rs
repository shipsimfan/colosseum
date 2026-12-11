use alexandria::math::Vector2;

mod new;
mod system;

/// The information required to layout elements in the UI
pub(in crate::render) struct LayoutEngine {
    /// The scaled size of the window
    scaled_size: Vector2<u16>,
}
