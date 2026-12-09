use crate::{
    Result,
    render::{Mesh, RenderGpuTransferQueue, Texture, Vertex, transfer::GpuTransferCommand},
};
use alexandria::{
    gpu::{
        VK_QUEUE_FAMILY_IGNORED, VulkanAccessFlag, VulkanBuffer, VulkanBufferCopy,
        VulkanBufferImageCopy, VulkanCommandBuffer, VulkanCommandBufferSubmitInfo, VulkanFence,
        VulkanImage, VulkanImageAspectFlag, VulkanImageLayout, VulkanImageMemoryBarrier,
        VulkanPipelineStageFlag, VulkanQueue, VulkanResult, VulkanSemaphore,
        VulkanSemaphoreSubmitInfo, VulkanSubmitInfo,
    },
    math::{Color4u, Srgb, Vector2u},
};
use colosseum_core::new_error;
use mosaic::Image4;

impl RenderGpuTransferQueue {
    /// Handle a single command from the transfer queue, returning `true` if a command was handled
    pub fn handle_command(&mut self, queue: &mut VulkanQueue, block: bool) -> Result<bool> {
        let command = if block {
            match self.receiver.recv() {
                Ok(command) => command,
                Err(_) => return Ok(false),
            }
        } else {
            match self.receiver.try_recv() {
                Ok(command) => command,
                Err(_) => return Ok(false),
            }
        };

        match command {
            GpuTransferCommand::Mesh { mesh, sender } => {
                self.transfer_mesh(&mesh, queue)?;
                sender.send(mesh)?;
            }
            GpuTransferCommand::Texture {
                image,
                texture,
                generate_mipmaps,
                sender,
            } => {
                self.transfer_texture(&image, &texture, generate_mipmaps, queue)?;
                sender.send((texture, self.texture_semaphore_value))?;
            }
        }

        Ok(true)
    }

    /// Transfer a mesh to the GPU
    pub(in crate::render::transfer::render) fn transfer_mesh(
        &mut self,
        mesh: &Mesh,
        queue: &mut VulkanQueue,
    ) -> Result<()> {
        let command_buffer = &mut self.command_pool[self.command_buffer_id];

        let vertices_size = mesh.vertices().len() * std::mem::size_of::<Vertex>();
        let indices_size = mesh.indices().len() * 3 * std::mem::size_of::<u32>();
        let size = vertices_size + indices_size;
        self.staging_buffer.resize(size)?;

        self.staging_buffer.set(mesh.vertices(), 0)?;
        let staging_buffer = self.staging_buffer.set(mesh.indices(), vertices_size)?;

        copy_buffers(
            command_buffer,
            queue,
            &mut self.fence,
            [
                (
                    staging_buffer,
                    mesh.vertex_buffer(),
                    0,
                    0,
                    vertices_size as _,
                ),
                (
                    staging_buffer,
                    mesh.index_buffer(),
                    vertices_size as _,
                    0,
                    indices_size as _,
                ),
            ],
        )
    }

    /// Transfer a texture to the GPU
    pub(in crate::render::transfer::render) fn transfer_texture(
        &mut self,
        image: &Image4,
        texture: &Texture,
        generate_mipmaps: bool,
        queue: &mut VulkanQueue,
    ) -> Result<()> {
        let command_buffer = &mut self.command_pool[self.command_buffer_id];

        let image_size = image.pixels().len() * std::mem::size_of::<Color4u<Srgb>>();
        self.staging_buffer.resize(image_size)?;

        let staging_buffer = self.staging_buffer.set(image.pixels(), 0)?;

        copy_image(
            command_buffer,
            queue,
            &mut self.fence,
            staging_buffer,
            texture.image(),
            (image.width() as u32, image.height() as u32),
            self.source_queue_family,
            self.destination_queue_family,
            generate_mipmaps,
            &self.texture_semaphore,
            &mut self.texture_semaphore_value,
        )
    }
}

/// Perform the buffer copy operations on the GPU
fn copy_buffers<const N: usize>(
    command_buffer: &mut VulkanCommandBuffer,
    queue: &mut VulkanQueue,
    fence: &mut VulkanFence,
    buffers: [(&VulkanBuffer, &VulkanBuffer, u64, u64, u64); N],
) -> Result<()> {
    // Recored the copy commands
    command_buffer
        .begin(None)
        .map_err(|error| new_error!("unable to begin transfer command buffer - {}", error))?;
    for (src, dst, src_offset, dst_offset, size) in buffers {
        command_buffer.cmd_copy_buffer(
            src,
            dst,
            &[VulkanBufferCopy::new(src_offset, dst_offset, size)],
        );
    }
    command_buffer
        .end()
        .map_err(|error| new_error!("unable to end transfer command buffer - {}", error))?;

    // Submit the copy commands
    queue
        .submit(
            &[VulkanSubmitInfo::new(
                0,
                &[],
                &[VulkanCommandBufferSubmitInfo::new(command_buffer, 0)],
                &[],
            )],
            Some(fence),
        )
        .map_err(|error| new_error!("unable to submit transfer command buffer - {}", error))?;

    // Wait for the copy commands to complete
    assert_eq!(
        fence
            .wait(u64::MAX)
            .map_err(|error| new_error!("unable to wait for transfer fence - {}", error))?,
        VulkanResult::VkSuccess
    );
    fence
        .reset()
        .map_err(|error| new_error!("unable to reset transfer fence - {}", error))
}

/// Perform the image copy operation on the GPU
fn copy_image<S: Into<Vector2u>>(
    command_buffer: &mut VulkanCommandBuffer,
    queue: &mut VulkanQueue,
    fence: &mut VulkanFence,
    src: &VulkanBuffer,
    dst: &VulkanImage,
    size: S,
    source_queue_family: u32,
    destination_queue_family: u32,
    generate_mipmaps: bool,
    timeline_semaphore: &VulkanSemaphore,
    timeline_semaphore_value: &mut u64,
) -> Result<()> {
    // Start the command buffer
    command_buffer
        .begin(None)
        .map_err(|error| new_error!("unable to begin transfer command buffer - {}", error))?;

    // Transition the destination image to the transfer destination layout
    command_buffer.cmd_pipeline_barrier2(
        0,
        &[],
        &[],
        &[VulkanImageMemoryBarrier::new(
            VulkanPipelineStageFlag::TopOfPipe,
            VulkanAccessFlag::None,
            VulkanPipelineStageFlag::AllTransfer,
            VulkanAccessFlag::TransferWrite,
            VulkanImageLayout::Undefined,
            VulkanImageLayout::TransferDstOptimal,
            VK_QUEUE_FAMILY_IGNORED,
            VK_QUEUE_FAMILY_IGNORED,
            dst,
            VulkanImageAspectFlag::Color,
            0,
            1,
            0,
            1,
        )],
    );

    // Copy the data from the staging buffer to the image
    command_buffer.cmd_copy_buffer_to_image(
        src,
        dst,
        VulkanImageLayout::TransferDstOptimal,
        &[VulkanBufferImageCopy::new(
            0,
            0,
            0,
            VulkanImageAspectFlag::Color,
            0,
            0,
            1,
            (0, 0, 0),
            size.into().extend(1),
        )],
    );

    // Transition the destination image to the render queue
    if destination_queue_family != VK_QUEUE_FAMILY_IGNORED {
        command_buffer.cmd_pipeline_barrier2(
            0,
            &[],
            &[],
            &[VulkanImageMemoryBarrier::new(
                VulkanPipelineStageFlag::AllTransfer,
                VulkanAccessFlag::TransferWrite,
                VulkanPipelineStageFlag::None,
                VulkanAccessFlag::None,
                VulkanImageLayout::TransferDstOptimal,
                if generate_mipmaps {
                    VulkanImageLayout::TransferSrcOptimal
                } else {
                    VulkanImageLayout::ShaderReadOnlyOptimal
                },
                source_queue_family,
                destination_queue_family,
                dst,
                VulkanImageAspectFlag::Color,
                0,
                1,
                0,
                1,
            )],
        );
    } else if !generate_mipmaps {
        command_buffer.cmd_pipeline_barrier2(
            0,
            &[],
            &[],
            &[VulkanImageMemoryBarrier::new(
                VulkanPipelineStageFlag::AllTransfer,
                VulkanAccessFlag::TransferWrite,
                VulkanPipelineStageFlag::FragmentShader,
                VulkanAccessFlag::ShaderRead,
                VulkanImageLayout::TransferDstOptimal,
                VulkanImageLayout::ShaderReadOnlyOptimal,
                VK_QUEUE_FAMILY_IGNORED,
                VK_QUEUE_FAMILY_IGNORED,
                dst,
                VulkanImageAspectFlag::Color,
                0,
                1,
                0,
                1,
            )],
        );
    }

    // Submit the copy commands
    command_buffer
        .end()
        .map_err(|error| new_error!("unable to end transfer command buffer - {}", error))?;

    *timeline_semaphore_value += 1;
    queue
        .submit(
            &[VulkanSubmitInfo::new(
                0,
                &[],
                &[VulkanCommandBufferSubmitInfo::new(command_buffer, 0)],
                &[VulkanSemaphoreSubmitInfo::new(
                    timeline_semaphore,
                    *timeline_semaphore_value,
                    VulkanPipelineStageFlag::AllTransfer,
                    0,
                    None,
                )],
            )],
            Some(fence),
        )
        .map_err(|error| new_error!("unable to submit transfer command buffer - {}", error))?;

    // Wait for the copy commands to complete
    assert_eq!(
        fence
            .wait(u64::MAX)
            .map_err(|error| new_error!("unable to wait for transfer fence - {}", error))?,
        VulkanResult::VkSuccess
    );
    fence
        .reset()
        .map_err(|error| new_error!("unable to reset transfer fence - {}", error))
}
