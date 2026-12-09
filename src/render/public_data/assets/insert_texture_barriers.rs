use crate::render::Assets;
use alexandria::gpu::{
    VK_QUEUE_FAMILY_IGNORED, VulkanAccessFlag, VulkanCommandBuffer, VulkanImageAspectFlag,
    VulkanImageLayout, VulkanImageMemoryBarrier, VulkanPipelineStageFlag, VulkanSemaphore,
};

impl Assets {
    /// Inserts pipeline barriers for all transferred textures
    ///
    /// The first element of the returned array corresponds to the texture semaphore and its value,
    /// while the second element corresponds to the mip map semaphore and its value.
    pub(in crate::render) fn insert_texture_barriers(
        &mut self,
        cmd_buffer: &mut VulkanCommandBuffer,
    ) -> [Option<(&VulkanSemaphore, u64)>; 2] {
        let mip_map_semaphore = if self.waited_mip_maps < self.completed_mip_maps {
            self.waited_mip_maps = self.completed_mip_maps;
            Some((self.mip_map_semaphore.as_ref(), self.completed_mip_maps))
        } else {
            None
        };

        if self.transferred_textures.is_empty() {
            return [None, mip_map_semaphore];
        }

        let insert_barriers =
            self.gpu_transfer_queue.dst_queue_family_index() != VK_QUEUE_FAMILY_IGNORED;

        let mut max_value = 0;
        for (texture, semaphore_value) in self.transferred_textures.drain(..) {
            if insert_barriers {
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

            max_value = max_value.max(semaphore_value);
        }

        [
            Some((self.gpu_transfer_queue.texture_semaphore(), max_value)),
            mip_map_semaphore,
        ]
    }
}
