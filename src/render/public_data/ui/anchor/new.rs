use crate::render::{Anchor, HAnchor, VAnchor};

impl Anchor {
    /// Create a new [`Anchor`]
    pub const fn new(h: HAnchor, v: VAnchor) -> Anchor {
        Anchor { h, v }
    }
}
