use crate::render::{Anchor, UiElement};
use alexandria::math::Vector2;

impl UiElement {
    /// Create a new [`UiElement`]
    pub fn new<P: Into<Vector2<i16>>, S: Into<Vector2<u16>>, A: Into<Anchor>, W: Into<Anchor>>(
        position: P,
        size: S,
        z: i16,
        anchor: A,
        window_anchor: W,
    ) -> UiElement {
        UiElement {
            position: position.into(),
            size: size.into(),
            z,
            anchor: anchor.into(),
            window_anchor: window_anchor.into(),
        }
    }
}
