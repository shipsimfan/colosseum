use crate::render::{
    FrameIndex, Pipeline, SecondaryCommandBuffer,
    frame_graph::{FrameGraphResources, UiCompositeNode},
};
use alexandria::gpu::VulkanPipelineBindPoint;
use colosseum_ecs::{Res, ResMut};

impl UiCompositeNode {
    /// Sharpen, apply dithering, and quantize an image
    pub(in crate::render::frame_graph::nodes::ui_composite) fn system(
        self: Res<Self>,
        pipeline: Res<Pipeline<UiCompositeNode>>,
        frame_index: Res<FrameIndex>,
        resources: Res<FrameGraphResources>,
        mut command_buffer: ResMut<SecondaryCommandBuffer<Self>>,
    ) {
        let cmd_buffer = &mut command_buffer[&frame_index];

        // Bind the pipeline for the quantization pass
        pipeline.bind(cmd_buffer);

        // Bind the descriptor set for the input image
        cmd_buffer.cmd_bind_descriptor_set(
            VulkanPipelineBindPoint::Graphics,
            pipeline.layout(),
            0,
            resources.descriptor_set(self.descriptor_set, &frame_index),
        );

        // Perform the draw
        cmd_buffer.cmd_draw(3, 1, 0, 0);
    }
}
