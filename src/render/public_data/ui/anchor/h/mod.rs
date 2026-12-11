/// Horizontal anchor points for UI elements
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HAnchor {
    /// Anchor to the left side
    Left,

    /// Anchor to the center
    #[default]
    Center,

    /// Anchor to the right side
    Right,
}
