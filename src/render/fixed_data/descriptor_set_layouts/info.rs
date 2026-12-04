use crate::render::DescriptorSetBinding;

/// The description of a descriptor set layout
pub(in crate::render) trait DescriptorSetLayoutInfo: 'static {
    /// The name of the descriptor set layout
    const NAME: &'static str;

    /// The bindings that describe the layout of the descriptor set
    const BINDINGS: &[DescriptorSetBinding];
}
