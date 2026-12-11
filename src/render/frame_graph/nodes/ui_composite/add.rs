use crate::{
    Result,
    render::{
        PostProcessDsl, Samplers,
        frame_graph::{
            FrameGraphBuilder, FrameGraphResourceId, FrameGraphResourceUsage, UiCompositeNode,
        },
    },
};

impl UiCompositeNode {
    /// Add a new [`UiCompositeNode`] to the frame graph
    pub fn add(
        input: FrameGraphResourceId,
        output: FrameGraphResourceId,
        samplers: &Samplers,
        builder: &mut FrameGraphBuilder,
    ) -> Result<()> {
        let descriptor_set =
            builder.create_descriptor_set::<PostProcessDsl, _>("UI Composite Descriptor Set");

        builder.access(
            input,
            FrameGraphResourceUsage::SampledImage {
                descriptor_set,
                binding: 0,
                sampler: samplers.linear(),
            },
        );
        builder.access(output, FrameGraphResourceUsage::ColorAttachment);

        builder.add_node(UiCompositeNode { descriptor_set }, true)
    }
}
