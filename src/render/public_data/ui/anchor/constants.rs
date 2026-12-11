use crate::render::{Anchor, HAnchor, VAnchor};

impl Anchor {
    /// The top-left anchor point
    pub const TOP_LEFT: Anchor = Anchor::new(HAnchor::Left, VAnchor::Top);

    /// The top-right anchor point
    pub const TOP_RIGHT: Anchor = Anchor::new(HAnchor::Right, VAnchor::Top);

    /// The bottom-left anchor point
    pub const BOTTOM_LEFT: Anchor = Anchor::new(HAnchor::Left, VAnchor::Bottom);

    /// The bottom-right anchor point
    pub const BOTTOM_RIGHT: Anchor = Anchor::new(HAnchor::Right, VAnchor::Bottom);

    /// The center anchor point
    pub const CENTER: Anchor = Anchor::new(HAnchor::Center, VAnchor::Center);

    /// The top-center anchor point
    pub const TOP_CENTER: Anchor = Anchor::new(HAnchor::Center, VAnchor::Top);

    /// The bottom-center anchor point
    pub const BOTTOM_CENTER: Anchor = Anchor::new(HAnchor::Center, VAnchor::Bottom);

    /// The left-center anchor point
    pub const LEFT_CENTER: Anchor = Anchor::new(HAnchor::Left, VAnchor::Center);

    /// The right-center anchor point
    pub const RIGHT_CENTER: Anchor = Anchor::new(HAnchor::Right, VAnchor::Center);
}
