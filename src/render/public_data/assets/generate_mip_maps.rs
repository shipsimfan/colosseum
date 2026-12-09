use crate::{
    Result,
    render::{Assets, FrameIndex, MipMapCommandBuffer, RenderQueue, Texture},
};
use alexandria::{
    gpu::{
        VK_QUEUE_FAMILY_IGNORED, VulkanAccessFlag, VulkanCommandBuffer,
        VulkanCommandBufferSubmitInfo, VulkanFilter, VulkanImageAspectFlag, VulkanImageBlit,
        VulkanImageLayout, VulkanImageMemoryBarrier, VulkanPipelineStageFlag,
        VulkanSemaphoreSubmitInfo, VulkanSubmitInfo,
    },
    math::Vector3i,
};
use colosseum_core::new_error;
use colosseum_ecs::{Res, ResMut};

impl Assets {
    /// Queue the commands to generate mip-maps for all queued textures
    pub(in crate::render) fn generate_mip_maps(
        mut self: ResMut<Self>,
        mut command_buffer: ResMut<MipMapCommandBuffer>,
        mut queue: ResMut<RenderQueue>,
        frame_index: Res<FrameIndex>,
    ) -> Result<()> {
        if self.mip_map_textures.is_empty() {
            return Ok(());
        }

        let cmd_buffer = &mut command_buffer[&frame_index];
        cmd_buffer.begin(None).map_err(|error| {
            new_error!("unable to begin the mip map command buffer - {}", error)
        })?;

        let mut max_transfer_semaphore_value = 0;
        let mut max_mip_map_semaphore_value = 0;
        for &(texture, transfer_semaphore_value, mip_map_semaphore_value) in &self.mip_map_textures
        {
            max_transfer_semaphore_value =
                max_transfer_semaphore_value.max(transfer_semaphore_value);
            max_mip_map_semaphore_value = max_mip_map_semaphore_value.max(mip_map_semaphore_value);

            generate_mip_maps_for_texture(
                &self.textures[texture],
                cmd_buffer,
                self.gpu_transfer_queue.src_queue_family_index(),
                self.gpu_transfer_queue.dst_queue_family_index(),
            );
        }
        self.mip_map_textures.clear();

        cmd_buffer
            .end()
            .map_err(|error| new_error!("unable to end the mip map command buffer - {}", error))?;

        queue
            .submit(
                &[VulkanSubmitInfo::new(
                    0,
                    &[VulkanSemaphoreSubmitInfo::new(
                        self.gpu_transfer_queue.texture_semaphore(),
                        max_transfer_semaphore_value,
                        VulkanPipelineStageFlag::AllTransfer,
                        0,
                        None,
                    )],
                    &[VulkanCommandBufferSubmitInfo::new(cmd_buffer, 0)],
                    &[VulkanSemaphoreSubmitInfo::new(
                        &self.mip_map_semaphore,
                        max_mip_map_semaphore_value,
                        VulkanPipelineStageFlag::AllTransfer,
                        0,
                        None,
                    )],
                )],
                None,
            )
            .map_err(|error| new_error!("unable to submit mip-map generation - {}", error))
    }
}

/// Generate the mip maps for a single texture
fn generate_mip_maps_for_texture(
    texture: &Texture,
    cmd_buffer: &mut VulkanCommandBuffer,
    src_queue_family: u32,
    dst_queue_family: u32,
) {
    // Insert the initial barrier for the first mip level
    let (src_stage_mask, src_access_mask) = if src_queue_family == VK_QUEUE_FAMILY_IGNORED {
        (
            VulkanPipelineStageFlag::AllTransfer,
            VulkanAccessFlag::TransferWrite,
        )
    } else {
        (VulkanPipelineStageFlag::None, VulkanAccessFlag::None)
    };
    cmd_buffer.cmd_pipeline_barrier2(
        0,
        &[],
        &[],
        &[VulkanImageMemoryBarrier::new(
            src_stage_mask,
            src_access_mask,
            VulkanPipelineStageFlag::AllTransfer,
            VulkanAccessFlag::TransferRead,
            VulkanImageLayout::TransferDstOptimal,
            VulkanImageLayout::TransferSrcOptimal,
            src_queue_family,
            dst_queue_family,
            texture.image(),
            VulkanImageAspectFlag::Color,
            0,
            1,
            0,
            1,
        )],
    );

    let mut source_size = texture.size();
    for level in 1..texture.mip_levels() {
        // Transtion destination mip level from undefined to transfer destination layout
        cmd_buffer.cmd_pipeline_barrier2(
            0,
            &[],
            &[],
            &[VulkanImageMemoryBarrier::new(
                VulkanPipelineStageFlag::None,
                VulkanAccessFlag::None,
                VulkanPipelineStageFlag::AllTransfer,
                VulkanAccessFlag::TransferWrite,
                VulkanImageLayout::Undefined,
                VulkanImageLayout::TransferDstOptimal,
                VK_QUEUE_FAMILY_IGNORED,
                VK_QUEUE_FAMILY_IGNORED,
                texture.image(),
                VulkanImageAspectFlag::Color,
                level,
                1,
                0,
                1,
            )],
        );

        // Blit from the previous mip level to the current mip level
        let destination_size = source_size / 2;
        cmd_buffer.cmd_blit_image(
            texture.image(),
            VulkanImageLayout::TransferSrcOptimal,
            texture.image(),
            VulkanImageLayout::TransferDstOptimal,
            &[VulkanImageBlit::new(
                VulkanImageAspectFlag::Color,
                level - 1,
                0,
                1,
                [
                    Vector3i::ZERO,
                    Vector3i::new(source_size.x as _, source_size.y as _, 1),
                ],
                VulkanImageAspectFlag::Color,
                level,
                0,
                1,
                [
                    Vector3i::ZERO,
                    Vector3i::new(destination_size.x as _, destination_size.y as _, 1),
                ],
            )],
            VulkanFilter::Linear,
        );

        source_size = destination_size;

        // Transition the current mip level from transfer destination to transfer source layout
        cmd_buffer.cmd_pipeline_barrier2(
            0,
            &[],
            &[],
            &[VulkanImageMemoryBarrier::new(
                VulkanPipelineStageFlag::AllTransfer,
                VulkanAccessFlag::TransferWrite,
                VulkanPipelineStageFlag::AllTransfer,
                VulkanAccessFlag::TransferRead,
                VulkanImageLayout::TransferDstOptimal,
                VulkanImageLayout::TransferSrcOptimal,
                VK_QUEUE_FAMILY_IGNORED,
                VK_QUEUE_FAMILY_IGNORED,
                texture.image(),
                VulkanImageAspectFlag::Color,
                level,
                1,
                0,
                1,
            )],
        );
    }

    // Transition from transfer source to shader read layout
    cmd_buffer.cmd_pipeline_barrier2(
        0,
        &[],
        &[],
        &[VulkanImageMemoryBarrier::new(
            VulkanPipelineStageFlag::AllTransfer,
            VulkanAccessFlag::TransferRead,
            VulkanPipelineStageFlag::FragmentShader,
            VulkanAccessFlag::ShaderRead,
            VulkanImageLayout::TransferSrcOptimal,
            VulkanImageLayout::ShaderReadOnlyOptimal,
            VK_QUEUE_FAMILY_IGNORED,
            VK_QUEUE_FAMILY_IGNORED,
            texture.image(),
            VulkanImageAspectFlag::Color,
            0,
            texture.mip_levels(),
            0,
            1,
        )],
    );
}
