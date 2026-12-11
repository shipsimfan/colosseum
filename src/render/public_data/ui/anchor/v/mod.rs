/// Vertical anchor points for UI elements
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VAnchor {
    /// Anchor to the top side
    Top,

    /// Anchor to the center
    #[default]
    Center,

    /// Anchor to the bottom side
    Bottom,
}
