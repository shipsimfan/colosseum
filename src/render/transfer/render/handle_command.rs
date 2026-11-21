use crate::{
    Result,
    render::{Mesh, RenderGpuTransferQueue, Texture, Vertex, transfer::GpuTransferCommand},
};
use alexandria::gpu::{
    VulkanBuffer, VulkanBufferCopy, VulkanCommandBuffer, VulkanCommandBufferSubmitInfo,
    VulkanFence, VulkanQueue, VulkanResult, VulkanSubmitInfo,
};
use colosseum_core::new_error;
use mosaic::Image;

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
                sender,
            } => {
                self.transfer_texture(&image, &texture, queue)?;
                sender.send(texture)?;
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
        image: &Image,
        texture: &Texture,
        queue: &mut VulkanQueue,
    ) -> Result<()> {
        todo!()
    }
}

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
        .map_err(|error| new_error!("unable to reset transfer fence - {}", error))?;

    Ok(())
}
