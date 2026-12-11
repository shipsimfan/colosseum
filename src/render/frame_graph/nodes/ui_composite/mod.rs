mod add;
mod create_resources;
mod node;
mod system;

/// Composites the UI elements onto the final image
#[derive(Debug)]
pub(in crate::render::frame_graph) struct UiCompositeNode {
    /// The index of the descriptor set used for the input image
    descriptor_set: usize,
}
