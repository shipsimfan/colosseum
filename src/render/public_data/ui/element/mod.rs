use crate::render::Anchor;
use alexandria::math::Vector2;

mod new;
mod set;

/// A description of a UI element's layout
pub struct UiElement {
    /// The position of the UI element, relative to the two anchors
    pub position: Vector2<i16>,

    /// The size of the UI element
    pub size: Vector2<u16>,

    /// The z-level of the UI element
    pub z: i16,

    /// The anchor point on the UI element
    pub anchor: Anchor,

    /// The anchor on the window that the UI element's anchor is relative to
    pub window_anchor: Anchor,
}
