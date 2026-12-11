use alexandria::math::Vector2;

mod anchor;
mod element;
mod layout_engine;
mod rectangle;

pub use anchor::*;
pub use element::*;
pub use rectangle::*;

/// The target UI size for layout calculations
pub const UI_SIZE: Vector2<i16> = Vector2::new(1920, 1080);
