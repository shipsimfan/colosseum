use crate::render::{Anchor, UiElement};
use alexandria::math::Vector2;

impl UiElement {
    /// Set the position of the UI element
    pub fn set_position<V: Into<Vector2<i16>>>(&mut self, position: V) {
        self.position = position.into();
    }

    /// Set the size of the UI element
    pub fn set_size<V: Into<Vector2<u16>>>(&mut self, size: V) {
        self.size = size.into();
    }

    /// Set the anchor of the UI element
    pub fn set_anchor<A: Into<Anchor>>(&mut self, anchor: A) {
        self.anchor = anchor.into();
    }

    /// Set the window anchor of the UI element
    pub fn set_window_anchor<A: Into<Anchor>>(&mut self, window_anchor: A) {
        self.window_anchor = window_anchor.into();
    }
}
