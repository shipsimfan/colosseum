use crate::render::{Anchor, HAnchor, VAnchor};

const impl From<(HAnchor, VAnchor)> for Anchor {
    fn from((h, v): (HAnchor, VAnchor)) -> Self {
        Anchor::new(h, v)
    }
}

const impl From<(VAnchor, HAnchor)> for Anchor {
    fn from((v, h): (VAnchor, HAnchor)) -> Self {
        Anchor::new(h, v)
    }
}

const impl From<VAnchor> for Anchor {
    fn from(value: VAnchor) -> Self {
        Anchor::new(HAnchor::Center, value)
    }
}

const impl From<HAnchor> for Anchor {
    fn from(value: HAnchor) -> Self {
        Anchor::new(value, VAnchor::Center)
    }
}

const impl From<()> for Anchor {
    fn from(_: ()) -> Self {
        Anchor::new(HAnchor::Center, VAnchor::Center)
    }
}
