use crate::render::Assets;
use alexandria::gpu::{
    VulkanAccessFlag, VulkanCommandBuffer, VulkanImageAspectFlag, VulkanImageLayout,
    VulkanImageMemoryBarrier, VulkanPipelineStageFlag,
};

impl Assets {
    /// Inserts pipeline barriers for all transferred textures
    pub(in crate::render) fn insert_texture_barriers(
        &mut self,
        cmd_buffer: &mut VulkanCommandBuffer,
    ) {
        for texture in self.transferred_textures.drain(..) {
            cmd_buffer.cmd_pipeline_barrier2(
                0,
                &[],
                &[],
                &[VulkanImageMemoryBarrier::new(
                    VulkanPipelineStageFlag::None,
                    VulkanAccessFlag::None,
                    VulkanPipelineStageFlag::FragmentShader,
                    VulkanAccessFlag::ShaderRead,
                    VulkanImageLayout::TransferDstOptimal,
                    VulkanImageLayout::ShaderReadOnlyOptimal,
                    self.gpu_transfer_queue.src_queue_family_index(),
                    self.gpu_transfer_queue.dst_queue_family_index(),
                    self.textures[texture].image(),
                    VulkanImageAspectFlag::Color,
                    0,
                    1,
                    0,
                    1,
                )],
            );
        }
    }
}
