use crate::{
    Result,
    render::{
        GraphicsDevice, RenderGpuTransferQueue,
        transfer::{GpuTransferCommand, StagingBuffer},
    },
};
use alexandria::gpu::{
    VK_QUEUE_FAMILY_IGNORED, VulkanCommandBufferLevel, VulkanCommandPoolCreateFlag, VulkanQueue,
    VulkanSemaphoreType,
};
use colosseum_core::new_error;
#[cfg(debug_assertions)]
use std::ffi::CString;
use std::sync::{Arc, mpsc::Receiver};

impl RenderGpuTransferQueue {
    /// Create a new [`RenderGpuTransferQueue`]
    pub(in crate::render::transfer) fn new(
        queue: &mut VulkanQueue,
        device: &Arc<GraphicsDevice>,
        receiver: Receiver<GpuTransferCommand>,
        destination_queue_family: Option<u32>,
    ) -> Result<RenderGpuTransferQueue> {
        // Create the transfer command pool and command buffer
        let mut command_pool = device
            .create_command_pool(
                queue.queue_family(),
                VulkanCommandPoolCreateFlag::ResetCommandBuffer,
            )
            .map_err(|error| new_error!("unable to create transfer command pool - {}", error))?;
        #[cfg(debug_assertions)]
        device
            .set_object_name(&mut command_pool, c"Transfer Command Pool")
            .map_err(|error| {
                new_error!(
                    "unable to set object name for transfer command pool - {}",
                    error
                )
            })?;

        let command_buffer_id = command_pool
            .allocate_command_buffer(VulkanCommandBufferLevel::Primary)
            .map_err(|error| {
                new_error!("unable to allocate transfer command buffer - {}", error)
            })?;
        #[cfg(debug_assertions)]
        device
            .set_object_name(
                &mut command_pool[command_buffer_id],
                c"Transfer Command Buffer",
            )
            .map_err(|error| {
                new_error!(
                    "unable to set object name for transfer command buffer - {}",
                    error
                )
            })?;

        // Create the transfer fence
        #[cfg_attr(not(debug_assertions), allow(unused_mut))]
        let mut fence = device
            .create_fence(0)
            .map_err(|error| new_error!("unable to create transfer fence - {}", error))?;
        #[cfg(debug_assertions)]
        device
            .set_object_name(
                &mut fence,
                &CString::new(format!("Transfer Fence")).unwrap(),
            )
            .map_err(|error| {
                new_error!("unable to set object name for transfer fence - {}", error)
            })?;

        // Create staging buffers
        let staging_buffer = StagingBuffer::new(
            "General Staging Buffer",
            32 * 1024, // 32 KB
            device,
        )?;

        // Create texture transfer timeline semaphore
        let texture_semaphore = destination_queue_family
            .map(|_| {
                let mut semaphore = device
                    .create_semaphore(VulkanSemaphoreType::Timeline(0))
                    .map_err(|error| {
                        new_error!(
                            "unable to create texture transfer timeline semaphore - {}",
                            error
                        )
                    })?;

                #[cfg(debug_assertions)]
                device
                    .set_object_name(
                        &mut semaphore,
                        &CString::new(format!("Texture Transfer Timeline Semaphore")).unwrap(),
                    )
                    .map_err(|error| {
                        new_error!(
                            "unable to set object name for texture transfer timeline semaphore - {}",
                            error
                        )
                    })?;

                Ok((Arc::new(semaphore), 0))
            })
            .transpose()?;

        Ok(RenderGpuTransferQueue {
            receiver,
            command_pool,
            command_buffer_id,
            fence,
            staging_buffer,
            source_queue_family: match destination_queue_family {
                Some(_) => queue.queue_family(),
                None => VK_QUEUE_FAMILY_IGNORED,
            },
            destination_queue_family: destination_queue_family.unwrap_or(VK_QUEUE_FAMILY_IGNORED),
            texture_semaphore,
        })
    }
}
