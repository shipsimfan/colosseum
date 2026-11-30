use crate::render::Assets;
use alexandria::gpu::{
    VulkanAccessFlag, VulkanCommandBuffer, VulkanImageAspectFlag, VulkanImageLayout,
    VulkanImageMemoryBarrier, VulkanPipelineStageFlag, VulkanSemaphore,
};

impl Assets {
    /// Inserts pipeline barriers for all transferred textures
    pub(in crate::render) fn insert_texture_barriers(
        &mut self,
        cmd_buffer: &mut VulkanCommandBuffer,
    ) -> Option<(&VulkanSemaphore, u64)> {
        if self.gpu_transfer_queue.texture_semaphore().is_none()
            || self.transferred_textures.is_empty()
        {
            return None;
        }

        let mut max_value = 0;
        for (texture, semaphore_value) in self.transferred_textures.drain(..) {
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

            max_value = max_value.max(semaphore_value);
        }

        Some((
            self.gpu_transfer_queue.texture_semaphore().unwrap(),
            max_value,
        ))
    }
}
