mod h;
mod v;

mod constants;
mod from;
mod new;

pub use h::*;
pub use v::*;

/// A combination of horizontal and vertical anchor points for a UI element
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Anchor {
    /// The horizontal anchor point
    pub h: HAnchor,

    /// The vertical anchor point
    pub v: VAnchor,
}
